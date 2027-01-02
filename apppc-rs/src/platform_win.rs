use crate::diagnostics;
use crate::lan_sync::LanSyncHandle;
use crate::tts_win::NativeTtsHandle;
use crate::updater::{self, UpdaterState};
use crate::{is_auto_backup_folder_encrypted, sync_auto_backup_folder, write_auto_backup_atomic};
use kotojp_core::KotoJpCore;
use kotojp_core::models::CloudSyncOutcome;
use kotojp_ui::platform::{PlatformBridge, PlatformEvent, UpdateAvailableInfo, UpdateProgressInfo};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock, mpsc};

fn is_dir_writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".write_test_{}", std::process::id()));
    if std::fs::write(&probe, b"ok").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

/// Resolve the portable data directory (`kotojp_data/` next to the executable,
/// with LocalAppData and Temp fallbacks) and silently migrate any legacy v2 DB + WAL/SHM.
pub fn resolve_data_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let target = parent.join("kotojp_data");
        if is_dir_writable(&target) {
            let legacy = parent.join("nihongo_data");
            migrate_legacy_dir(&legacy, &target);
            return target;
        }
    }

    if let Some(local_app) = std::env::var_os("LOCALAPPDATA") {
        let app_dir = PathBuf::from(local_app).join("KotoJP");
        if is_dir_writable(&app_dir) {
            return app_dir;
        }
    }

    let tmp = std::env::temp_dir().join("KotoJP_Data");
    let _ = std::fs::create_dir_all(&tmp);
    tmp
}

/// One-time non-destructive copy of legacy DB (`nihongo.db` + `-wal`/`-shm`) -> `kotojp.db`.
fn migrate_legacy_dir(legacy_dir: &Path, new_dir: &Path) {
    let legacy_db = legacy_dir.join("nihongo.db");
    let new_db = new_dir.join("kotojp.db");
    if legacy_db.exists() && !new_db.exists() && std::fs::create_dir_all(new_dir).is_ok() {
        for (src_name, dst_name) in [
            ("nihongo.db", "kotojp.db"),
            ("nihongo.db-wal", "kotojp.db-wal"),
            ("nihongo.db-shm", "kotojp.db-shm"),
        ] {
            let src = legacy_dir.join(src_name);
            if src.exists() {
                let _ = std::fs::copy(&src, new_dir.join(dst_name));
            }
        }
    }
}

#[derive(Clone)]
pub struct WindowsShutdownHandle {
    tts: NativeTtsHandle,
    hotkey_thread_id: Arc<AtomicU32>,
    hotkey_stop: Arc<AtomicBool>,
    lan_sync: Arc<LanSyncHandle>,
}

impl WindowsShutdownHandle {
    /// Cleanly terminate the native COM SAPI TTS worker thread, global hotkey thread, and LAN sync server.
    pub fn shutdown(&self) {
        self.lan_sync.stop();
        stop_global_hotkey_thread(&self.hotkey_thread_id, &self.hotkey_stop);
        self.tts.shutdown();
    }
}

pub struct WindowsPlatformBridge {
    rt: OnceLock<tokio::runtime::Runtime>,
    updater: Arc<UpdaterState>,
    shutdown: WindowsShutdownHandle,
    hotkey_enabled: Arc<AtomicBool>,
    ev_tx: mpsc::Sender<PlatformEvent>,
    ev_rx: Mutex<mpsc::Receiver<PlatformEvent>>,
    sig_tx: async_channel::Sender<()>,
    sig_rx: Mutex<Option<async_channel::Receiver<()>>>,
}

impl WindowsPlatformBridge {
    pub fn new(ev_tx: mpsc::Sender<PlatformEvent>, ev_rx: mpsc::Receiver<PlatformEvent>) -> Self {
        Self::with_data_dir(ev_tx, ev_rx, resolve_data_dir())
    }

