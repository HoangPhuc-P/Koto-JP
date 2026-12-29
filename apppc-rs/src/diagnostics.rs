use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const MAX_LOG_FILE_BYTES: u64 = 256 * 1024;
const MAX_RING_ENTRIES: usize = 200;
const MAX_ENTRY_CHARS: usize = 512;
const LOG_FILENAME: &str = "kotojp-diagnostics.log";
const ROTATED_LOG_FILENAME: &str = "kotojp-diagnostics.log.1";

static GLOBAL_LOGGER: OnceLock<DiagnosticLogger> = OnceLock::new();

pub struct DiagnosticLogger {
    inner: Mutex<LoggerState>,
}

struct LoggerState {
    log_path: PathBuf,
    rotated_path: PathBuf,
    ring: VecDeque<String>,
}

impl DiagnosticLogger {
    pub fn new(data_dir: &Path) -> Self {
        let log_path = data_dir.join(LOG_FILENAME);
        let rotated_path = data_dir.join(ROTATED_LOG_FILENAME);
        let mut ring = VecDeque::with_capacity(MAX_RING_ENTRIES);
        if let Ok(existing) = std::fs::read_to_string(&log_path) {
            let tail: Vec<&str> = existing.lines().rev().take(MAX_RING_ENTRIES).collect();
            for line in tail.into_iter().rev() {
                ring.push_back(line.to_string());
            }
        }
        Self {
            inner: Mutex::new(LoggerState {
                log_path,
                rotated_path,
                ring,
            }),
        }
    }

