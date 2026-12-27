use super::{KotoUiState, UpdatePhase};
use crate::platform::{PlatformBridge, PlatformEvent};

impl KotoUiState {
    pub fn export_backup_via(&mut self, platform: &dyn PlatformBridge) {
        match self.core.export_backup_json() {
            Ok(json) => match platform.export_backup_dialog("kotojp_backup.kotojp", &json) {
                Ok(Some(_)) => {
                    self.backup_is_error = false;
                    self.backup_status = "Đã lưu tệp sao lưu thành công!".into();
                }
                Ok(None) => {}
                Err(e) => {
                    self.backup_is_error = true;
                    self.backup_status = format!("Không thể lưu tệp: {}", e);
                }
            },
            Err(e) => {
                self.backup_is_error = true;
                self.backup_status = format!("Không thể xuất dữ liệu: {}", e);
            }
        }
    }

    pub fn export_anki_tsv_via(&mut self, platform: &dyn PlatformBridge) {
        let level = if self.practice_level_filter.is_empty() {
            "ALL".to_string()
        } else {
            self.practice_level_filter.clone()
        };
        match self.core.export_anki_tsv(level, -1) {
            Ok(tsv) => match platform.export_tsv_dialog("kotojp_anki.tsv", &tsv) {
                Ok(Some(_)) => {
                    self.backup_is_error = false;
                    self.backup_status = "Đã xuất thẻ sang Anki (.tsv) thành công!".into();
                }
                Ok(None) => {}
                Err(e) => {
                    self.backup_is_error = true;
                    self.backup_status = format!("Không thể lưu tệp TSV: {}", e);
                }
            },
            Err(e) => {
                self.backup_is_error = true;
                self.backup_status = format!("Không thể xuất Anki TSV: {}", e);
            }
        }
    }

    pub fn pick_auto_backup_dir_via(&mut self, platform: &dyn PlatformBridge) {
        match platform.pick_auto_backup_dir() {
            Ok(Some(dir)) if !dir.trim().is_empty() => {
                self.auto_backup_dir = dir.clone();
                let _ = self.core.set_setting("auto_backup_dir".into(), dir.clone());
                self.backup_is_error = false;
                self.backup_status = "Đã bật tự động sao lưu vào thư mục đã chọn.".into();
                self.run_auto_backup_quietly(platform);
            }
            Ok(_) => {}
            Err(e) => {
                self.backup_is_error = true;
                self.backup_status = format!("Không thể chọn thư mục: {}", e);
            }
        }
    }

    pub fn clear_auto_backup_dir(&mut self) {
        self.auto_backup_dir.clear();
        let _ = self
            .core
            .set_setting("auto_backup_dir".into(), String::new());
        self.backup_is_error = false;
        self.backup_status = "Đã tắt tự động sao lưu.".into();
    }

    pub fn run_auto_backup_quietly(&mut self, platform: &dyn PlatformBridge) {
        if self.auto_backup_dir.trim().is_empty() {
            return;
        }
        if let Ok(json) = self.core.export_backup_json()
            && let Err(e) = platform.write_auto_backup(&self.auto_backup_dir, &json)
        {
            self.backup_is_error = true;
            self.backup_status = format!("Tự động sao lưu thất bại: {}", e);
        }
    }