    pub fn with_data_dir(
        ev_tx: mpsc::Sender<PlatformEvent>,
        ev_rx: mpsc::Receiver<PlatformEvent>,
        data_dir: PathBuf,
    ) -> Self {
        let (sig_tx, sig_rx) = async_channel::bounded(1);
        let hotkey_enabled = Arc::new(AtomicBool::new(true));
        let hotkey_stop = Arc::new(AtomicBool::new(false));
        let hotkey_thread_id = Arc::new(AtomicU32::new(0));
        let lan_sync = Arc::new(LanSyncHandle::default());
        spawn_global_hotkey_thread(
            ev_tx.clone(),
            sig_tx.clone(),
            Arc::clone(&hotkey_enabled),
            Arc::clone(&hotkey_stop),
            Arc::clone(&hotkey_thread_id),
        );
        Self {
            rt: OnceLock::new(),
            updater: Arc::new(UpdaterState::default()),
            shutdown: WindowsShutdownHandle {
                tts: NativeTtsHandle::with_data_dir(data_dir),
                hotkey_thread_id,
                hotkey_stop,
                lan_sync,
            },
            hotkey_enabled,
            ev_tx,
            ev_rx: Mutex::new(ev_rx),
            sig_tx,
            sig_rx: Mutex::new(Some(sig_rx)),
        }
    }

    pub fn shutdown_handle(&self) -> WindowsShutdownHandle {
        self.shutdown.clone()
    }

    /// Spawn a non-blocking startup 2-way Cloud folder merge when configured and unencrypted.
    pub fn trigger_startup_cloud_sync(&self, core: Arc<KotoJpCore>) {
        let dir = core
            .get_setting("auto_backup_dir".into())
            .ok()
            .flatten()
            .unwrap_or_default();
        if dir.trim().is_empty() {
            return;
        }
        let enc_setting = core
            .get_setting("cloud_sync_encrypted".into())
            .ok()
            .flatten()
            .unwrap_or_default();
        if matches!(enc_setting.as_str(), "1" | "true") || is_auto_backup_folder_encrypted(&dir) {
            diagnostics::log_event("sync", "startup auto-sync skipped (encrypted backup)");
            return;
        }
        let tx = self.ev_tx.clone();
        let sig = self.sig_tx.clone();
        let _ = std::thread::Builder::new()
            .name("kotojp-startup-sync".into())
            .spawn(move || {
                let res = sync_auto_backup_folder(&dir, &core, None).map(|o| {
                    format!(
                        "Đã đồng bộ 2 chiều ({} thẻ cập nhật, {} lượt ôn mới).",
                        o.cards_updated, o.logs_added
                    )
                });
                let _ = tx.send(PlatformEvent::CloudSyncDone(res));
                let _ = sig.try_send(());
            });
    }

    fn runtime(&self) -> Option<&tokio::runtime::Runtime> {
        if let Some(rt) = self.rt.get() {
            return Some(rt);
        }
        let built = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .worker_threads(2)
            .build()
            .or_else(|_| {
                tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
            })
            .ok()?;
        let _ = self.rt.set(built);
        self.rt.get()
    }
}

impl Drop for WindowsPlatformBridge {
    fn drop(&mut self) {
        self.shutdown.shutdown();
    }
}

impl PlatformBridge for WindowsPlatformBridge {
    fn speak_japanese(&self, text: &str, rate: f32) {
        self.shutdown
            .tts
            .speak(text, rate, &self.ev_tx, &self.sig_tx);
    }

    fn open_tts_settings(&self) {
        crate::tts_win::open_windows_speech_settings();
    }

    fn set_online_tts_fallback(&self, enabled: bool) {
        self.shutdown.tts.set_online_fallback(enabled);
    }

    fn pick_auto_backup_dir(&self) -> Result<Option<String>, String> {
        Ok(rfd::FileDialog::new()
            .pick_folder()
            .map(|p| p.display().to_string()))
    }

    fn write_auto_backup(&self, dir: &str, content: &str) -> Result<String, String> {
        write_auto_backup_atomic(dir, content)
    }

    fn sync_auto_backup_dir(
        &self,
        dir: &str,
        core: &Arc<KotoJpCore>,
        passphrase: Option<&str>,
    ) -> Result<CloudSyncOutcome, String> {
        sync_auto_backup_folder(dir, core, passphrase)
    }

    fn prefetch_audio_pack(&self, texts: Vec<String>) {
        self.shutdown
            .tts
            .prefetch_audio_pack(texts, &self.ev_tx, &self.sig_tx);
    }

