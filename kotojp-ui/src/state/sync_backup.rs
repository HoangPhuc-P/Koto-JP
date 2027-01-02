use super::{KotoUiState, UpdatePhase};
use crate::platform::{PlatformBridge, PlatformEvent};
use std::io::Read as _;
use std::path::Path;

const MAGIC_PREFIX_READ_BYTES: usize = 16;

const BACKUP_SECTION_KEYS: &[&str] = &[
    "format_version",
    "cards",
    "custom_vocab",
    "review_logs",
    "grammar_cards",
    "grammar_review_logs",
    "reading_progress",
    "settings",
    "user_notes",
];

/// Read ONLY the first 16 bytes of a file to check for `KOTOENC1:` or `KOTOENC2:` magic prefixes.
pub fn has_encrypted_backup_prefix(path: &Path) -> bool {
    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; MAGIC_PREFIX_READ_BYTES];
    let Ok(n) = file.read(&mut head) else {
        return false;
    };
    let trimmed = head[..n].trim_ascii_start();
    trimmed.starts_with(b"KOTOENC1:") || trimmed.starts_with(b"KOTOENC2:")
}

/// Inspect JSON structure instead of substring heuristics to recognize full `.kotojp` backups.
pub fn is_backup_json_payload(txt: &str) -> bool {
    let trimmed = txt.trim_start();
    if trimmed.starts_with("KOTOENC1:") || trimmed.starts_with("KOTOENC2:") {
        return true;
    }
    let Ok(serde_json::Value::Object(map)) = serde_json::from_str::<serde_json::Value>(trimmed)
    else {
        return false;
    };
    BACKUP_SECTION_KEYS.iter().any(|k| map.contains_key(*k))
}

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
        let dir = self.auto_backup_dir.trim();
        if dir.is_empty() {
            return;
        }
        // Never leak plaintext kotojp-auto-backup.kotojp when encryption is enabled or an .enc file exists.
        let dir_path = Path::new(dir);
        let plain_is_enc = has_encrypted_backup_prefix(&dir_path.join("kotojp-auto-backup.kotojp"));
        if self.cloud_sync_encrypt
            || dir_path.join("kotojp-auto-backup.kotojp.enc").is_file()
            || plain_is_enc
        {
            return;
        }
        if let Ok(json) = self.core.export_backup_json()
            && let Err(e) = platform.write_auto_backup(&self.auto_backup_dir, &json)
        {
            self.backup_is_error = true;
            self.backup_status = format!("Tự động sao lưu thất bại: {}", e);
        }
    }

    pub fn sync_cloud_dir_via(&mut self, platform: &dyn PlatformBridge) {
        if self.auto_backup_dir.trim().is_empty() {
            self.backup_is_error = true;
            self.backup_status = "Vui lòng chọn thư mục đồng bộ trước.".into();
            return;
        }
        if self.cloud_sync_encrypt && self.cloud_sync_passphrase.trim().is_empty() {
            self.backup_is_error = true;
            self.backup_status =
                "Vui lòng nhập mật khẩu mã hóa (hoặc tắt chế độ mã hóa .kotojp.enc).".into();
            return;
        }
        let pass = if self.cloud_sync_encrypt {
            Some(self.cloud_sync_passphrase.trim())
        } else {
            None
        };
        match platform.sync_auto_backup_dir(&self.auto_backup_dir, &self.core, pass) {
            Ok(outcome) => {
                self.backup_is_error = false;
                let remote_note = if outcome.had_remote {
                    "Đã hợp nhất 2 chiều"
                } else {
                    "Đã khởi tạo bản sao lưu mới"
                };
                let summary = format!(
                    "{remote_note}: +{} thẻ mới, {} cập nhật, +{} lượt ôn, {} ngữ pháp, {} đọc hiểu.",
                    outcome.cards_merged,
                    outcome.cards_updated,
                    outcome.logs_added,
                    outcome.grammar_merged,
                    outcome.reading_merged
                );
                self.cloud_sync_summary = summary.clone();
                self.backup_status = summary;
                self.reload_synced_settings();
                self.can_undo_fc = self.core.can_undo_review();
                self.reload_dict_lookup();
                self.refresh_stats();
                self.refresh_fc_preview();
            }
            Err(e) => {
                self.backup_is_error = true;
                self.backup_status = format!("Đồng bộ Cloud thất bại: {}", e);
            }
        }
    }

    pub fn refresh_audio_cache_stats(&mut self, platform: &dyn PlatformBridge) {
        let (bytes, files) = platform.tts_cache_stats();
        self.audio_cache_bytes = bytes;
        self.audio_cache_files = files;
    }

    pub fn prefetch_audio_level_via(&mut self, level: &str, platform: &dyn PlatformBridge) {
        let mut texts: Vec<String> = Vec::new();
        if let Ok(res) =
            self.core
                .quick_lookup_with_level(String::new(), 1, -1, level.to_string(), 600, 0)
        {
            for e in res.entries {
                let t = if e.hiragana.is_empty() {
                    e.kanji
                } else {
                    e.hiragana
                };
                let trimmed = t.trim();
                if !trimmed.is_empty() && !texts.iter().any(|x| x == trimmed) {
                    texts.push(trimmed.to_string());
                }
            }
        }
        let total = texts.len();
        self.audio_prefetch_active = total > 0;
        self.audio_prefetch_done = 0;
        self.audio_prefetch_total = total;
        self.audio_prefetch_message = if total > 0 {
            format!("Đang tạo bộ đệm VOICEVOX cho {total} mục {level}...")
        } else {
            format!("Không có từ vựng để đệm cho {level}.")
        };
        if total > 0 {
            platform.prefetch_audio_pack(texts);
        }
    }

    pub fn clear_audio_cache_via(&mut self, platform: &dyn PlatformBridge) {
        match platform.clear_tts_cache() {
            Ok(()) => {
                self.audio_cache_bytes = 0;
                self.audio_cache_files = 0;
                self.audio_prefetch_active = false;
                self.audio_prefetch_message = "Đã xóa bộ đệm âm thanh offline.".into();
            }
            Err(e) => {
                self.audio_prefetch_message = format!("Không thể xóa bộ đệm: {}", e);
            }
        }
    }

    pub fn export_diagnostic_log_via(&mut self, platform: &dyn PlatformBridge) {
        let summary = format!(
            "KotoJP Diagnostics\nVersion: {}\nVocab: {}\nGrammar: {}\nReading: {}\nStreak: {} (Freezes: {})\nAudio cache: {} files / {} bytes\nAuto backup dir set: {}\n",
            self.update.current_version,
            self.stats.total_vocab,
            self.core.grammar_count().unwrap_or(0),
            self.core.reading_count().unwrap_or(0),
            self.stats.streak_days,
            self.daily_plan.streak_freezes,
            self.audio_cache_files,
            self.audio_cache_bytes,
            !self.auto_backup_dir.is_empty(),
        );
        match platform.export_diagnostic_log_dialog(&summary) {
            Ok(Some(path)) => {
                self.diagnostic_export_status = format!("Đã xuất nhật ký: {path}");
            }
            Ok(None) => {}
            Err(e) => {
                self.diagnostic_export_status = format!("Không thể xuất nhật ký: {e}");
            }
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
                    || is_backup_json_payload(&txt)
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

    pub fn import_anki_tsv_via(&mut self, platform: &dyn PlatformBridge) {
        match platform.import_backup_dialog() {
            Ok(Some((_name, txt))) => match self.core.import_anki_tsv(txt) {
                Ok(res) => {
                    self.backup_is_error = false;
                    self.backup_status = format!(
                        "Đã nhập {}/{} từ từ tệp Anki (.tsv) vào Từ của tôi!",
                        res.cards_updated, res.cards_merged
                    );
                    self.reload_dict_lookup();
                    self.refresh_stats();
                }
                Err(e) => {
                    self.backup_is_error = true;
                    self.backup_status = format!("Không thể nhập tệp Anki: {}", e);
                }
            },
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
                self.lan_sync_status = if self.lan_sync_session.is_some() {
                    format!("{err} (Mã QR vẫn đang mở, vui lòng thử lại.)")
                } else {
                    err
                };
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
            PlatformEvent::AudioPrefetchProgress {
                done,
                total,
                finished,
                message,
            } => {
                self.audio_prefetch_done = done;
                self.audio_prefetch_total = total;
                self.audio_prefetch_active = !finished;
                self.audio_prefetch_message = message;
            }
            PlatformEvent::CloudSyncDone(res) => match res {
                Ok(msg) => {
                    self.backup_is_error = false;
                    self.cloud_sync_summary = msg.clone();
                    self.backup_status = msg;
                    self.reload_synced_settings();
                    self.refresh_stats();
                    self.refresh_fc_preview();
                }
                Err(err) => {
                    self.backup_is_error = true;
                    self.backup_status = format!("Đồng bộ Cloud thất bại: {err}");
                }
            },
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kotoenc_magic_detection_and_backup_json_check() {
        let dir = tempfile::tempdir().unwrap();
        let p1 = dir.path().join("a.kotojp");
        std::fs::write(&p1, b"KOTOENC1:abc").unwrap();
        assert!(has_encrypted_backup_prefix(&p1));

        let p2 = dir.path().join("b.kotojp");
        std::fs::write(&p2, b" KOTOENC2:xyz").unwrap();
        assert!(has_encrypted_backup_prefix(&p2));

        let p3 = dir.path().join("c.kotojp");
        let mut padded = vec![b' '; 20];
        padded.extend_from_slice(b"KOTOENC2:xyz");
        std::fs::write(&p3, padded).unwrap();
        assert!(!has_encrypted_backup_prefix(&p3));

        assert!(is_backup_json_payload(r#"{"cards":[]}"#));
        assert!(is_backup_json_payload(r#"{"format_version":2}"#));
        assert!(is_backup_json_payload("KOTOENC2:abc"));
        assert!(!is_backup_json_payload(
            r#"{"note":"has word \"cards\" inside string"}"#
        ));
        assert!(!is_backup_json_payload(r#"[{"id":"vocab_1"}]"#));
        assert!(!is_backup_json_payload("{}"));
    }
}