    pub fn log_event(&self, category: &str, message: &str) {
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let sanitized = sanitize_entry(message);
        let cat = sanitize_category(category);
        let line = format!("[{ts}] [{cat}] {sanitized}");

        let Ok(mut state) = self.inner.lock() else {
            return;
        };
        if state.ring.len() >= MAX_RING_ENTRIES {
            state.ring.pop_front();
        }
        state.ring.push_back(line.clone());

        if let Some(parent) = state.log_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let line_bytes = (line.len() + 1) as u64;
        rotate_if_needed(&state.log_path, &state.rotated_path, line_bytes);
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&state.log_path)
        {
            let _ = writeln!(file, "{line}");
        }
    }

    pub fn read_tail(&self, max_lines: usize) -> String {
        let Ok(state) = self.inner.lock() else {
            return String::new();
        };
        let n = max_lines.min(state.ring.len());
        let start = state.ring.len().saturating_sub(n);
        state
            .ring
            .iter()
            .skip(start)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn rotate_if_needed(log_path: &Path, rotated_path: &Path, incoming_bytes: u64) {
    let cur_len = std::fs::metadata(log_path).map(|m| m.len()).unwrap_or(0);
    if cur_len.saturating_add(incoming_bytes) > MAX_LOG_FILE_BYTES {
        let _ = std::fs::remove_file(rotated_path);
        let _ = std::fs::rename(log_path, rotated_path);
    }
}

fn sanitize_category(category: &str) -> String {
    let cleaned: String = category
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
        .take(32)
        .collect();
    if cleaned.is_empty() {
        "app".to_string()
    } else {
        cleaned
    }
}

fn has_kv_secret(lower: &str, key: &str) -> bool {
    let mut from = 0;
    while let Some(rel) = lower[from..].find(key) {
        let idx = from + rel;
        let boundary_ok = idx == 0 || !lower.as_bytes()[idx - 1].is_ascii_alphanumeric();
        if boundary_ok {
            return true;
        }
        from = idx + key.len();
    }
    false
}

fn redact_user_home_paths(input: &str) -> String {
    let mut out = input.to_string();
    for prefix in ["C:\\Users\\", "c:\\users\\", "C:/Users/", "c:/users/"] {
        let sep = if prefix.contains('\\') { '\\' } else { '/' };
        let mut cursor = 0;
        while let Some(rel) = out[cursor..].find(prefix) {
            let name_start = cursor + rel + prefix.len();
            let Some(name_rel_end) = out[name_start..].find(['\\', '/']) else {
                break;
            };
            let name_end = name_start + name_rel_end;
            if name_end > name_start {
                let replacement = format!("{prefix}<user>{sep}");
                out.replace_range(cursor + rel..=name_end, &replacement);
                cursor = cursor + rel + replacement.len();
            } else {
                cursor = name_end + 1;
            }
        }
    }
    for prefix in ["/Users/", "/home/"] {
        let mut cursor = 0;
        while let Some(rel) = out[cursor..].find(prefix) {
            let name_start = cursor + rel + prefix.len();
            let Some(name_rel_end) = out[name_start..].find('/') else {
                break;
            };
            let name_end = name_start + name_rel_end;
            if name_end > name_start {
                let replacement = format!("{prefix}<user>/");
                out.replace_range(cursor + rel..=name_end, &replacement);
                cursor = cursor + rel + replacement.len();
            } else {
                cursor = name_end + 1;
            }
        }
    }
    out
}

pub(crate) fn sanitize_entry(message: &str) -> String {
    let single_line: String = message
        .chars()
        .map(|c| {
            if c == '\r' || c == '\n' || c == '\t' {
                ' '
            } else {
                c
            }
        })
        .take(MAX_ENTRY_CHARS)
        .collect();
    let trimmed = single_line.trim();
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("kotoenc1:")
        || lower.contains("kotoenc2:")
        || has_kv_secret(&lower, "passphrase=")
        || has_kv_secret(&lower, "password=")
        || has_kv_secret(&lower, "secret=")
        || has_kv_secret(&lower, "key=")
        || has_kv_secret(&lower, "pin=")
        || has_kv_secret(&lower, "token=")
    {
        return "[redacted sensitive content]".to_string();
    }
    redact_user_home_paths(trimmed)
}

pub fn init(data_dir: &Path) {
    let _ = GLOBAL_LOGGER.set(DiagnosticLogger::new(data_dir));
}

pub fn log_event(category: &str, message: &str) {
    if let Some(logger) = GLOBAL_LOGGER.get() {
        logger.log_event(category, message);
    }
}

pub fn read_tail(max_lines: usize) -> String {
    GLOBAL_LOGGER
        .get()
        .map(|l| l.read_tail(max_lines))
        .unwrap_or_default()
}

pub fn format_export_content(summary: &str, tail: &str) -> String {
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;
    let ver = crate::updater::CURRENT_VERSION;
    let clean_summary = summary.trim();
    let mut out = String::new();
    out.push_str(&format!(
        "KotoJP v{ver} Diagnostic Report ({os}/{arch})\n\
         Privacy: Local-only log. Zero telemetry, zero network calls, zero passphrases or backups.\n\
         ================================================================================\n"
    ));
    if !clean_summary.is_empty() {
        out.push_str("\n[Summary]\n");
        out.push_str(clean_summary);
        out.push('\n');
    }
    out.push_str("\n[Recent Events]\n");
    if tail.trim().is_empty() {
        out.push_str("(no diagnostic events recorded)\n");
    } else {
        out.push_str(tail);
        out.push('\n');
    }
    out
}

pub fn export_diagnostic_log_dialog(summary: &str) -> Result<Option<String>, String> {
    let Some(path) = rfd::FileDialog::new()
        .set_file_name("kotojp-diagnostics.log")
        .add_filter("Diagnostic Log", &["log", "txt"])
        .save_file()
    else {
        return Ok(None);
    };
    let tail = read_tail(MAX_RING_ENTRIES);
    let content = format_export_content(summary, &tail);
    std::fs::write(&path, content.as_bytes())
        .map_err(|e| format!("Không thể ghi tệp nhật ký chẩn đoán: {e}"))?;
    Ok(Some(path.display().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diagnostics_redact_secrets_and_home_paths() {
        for sensitive in [
            "key=abcd1234",
            "kotojp://sync?ip=1.2.3.4&pin=987654",
            "Authorization token=xyz999",
            "KOTOENC2:deadbeefcafe",
            "KOTOENC1:abcdef",
            "passphrase=my-pass",
            "password=hunter2",
            "secret=top",
        ] {
            assert_eq!(
                sanitize_entry(sensitive),
                "[redacted sensitive content]",
                "expected redaction for {sensitive}"
            );
        }
        assert_eq!(
            sanitize_entry(r"failed to open C:\Users\Alice\Documents\kotojp.db"),
            r"failed to open C:\Users\<user>\Documents\kotojp.db"
        );
        assert_eq!(
            sanitize_entry(
                "failed to open /Users/bob/Library/Application Support/KotoJP/kotojp.db"
            ),
            "failed to open /Users/<user>/Library/Application Support/KotoJP/kotojp.db"
        );
        assert_eq!(
            sanitize_entry("failed to open /home/charlie/.local/share/kotojp.db"),
            "failed to open /home/<user>/.local/share/kotojp.db"
        );
    }

    #[test]
    fn test_diagnostics_rotation_and_export() {
        let dir = std::env::temp_dir().join(format!("kotojp_diag_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let logger = DiagnosticLogger::new(&dir);
        let payload = "x".repeat(450);
        // Write enough entries to exceed 256 KB and trigger rotation.
        for i in 0..700 {
            logger.log_event("test", &format!("event-{i:04} {payload}"));
        }
        // Sensitive payload must be redacted.
        logger.log_event("sync", "passphrase=supersecret");
        logger.log_event("sync", "KOTOENC1:abcdef123456");

        let log_path = dir.join(LOG_FILENAME);
        let rotated_path = dir.join(ROTATED_LOG_FILENAME);
        assert!(log_path.exists(), "active log must exist");
        assert!(rotated_path.exists(), "rotated log must exist after 256KB");
        assert!(
            std::fs::metadata(&log_path).unwrap().len() <= MAX_LOG_FILE_BYTES,
            "active log must stay within 256KB cap"
        );

        let tail = logger.read_tail(10);
        assert!(tail.contains("event-0699"));
        assert!(!tail.contains("supersecret"));
        assert!(!tail.contains("abcdef123456"));
        assert!(tail.contains("[redacted sensitive content]"));

        let report = format_export_content("Vocab: 7115\nDict: 23000", &tail);
        assert!(report.contains("KotoJP v"));
        assert!(report.contains("[Summary]"));
        assert!(report.contains("Vocab: 7115"));
        assert!(report.contains("[Recent Events]"));
        assert!(report.contains("event-0699"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