    /// Passive daily auto-update check (at most once per 24h via `last_update_check_at`).
    pub fn maybe_check_update_daily(&mut self, platform: &dyn PlatformBridge) {
        let now_sec = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let last = self
            .core
            .get_setting("last_update_check_at".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        if now_sec.saturating_sub(last) >= 86_400 {
            let _ = self
                .core
                .set_setting("last_update_check_at".into(), now_sec.to_string());
            self.silent_update_check = true;
            platform.trigger_check_update();
        }
    }

    pub fn import_backup_via(&mut self, platform: &dyn PlatformBridge) {
        match platform.import_backup_dialog() {
            Ok(Some((name, txt))) => {
                let res = if name.to_ascii_lowercase().ends_with(".kotojp")
                    || txt.contains("\"cards\"")
                {
                    self.core.import_backup_json(txt).map(|r| {
                        format!(
                            "Đã khôi phục {} thẻ và {} lượt ôn!",
                            r.cards_updated, r.logs_added
                        )
                    })
                } else {
                    self.core
                        .import_legacy_progress_json(txt)
                        .map(|n| format!("Đã nhập tiến độ cũ ({} mục)!", n))
                };
                match res {
                    Ok(msg) => {
                        self.backup_is_error = false;
                        self.backup_status = msg;
                        self.reload_synced_settings();
                        self.can_undo_fc = self.core.can_undo_review();
                        self.reload_dict_lookup();
                        self.refresh_stats();
                        self.refresh_fc_preview();
                    }
                    Err(e) => {
                        self.backup_is_error = true;
                        self.backup_status = format!("Không thể khôi phục: {}", e);
                    }
                }
            }
            Ok(None) => {}
            Err(e) => {
                self.backup_is_error = true;
                self.backup_status = format!("Không thể mở tệp: {}", e);
            }
        }
    }

    pub fn apply_platform_event(&mut self, ev: PlatformEvent) {
        match ev {
            PlatformEvent::OpenSpotlight => self.open_spotlight(),
            PlatformEvent::OpenQuickLookup(q) => self.open_quick_lookup(q),
            PlatformEvent::LanSyncStarted(session) => {
                self.lan_sync_is_error = false;
                self.lan_sync_status =
                    "Mở KotoJP trên điện thoại → Thống kê → Quét QR đồng bộ PC.".into();
                self.lan_sync_session = Some(session);
            }
            PlatformEvent::LanSyncCompleted(msg) => {
                self.lan_sync_session = None;
                self.lan_sync_is_error = false;
                self.lan_sync_status = msg;
                self.reload_synced_settings();
                self.can_undo_fc = self.core.can_undo_review();
                self.reload_dict_lookup();
                self.refresh_stats();
                self.refresh_fc_preview();
            }
            PlatformEvent::LanSyncError(err) => {
                self.lan_sync_is_error = true;
                self.lan_sync_status = err;
            }
            PlatformEvent::LanSyncStopped => {
                self.lan_sync_session = None;
                if !self.lan_sync_is_error {
                    self.lan_sync_status.clear();
                }
            }
            PlatformEvent::TtsNotice(msg) => {
                self.tts_notice = Some(msg);
            }
            PlatformEvent::UpdateCheckDone(res) => {
                let was_silent = self.silent_update_check;
                self.silent_update_check = false;
                match res {
                    Ok(info) => {
                        self.update.current_version = info.current_version;
                        self.update.latest_version = info.latest_version;
                        self.update.size_bytes = info.size_bytes;
                        self.update.release_notes = info.release_notes;
                        self.update.verified = info.verified;
                        if info.up_to_date {
                            if !was_silent {
                                self.update.phase = UpdatePhase::UpToDate;
                                self.update.message = format!(
                                    "Bạn đang dùng bản mới nhất (v{}).",
                                    self.update.current_version
                                );
                            }
                        } else {
                            self.update.phase = UpdatePhase::Available;
                            self.update.message.clear();
                        }
                    }
                    Err(err) => {
                        if !was_silent {
                            self.update.phase = UpdatePhase::Error;
                            self.update.message = err;
                        }
                    }
                }
            }
            PlatformEvent::UpdateProgress(p) => {
                self.update.downloaded = p.downloaded;
                self.update.total = p.total;
                self.update.percent = p.percent;
                self.update.message = p.message;
                self.update.phase = match p.stage.as_str() {
                    "verifying" => UpdatePhase::Verifying,
                    "testing" => UpdatePhase::Testing,
                    "installing" => UpdatePhase::Installing,
                    _ => UpdatePhase::Downloading,
                };
            }
            PlatformEvent::UpdateInstallError(err) => {
                self.update.phase = UpdatePhase::Error;
                self.update.message = err;
            }
        }
    }
}