    fn tts_cache_stats(&self) -> (u64, usize) {
        self.shutdown.tts.tts_cache_stats()
    }

    fn clear_tts_cache(&self) -> Result<(), String> {
        self.shutdown.tts.clear_tts_cache()
    }

    fn export_diagnostic_log_dialog(&self, summary: &str) -> Result<Option<String>, String> {
        diagnostics::export_diagnostic_log_dialog(summary)
    }

    fn is_macos(&self) -> bool {
        false
    }

    fn export_tsv_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String> {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter("Anki TSV", &["tsv", "txt"])
            .save_file()
        else {
            return Ok(None);
        };
        std::fs::write(&path, content.as_bytes())
            .map_err(|e| format!("Không thể ghi tệp TSV: {}", e))?;
        Ok(Some(path.display().to_string()))
    }

    fn export_backup_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String> {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name(default_name)
            .add_filter("KotoJP Backup", &["kotojp", "json"])
            .save_file()
        else {
            return Ok(None);
        };
        std::fs::write(&path, content.as_bytes())
            .map_err(|e| format!("Không thể ghi tệp sao lưu: {}", e))?;
        Ok(Some(path.display().to_string()))
    }

    fn import_backup_dialog(&self) -> Result<Option<(String, String)>, String> {
        let Some(path) = rfd::FileDialog::new()
            .add_filter(
                "Dữ liệu KotoJP / Anki TSV",
                &["kotojp", "json", "tsv", "txt"],
            )
            .pick_file()
        else {
            return Ok(None);
        };
        let content = crate::read_file_bounded_utf8(&path, crate::MAX_BACKUP_FILE_BYTES)
            .map_err(|e| format!("Không thể đọc tệp sao lưu: {}", e))?;
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("backup.kotojp")
            .to_string();
        Ok(Some((name, content)))
    }

    fn app_version(&self) -> String {
        updater::CURRENT_VERSION.to_string()
    }

    fn trigger_check_update(&self) {
        let updater = Arc::clone(&self.updater);
        let tx = self.ev_tx.clone();
        let sig = self.sig_tx.clone();
        let Some(rt) = self.runtime() else {
            let _ = tx.send(PlatformEvent::UpdateCheckDone(Err(
                "Không thể khởi tạo runtime mạng nền.".into(),
            )));
            let _ = sig.try_send(());
            return;
        };
        rt.spawn(async move {
            let res = updater::check_for_update(&updater)
                .await
                .map(|r| UpdateAvailableInfo {
                    current_version: r.current_version,
                    latest_version: r.latest_version,
                    size_bytes: r.size_bytes,
                    release_notes: r.release_notes,
                    verified: r.verified,
                    up_to_date: r.up_to_date,
                });
            let _ = tx.send(PlatformEvent::UpdateCheckDone(res));
            let _ = sig.try_send(());
        });
    }

    fn trigger_install_update(&self, core: Arc<KotoJpCore>) {
        let updater = Arc::clone(&self.updater);
        let tx = self.ev_tx.clone();
        let sig = self.sig_tx.clone();
        let Some(rt) = self.runtime() else {
            let _ = tx.send(PlatformEvent::UpdateInstallError(
                "Không thể khởi tạo runtime mạng nền.".into(),
            ));
            let _ = sig.try_send(());
            return;
        };
        rt.spawn(async move {
            let tx_p = tx.clone();
            let sig_p = sig.clone();
            let cb = Arc::new(move |ev: updater::UpdateProgressEvent| {
                let _ = tx_p.send(PlatformEvent::UpdateProgress(UpdateProgressInfo {
                    stage: ev.stage,
                    downloaded: ev.downloaded,
                    total: ev.total,
                    percent: ev.percent,
                    message: ev.message,
                }));
                let _ = sig_p.try_send(());
            });
            if let Err(err) = updater::download_and_apply_update(core, &updater, cb).await {
                let _ = tx.send(PlatformEvent::UpdateInstallError(err));
                let _ = sig.try_send(());
            }
        });
    }

