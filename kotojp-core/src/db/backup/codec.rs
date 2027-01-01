use super::{
    BackupCard, BackupPayload, LegacyUserProgress, KNOWN_BACKUP_KEYS, MAX_BACKUP_JSON_BYTES,
};
use crate::error::KotoJpError;
use crate::sync;

/// Encode a JSON backup payload for cloud storage: encrypts with `KOTOENC2:` + gzip when
/// `passphrase` is provided, or returns the raw JSON unchanged otherwise.
pub(crate) fn encode_cloud_backup(
    json_str: &str,
    passphrase: Option<&str>,
) -> Result<String, KotoJpError> {
    if let Some(p) = passphrase {
        sync::encrypt_backup_with_passphrase(json_str, p)
    } else {
        Ok(json_str.to_string())
    }
}

/// Decode a cloud backup string: handles `KOTOENC2:` (PBKDF2-HMAC-SHA256 + AES-256-GCM + gzip),
/// legacy `KOTOENC1:` (20k SHA-256 + AES-256-GCM + gzip), or plain UTF-8 JSON.
pub(crate) fn decode_cloud_backup(
    raw: &str,
    passphrase: Option<&str>,
) -> Result<String, KotoJpError> {
    if sync::is_encrypted_backup(raw) {
        let Some(p) = passphrase else {
            return Err(KotoJpError::InvalidInput {
                msg: "Tệp đồng bộ đám mây đang được mã hóa. Vui lòng nhập mật khẩu để giải mã."
                    .into(),
            });
        };
        sync::decrypt_backup_with_passphrase(raw, p)
    } else {
        Ok(raw.to_string())
    }
}

/// Gunzip raw `.kotojp.gz` bytes if gzip magic header (`0x1f, 0x8b`) is present, otherwise UTF-8.
#[allow(dead_code)]
pub(crate) fn decode_backup_bytes(bytes: &[u8]) -> Result<String, KotoJpError> {
    if bytes.len() >= 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
        sync::gunzip_utf8(bytes)
    } else {
        if bytes.len() > MAX_BACKUP_JSON_BYTES {
            return Err(KotoJpError::InvalidInput {
                msg: "Tệp sao lưu vượt quá kích thước an toàn (32 MB).".into(),
            });
        }
        String::from_utf8(bytes.to_vec()).map_err(|_| KotoJpError::InvalidInput {
            msg: "Nội dung tệp sao lưu không phải UTF-8 hợp lệ.".into(),
        })
    }
}

pub(crate) fn serialize_backup_payload(payload: &BackupPayload) -> Result<String, KotoJpError> {
    Ok(serde_json::to_string_pretty(payload)?)
}

pub(crate) fn parse_backup_payload(json_str: &str) -> Result<BackupPayload, KotoJpError> {
    if json_str.len() > MAX_BACKUP_JSON_BYTES {
        return Err(KotoJpError::InvalidInput {
            msg: "Tệp sao lưu vượt quá kích thước an toàn (32 MB).".into(),
        });
    }
    let clean = json_str.trim_start_matches('\u{FEFF}');
    let raw_val: serde_json::Value = serde_json::from_str(clean)?;
    let Some(obj) = raw_val.as_object() else {
        return Err(KotoJpError::InvalidInput {
            msg: "Tệp không phải bản sao lưu KotoJP hợp lệ.".into(),
        });
    };
    let has_format_version = obj
        .get("format_version")
        .and_then(|v| v.as_i64())
        .is_some_and(|n| n >= 1);
    let has_known_section = KNOWN_BACKUP_KEYS.iter().any(|k| obj.contains_key(*k));
    if !has_format_version && !has_known_section {
        return Err(KotoJpError::InvalidInput {
            msg: "Tệp không chứa dữ liệu sao lưu KotoJP hợp lệ.".into(),
        });
    }
    Ok(serde_json::from_value(raw_val)?)
}

pub(crate) fn parse_legacy_progress(json_str: &str) -> Result<LegacyUserProgress, KotoJpError> {
    if json_str.len() > MAX_BACKUP_JSON_BYTES {
        return Err(KotoJpError::InvalidInput {
            msg: "Tệp tiến độ vượt quá kích thước an toàn (32 MB).".into(),
        });
    }
    let clean = json_str.trim_start_matches('\u{FEFF}');
    Ok(serde_json::from_str(clean)?)
}

pub(crate) fn sanitize_card(c: &BackupCard) -> BackupCard {
    let stability = if c.stability.is_finite() {
        c.stability.clamp(0.0, 36_500.0)
    } else {
        0.0
    };
    let difficulty = if c.difficulty.is_finite() {
        c.difficulty.clamp(0.0, 10.0)
    } else {
        0.0
    };
    BackupCard {
        vocab_id: c.vocab_id.clone(),
        state: c.state.clamp(0, 3),
        stability,
        difficulty,
        elapsed_days: c.elapsed_days.max(0),
        scheduled_days: c.scheduled_days.clamp(0, 36_500),
        reps: c.reps.max(0),
        lapses: c.lapses.max(0),
        due_at: c.due_at.max(0),
        last_review: c.last_review.max(0),
        is_favorite: c.is_favorite,
        is_mastered: c.is_mastered,
        updated_at: c.updated_at.max(0),
        favorite_updated_at: c.favorite_updated_at.max(0),
        mastered_updated_at: c.mastered_updated_at.max(0),
    }
}

pub fn is_valid_sync_setting(key: &str, value: &str) -> bool {
    let trimmed = value.trim();
    match key {
        "fsrs_retention" => trimmed
            .parse::<f64>()
            .map(|r| r.is_finite() && (0.75..=0.97).contains(&r))
            .unwrap_or(false),
        "daily_goal" | "new_cards_per_day" => trimmed
            .parse::<i32>()
            .map(|n| (1..=5000).contains(&n))
            .unwrap_or(false),
        "target_jlpt_level" => {
            matches!(
                trimmed,
                "" | "ALL" | "BEGINNER" | "N5" | "N4" | "N3" | "N2" | "N1"
            )
        }
        "reminder_hour" => trimmed
            .parse::<i32>()
            .map(|h| (0..=23).contains(&h))
            .unwrap_or(false),
        "reminder_minute" => trimmed
            .parse::<i32>()
            .map(|m| (0..=59).contains(&m))
            .unwrap_or(false),
        "audio_online_fallback" | "cloud_sync_encrypted" | "advanced_srs_expanded" => {
            matches!(trimmed, "0" | "1")
        }
        "streak_freezes" => trimmed
            .parse::<i32>()
            .map(|n| (0..=3).contains(&n))
            .unwrap_or(false),
        _ => true,
    }
}
