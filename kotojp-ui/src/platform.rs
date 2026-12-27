use kotojp_core::KotoJpCore;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug)]
pub struct UpdateProgressInfo {
    pub stage: String,
    pub downloaded: u64,
    pub total: u64,
    pub percent: u8,
    pub message: String,
}

#[derive(Clone, Debug)]
pub struct UpdateAvailableInfo {
    pub current_version: String,
    pub latest_version: String,
    pub size_bytes: u64,
    pub release_notes: String,
    pub verified: bool,
    pub up_to_date: bool,
}

#[derive(Clone, Debug)]
pub struct LanSyncSessionInfo {
    pub qr_modules: Vec<bool>,
    pub qr_size: usize,
    pub ips: Vec<String>,
    pub port: u16,
    pub pin: String,
    pub key_b64: String,
    pub cert_fp: String,
    pub expires_at_sec: u64,
}

#[derive(Clone, Debug)]
pub enum PlatformEvent {
    OpenSpotlight,
    OpenQuickLookup(Option<String>),
    TtsNotice(String),
    AudioPrefetchProgress {
        done: usize,
        total: usize,
        finished: bool,
        message: String,
    },
    CloudSyncDone(Result<String, String>),
    UpdateCheckDone(Result<UpdateAvailableInfo, String>),
    UpdateProgress(UpdateProgressInfo),
    UpdateInstallError(String),
    LanSyncStarted(LanSyncSessionInfo),
    LanSyncCompleted(String),
    LanSyncError(String),
    LanSyncStopped,
}

/// Platform capabilities implemented natively by the host (Windows Desktop / Headless test).
pub trait PlatformBridge: Send + Sync {
    fn speak_japanese(&self, text: &str, rate: f32);
    fn export_backup_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String>;
    fn import_backup_dialog(&self) -> Result<Option<(String, String)>, String>;
    fn app_version(&self) -> String;
    fn trigger_check_update(&self);
    fn trigger_install_update(&self, core: Arc<KotoJpCore>);
    fn poll_events(&self) -> Vec<PlatformEvent>;
    /// Optional event-driven wakeup signal fired whenever a new `PlatformEvent` is queued.
    fn event_signal(&self) -> Option<async_channel::Receiver<()>> {
        None
    }
    fn set_global_hotkey_enabled(&self, _enabled: bool) {}
    fn start_lan_sync(&self, _core: Arc<KotoJpCore>) {}
    fn stop_lan_sync(&self) {}
    fn open_tts_settings(&self) {}
    fn set_online_tts_fallback(&self, _enabled: bool) {}
    fn pick_auto_backup_dir(&self) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn write_auto_backup(&self, _dir: &str, _content: &str) -> Result<String, String> {
        Ok(String::new())
    }
    fn sync_auto_backup_dir(
        &self,
        dir: &str,
        core: &std::sync::Arc<kotojp_core::KotoJpCore>,
        passphrase: Option<&str>,
    ) -> Result<kotojp_core::models::CloudSyncOutcome, String> {
        let outcome = core
            .merge_cloud_backup_and_export(None, passphrase.map(|s| s.to_string()))
            .map_err(|e| e.to_string())?;
        self.write_auto_backup(dir, &outcome.merged_content)?;
        Ok(outcome)
    }
    fn prefetch_audio_pack(&self, _texts: Vec<String>) {}
    fn tts_cache_stats(&self) -> (u64, usize) {
        (0, 0)
    }
    fn clear_tts_cache(&self) -> Result<(), String> {
        Ok(())
    }
    fn export_diagnostic_log_dialog(&self, _summary: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
    fn is_macos(&self) -> bool {
        cfg!(target_os = "macos")
    }
    fn export_tsv_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String> {
        self.export_backup_dialog(default_name, content)
    }
}

/// Headless / default no-op bridge for unit tests and `--self-test`.
#[derive(Default)]
pub struct NoopPlatformBridge {
    pub version: String,
}

impl PlatformBridge for NoopPlatformBridge {
    fn speak_japanese(&self, _text: &str, _rate: f32) {}

    fn export_backup_dialog(
        &self,
        _default_name: &str,
        _content: &str,
    ) -> Result<Option<String>, String> {
        Ok(None)
    }

    fn import_backup_dialog(&self) -> Result<Option<(String, String)>, String> {
        Ok(None)
    }

    fn app_version(&self) -> String {
        if self.version.is_empty() {
            env!("CARGO_PKG_VERSION").to_string()
        } else {
            self.version.clone()
        }
    }