    fn poll_events(&self) -> Vec<PlatformEvent> {
        let mut out = Vec::new();
        if let Ok(rx) = self.ev_rx.lock() {
            while let Ok(ev) = rx.try_recv() {
                out.push(ev);
            }
        }
        out
    }

    fn event_signal(&self) -> Option<async_channel::Receiver<()>> {
        self.sig_rx.lock().ok().and_then(|mut g| g.take())
    }

    fn set_global_hotkey_enabled(&self, enabled: bool) {
        self.hotkey_enabled.store(enabled, Ordering::Relaxed);
    }

    fn start_lan_sync(&self, core: Arc<KotoJpCore>) {
        if let Some(rt) = self.runtime() {
            self.shutdown
                .lan_sync
                .start(rt, core, self.ev_tx.clone(), self.sig_tx.clone());
        } else {
            let _ = self.ev_tx.send(PlatformEvent::LanSyncError(
                "Không thể khởi tạo runtime mạng nền cho LAN Sync.".into(),
            ));
            let _ = self.sig_tx.try_send(());
        }
    }

    fn stop_lan_sync(&self) {
        self.shutdown.lan_sync.stop();
    }
}

#[cfg(target_os = "windows")]
fn read_short_clipboard_text() -> Option<String> {
    use std::ffi::c_void;
    const CF_UNICODETEXT: u32 = 13;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(hwnd: *mut c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(uformat: u32) -> *mut c_void;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalLock(hmem: *mut c_void) -> *mut u16;
        fn GlobalUnlock(hmem: *mut c_void) -> i32;
        fn GlobalSize(hmem: *mut c_void) -> usize;
    }

    unsafe {
        if OpenClipboard(std::ptr::null_mut()) == 0 {
            return None;
        }
        let handle = GetClipboardData(CF_UNICODETEXT);
        let result = if handle.is_null() {
            None
        } else {
            let max_u16 = GlobalSize(handle) / std::mem::size_of::<u16>();
            let ptr = if max_u16 == 0 {
                std::ptr::null_mut()
            } else {
                GlobalLock(handle)
            };
            if ptr.is_null() {
                None
            } else {
                let scan_cap = max_u16.min(256);
                let mut len = 0usize;
                let mut found_nul = false;
                while len < scan_cap {
                    if *ptr.add(len) == 0 {
                        found_nul = true;
                        break;
                    }
                    len += 1;
                }
                let text_opt = if found_nul && len > 0 {
                    let slice = std::slice::from_raw_parts(ptr, len);
                    Some(String::from_utf16_lossy(slice))
                } else {
                    None
                };
                GlobalUnlock(handle);
                text_opt.and_then(|text| {
                    let trimmed = text.trim();
                    if !trimmed.is_empty()
                        && trimmed.chars().count() <= 64
                        && !trimmed.contains('\n')
                        && !trimmed.contains('\r')
                    {
                        Some(trimmed.to_string())
                    } else {
                        None
                    }
                })
            }
        };
        CloseClipboard();
        result
    }
}

#[cfg(target_os = "windows")]
fn bring_process_window_to_front() {
    use std::ffi::c_void;
    const SW_RESTORE: i32 = 9;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentProcessId() -> u32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(
            cb: unsafe extern "system" fn(*mut c_void, isize) -> i32,
            lparam: isize,
        ) -> i32;
        fn GetWindowThreadProcessId(hwnd: *mut c_void, lpdw_process_id: *mut u32) -> u32;
        fn IsWindowVisible(hwnd: *mut c_void) -> i32;
        fn ShowWindow(hwnd: *mut c_void, cmd: i32) -> i32;
        fn SetForegroundWindow(hwnd: *mut c_void) -> i32;
    }

    unsafe extern "system" fn enum_cb(hwnd: *mut c_void, lparam: isize) -> i32 {
        let target_pid = lparam as u32;
        let mut pid = 0u32;
        unsafe {
            GetWindowThreadProcessId(hwnd, &mut pid);
            if pid == target_pid && IsWindowVisible(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
                SetForegroundWindow(hwnd);
                return 0;
            }
        }
        1
    }

    unsafe {
        let pid = GetCurrentProcessId();
        EnumWindows(enum_cb, pid as isize);
    }
}

