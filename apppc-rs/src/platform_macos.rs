use crate::diagnostics;
use crate::lan_sync::LanSyncHandle;
use crate::tts_macos::MacOsTtsHandle;
use crate::updater::{self, UpdaterState};
use crate::{is_auto_backup_folder_encrypted, sync_auto_backup_folder, write_auto_backup_atomic};
use kotojp_core::KotoJpCore;
use kotojp_core::models::CloudSyncOutcome;
use kotojp_ui::platform::{PlatformBridge, PlatformEvent, UpdateAvailableInfo, UpdateProgressInfo};
use std::path::{Path, PathBuf};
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

/// Resolve the standard macOS application data directory (`~/Library/Application Support/KotoJP`).
pub fn resolve_data_dir() -> PathBuf {
    if let Some(home) = std::env::var_os("HOME") {
        let app_dir = PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("KotoJP");
        if is_dir_writable(&app_dir) {
            return app_dir;
        }
    }

    let tmp = std::env::temp_dir().join("KotoJP_Data");
    let _ = std::fs::create_dir_all(&tmp);
    tmp
}

#[derive(Clone)]
pub struct MacOsShutdownHandle {
    tts: MacOsTtsHandle,
    lan_sync: Arc<LanSyncHandle>,
}

impl MacOsShutdownHandle {
    /// Cleanly terminate the native macOS `say` TTS worker and LAN sync server.
    pub fn shutdown(&self) {
        self.lan_sync.stop();
        self.tts.shutdown();
    }
}

pub struct MacOsPlatformBridge {
    rt: OnceLock<tokio::runtime::Runtime>,
    updater: Arc<UpdaterState>,
    shutdown: MacOsShutdownHandle,
    ev_tx: mpsc::Sender<PlatformEvent>,
    ev_rx: Mutex<mpsc::Receiver<PlatformEvent>>,
    sig_tx: async_channel::Sender<()>,
    sig_rx: Mutex<Option<async_channel::Receiver<()>>>,
}

impl MacOsPlatformBridge {
    pub fn new(ev_tx: mpsc::Sender<PlatformEvent>, ev_rx: mpsc::Receiver<PlatformEvent>) -> Self {
        Self::with_data_dir(ev_tx, ev_rx, resolve_data_dir())
    }

    pub fn with_data_dir(
        ev_tx: mpsc::Sender<PlatformEvent>,
        ev_rx: mpsc::Receiver<PlatformEvent>,
        data_dir: PathBuf,
    ) -> Self {
        let (sig_tx, sig_rx) = async_channel::bounded(1);
        let lan_sync = Arc::new(LanSyncHandle::default());
        Self {
            rt: OnceLock::new(),
            updater: Arc::new(UpdaterState::default()),
            shutdown: MacOsShutdownHandle {
                tts: MacOsTtsHandle::with_data_dir(data_dir),
                lan_sync,
            },
            ev_tx,
            ev_rx: Mutex::new(ev_rx),
            sig_tx,
            sig_rx: Mutex::new(Some(sig_rx)),
        }
    }

    pub fn shutdown_handle(&self) -> MacOsShutdownHandle {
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

impl Drop for MacOsPlatformBridge {
    fn drop(&mut self) {
        self.shutdown.shutdown();
    }
}

impl PlatformBridge for MacOsPlatformBridge {
    fn speak_japanese(&self, text: &str, rate: f32) {
        self.shutdown
            .tts
            .speak(text, rate, &self.ev_tx, &self.sig_tx);
    }

    fn open_tts_settings(&self) {
        crate::tts_macos::open_macos_speech_settings();
    }

    fn set_online_tts_fallback(&self, enabled: bool) {
        self.shutdown.tts.set_online_fallback(enabled);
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
        true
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