    fn trigger_check_update(&self) {}
    fn trigger_install_update(&self, _core: Arc<KotoJpCore>) {}

    fn poll_events(&self) -> Vec<PlatformEvent> {
        Vec::new()
    }
}

pub type MockImportResultSlot = Arc<Mutex<Result<Option<(String, String)>, String>>>;
pub type CloudSyncCallLog = Arc<Mutex<Vec<(String, Option<String>)>>>;

/// Shared mock recorder & event injector for exhaustive UX/UI E2E tests.
#[derive(Clone)]
pub struct MockPlatformState {
    pub spoken: Arc<Mutex<Vec<(String, f32)>>>,
    pub exported_payloads: Arc<Mutex<Vec<(String, String)>>>,
    pub exported_tsv_payloads: Arc<Mutex<Vec<(String, String)>>>,
    pub next_export_result: Arc<Mutex<Result<Option<String>, String>>>,
    pub next_import_result: MockImportResultSlot,
    pub next_auto_backup_dir: Arc<Mutex<Result<Option<String>, String>>>,
    pub written_auto_backups: Arc<Mutex<Vec<(String, String)>>>,
    pub cloud_sync_remote_content: Arc<Mutex<Option<String>>>,
    pub cloud_sync_calls: CloudSyncCallLog,
    pub prefetched_audio_texts: Arc<Mutex<Vec<Vec<String>>>>,
    pub mock_tts_cache_stats: Arc<Mutex<(u64, usize)>>,
    pub clear_tts_cache_calls: Arc<Mutex<usize>>,
    pub exported_diagnostic_logs: Arc<Mutex<Vec<String>>>,
    pub open_tts_settings_calls: Arc<Mutex<usize>>,
    pub online_tts_fallback_calls: Arc<Mutex<Vec<bool>>>,
    pub is_macos_override: Arc<Mutex<Option<bool>>>,
    pub check_update_calls: Arc<Mutex<usize>>,
    pub install_update_calls: Arc<Mutex<usize>>,
    pub events: Arc<Mutex<VecDeque<PlatformEvent>>>,
}

impl Default for MockPlatformState {
    fn default() -> Self {
        Self::new()
    }
}

impl MockPlatformState {
    pub fn new() -> Self {
        Self {
            spoken: Arc::new(Mutex::new(Vec::new())),
            exported_payloads: Arc::new(Mutex::new(Vec::new())),
            exported_tsv_payloads: Arc::new(Mutex::new(Vec::new())),
            next_export_result: Arc::new(Mutex::new(Ok(Some("mock_backup.kotojp".into())))),
            next_import_result: Arc::new(Mutex::new(Ok(None))),
            next_auto_backup_dir: Arc::new(Mutex::new(Ok(None))),
            written_auto_backups: Arc::new(Mutex::new(Vec::new())),
            cloud_sync_remote_content: Arc::new(Mutex::new(None)),
            cloud_sync_calls: Arc::new(Mutex::new(Vec::new())),
            prefetched_audio_texts: Arc::new(Mutex::new(Vec::new())),
            mock_tts_cache_stats: Arc::new(Mutex::new((0, 0))),
            clear_tts_cache_calls: Arc::new(Mutex::new(0)),
            exported_diagnostic_logs: Arc::new(Mutex::new(Vec::new())),
            open_tts_settings_calls: Arc::new(Mutex::new(0)),
            online_tts_fallback_calls: Arc::new(Mutex::new(Vec::new())),
            is_macos_override: Arc::new(Mutex::new(None)),
            check_update_calls: Arc::new(Mutex::new(0)),
            install_update_calls: Arc::new(Mutex::new(0)),
            events: Arc::new(Mutex::new(VecDeque::new())),
        }
    }

    pub fn push_event(&self, ev: PlatformEvent) {
        if let Ok(mut q) = self.events.lock() {
            q.push_back(ev);
        }
    }

    pub fn spoken_calls(&self) -> Vec<(String, f32)> {
        self.spoken.lock().map(|v| v.clone()).unwrap_or_default()
    }
}

pub struct MockPlatformBridge {
    pub version: String,
    pub state: MockPlatformState,
}

impl MockPlatformBridge {
    pub fn new(state: MockPlatformState) -> Self {
        Self {
            version: env!("CARGO_PKG_VERSION").into(),
            state,
        }
    }
}

impl PlatformBridge for MockPlatformBridge {
    fn speak_japanese(&self, text: &str, rate: f32) {
        if let Ok(mut s) = self.state.spoken.lock() {
            s.push((text.to_string(), rate));
        }
    }