#[cfg(target_os = "windows")]
fn spawn_global_hotkey_thread(
    ev_tx: mpsc::Sender<PlatformEvent>,
    sig_tx: async_channel::Sender<()>,
    enabled: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
    thread_id_slot: Arc<AtomicU32>,
) {
    #[repr(C)]
    struct Msg {
        hwnd: *mut std::ffi::c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
    }

    const MOD_CONTROL: u32 = 0x0002;
    const MOD_SHIFT: u32 = 0x0004;
    const MOD_NOREPEAT: u32 = 0x4000;
    const VK_J: u32 = 0x4A;
    const WM_HOTKEY: u32 = 0x0312;
    const PM_NOREMOVE: u32 = 0x0000;
    const HOTKEY_ID: i32 = 0x4B54;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn RegisterHotKey(hwnd: *mut std::ffi::c_void, id: i32, fs_modifiers: u32, vk: u32) -> i32;
        fn UnregisterHotKey(hwnd: *mut std::ffi::c_void, id: i32) -> i32;
        fn PeekMessageW(
            lp_msg: *mut Msg,
            hwnd: *mut std::ffi::c_void,
            wmsg_filter_min: u32,
            wmsg_filter_max: u32,
            wremove_msg: u32,
        ) -> i32;
        fn GetMessageW(
            lp_msg: *mut Msg,
            hwnd: *mut std::ffi::c_void,
            wmsg_filter_min: u32,
            wmsg_filter_max: u32,
        ) -> i32;
    }

    std::thread::spawn(move || unsafe {
        if stop.load(Ordering::Acquire) {
            return;
        }
        let mut msg = Msg {
            hwnd: std::ptr::null_mut(),
            message: 0,
            wparam: 0,
            lparam: 0,
            time: 0,
            pt_x: 0,
            pt_y: 0,
        };
        // Force message queue creation before publishing thread ID so PostThreadMessageW never races.
        PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_NOREMOVE);
        let tid = GetCurrentThreadId();
        thread_id_slot.store(tid, Ordering::Release);
        if stop.load(Ordering::Acquire) {
            thread_id_slot.store(0, Ordering::Release);
            return;
        }
        if RegisterHotKey(
            std::ptr::null_mut(),
            HOTKEY_ID,
            MOD_CONTROL | MOD_SHIFT | MOD_NOREPEAT,
            VK_J,
        ) == 0
        {
            thread_id_slot.store(0, Ordering::Release);
            return;
        }
        while !stop.load(Ordering::Acquire) && GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0
        {
            if msg.message == WM_HOTKEY
                && msg.wparam == HOTKEY_ID as usize
                && enabled.load(Ordering::Relaxed)
            {
                let clip = read_short_clipboard_text();
                bring_process_window_to_front();
                let _ = ev_tx.send(PlatformEvent::OpenQuickLookup(clip));
                let _ = sig_tx.try_send(());
            }
        }
        UnregisterHotKey(std::ptr::null_mut(), HOTKEY_ID);
        thread_id_slot.store(0, Ordering::Release);
    });
}

#[cfg(target_os = "windows")]
fn stop_global_hotkey_thread(thread_id_slot: &AtomicU32, stop: &AtomicBool) {
    const WM_QUIT: u32 = 0x0012;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn PostThreadMessageW(id_thread: u32, msg: u32, wparam: usize, lparam: isize) -> i32;
    }
    stop.store(true, Ordering::Release);
    let tid = thread_id_slot.swap(0, Ordering::AcqRel);
    if tid != 0 {
        unsafe {
            PostThreadMessageW(tid, WM_QUIT, 0, 0);
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn spawn_global_hotkey_thread(
    _ev_tx: mpsc::Sender<PlatformEvent>,
    _sig_tx: async_channel::Sender<()>,
    _enabled: Arc<AtomicBool>,
    _stop: Arc<AtomicBool>,
    _thread_id_slot: Arc<AtomicU32>,
) {
}

#[cfg(not(target_os = "windows"))]
fn stop_global_hotkey_thread(_thread_id_slot: &AtomicU32, stop: &AtomicBool) {
    stop.store(true, Ordering::Release);
}