    fn export_backup_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String> {
        if let Ok(mut ex) = self.state.exported_payloads.lock() {
            ex.push((default_name.to_string(), content.to_string()));
        }
        self.state.next_export_result.lock().unwrap().clone()
    }

    fn import_backup_dialog(&self) -> Result<Option<(String, String)>, String> {
        self.state.next_import_result.lock().unwrap().clone()
    }

    fn app_version(&self) -> String {
        self.version.clone()
    }

    fn trigger_check_update(&self) {
        if let Ok(mut c) = self.state.check_update_calls.lock() {
            *c += 1;
        }
    }

    fn trigger_install_update(&self, _core: Arc<KotoJpCore>) {
        if let Ok(mut c) = self.state.install_update_calls.lock() {
            *c += 1;
        }
    }

    fn poll_events(&self) -> Vec<PlatformEvent> {
        let mut out = Vec::new();
        if let Ok(mut q) = self.state.events.lock() {
            while let Some(ev) = q.pop_front() {
                out.push(ev);
            }
        }
        out
    }

    fn open_tts_settings(&self) {
        if let Ok(mut c) = self.state.open_tts_settings_calls.lock() {
            *c += 1;
        }
    }

    fn set_online_tts_fallback(&self, enabled: bool) {
        if let Ok(mut v) = self.state.online_tts_fallback_calls.lock() {
            v.push(enabled);
        }
    }

    fn pick_auto_backup_dir(&self) -> Result<Option<String>, String> {
        self.state.next_auto_backup_dir.lock().unwrap().clone()
    }

    fn write_auto_backup(&self, dir: &str, content: &str) -> Result<String, String> {
        let path = format!("{dir}/kotojp-auto-backup.kotojp");
        if let Ok(mut v) = self.state.written_auto_backups.lock() {
            v.push((dir.to_string(), content.to_string()));
        }
        Ok(path)
    }

    fn sync_auto_backup_dir(
        &self,
        dir: &str,
        core: &std::sync::Arc<kotojp_core::KotoJpCore>,
        passphrase: Option<&str>,
    ) -> Result<kotojp_core::models::CloudSyncOutcome, String> {
        if let Ok(mut c) = self.state.cloud_sync_calls.lock() {
            c.push((dir.to_string(), passphrase.map(|s| s.to_string())));
        }
        let existing = self
            .state
            .cloud_sync_remote_content
            .lock()
            .ok()
            .and_then(|g| g.clone());
        let outcome = core
            .merge_cloud_backup_and_export(existing, passphrase.map(|s| s.to_string()))
            .map_err(|e| e.to_string())?;
        if let Ok(mut g) = self.state.cloud_sync_remote_content.lock() {
            *g = Some(outcome.merged_content.clone());
        }
        self.write_auto_backup(dir, &outcome.merged_content)?;
        Ok(outcome)
    }

    fn prefetch_audio_pack(&self, texts: Vec<String>) {
        let total = texts.len();
        if let Ok(mut v) = self.state.prefetched_audio_texts.lock() {
            v.push(texts);
        }
        self.state.push_event(PlatformEvent::AudioPrefetchProgress {
            done: total,
            total,
            finished: true,
            message: format!("Đã đệm xong {total}/{total} âm thanh (mock)."),
        });
    }

    fn tts_cache_stats(&self) -> (u64, usize) {
        self.state
            .mock_tts_cache_stats
            .lock()
            .map(|g| *g)
            .unwrap_or((0, 0))
    }

    fn clear_tts_cache(&self) -> Result<(), String> {
        if let Ok(mut c) = self.state.clear_tts_cache_calls.lock() {
            *c += 1;
        }
        if let Ok(mut s) = self.state.mock_tts_cache_stats.lock() {
            *s = (0, 0);
        }
        Ok(())
    }

    fn export_diagnostic_log_dialog(&self, summary: &str) -> Result<Option<String>, String> {
        if let Ok(mut logs) = self.state.exported_diagnostic_logs.lock() {
            logs.push(summary.to_string());
        }
        Ok(Some("mock_diagnostic.log".into()))
    }

    fn is_macos(&self) -> bool {
        self.state
            .is_macos_override
            .lock()
            .ok()
            .and_then(|o| *o)
            .unwrap_or(cfg!(target_os = "macos"))
    }

    fn export_tsv_dialog(
        &self,
        default_name: &str,
        content: &str,
    ) -> Result<Option<String>, String> {
        if let Ok(mut ex) = self.state.exported_tsv_payloads.lock() {
            ex.push((default_name.to_string(), content.to_string()));
        }
        self.state.next_export_result.lock().unwrap().clone()
    }
}
