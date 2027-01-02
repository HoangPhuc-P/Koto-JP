pub(crate) mod codec;
mod export;
mod import;

use super::Database;
use crate::error::KotoJpError;
use crate::models::{CloudSyncOutcome, CustomVocabRecord, UserNoteRecord};
use serde::{Deserialize, Serialize};

pub use codec::is_valid_sync_setting;

pub(crate) const MAX_BACKUP_JSON_BYTES: usize = 32 * 1024 * 1024;
pub(crate) const BACKUP_FORMAT_VERSION: i32 = 2;
pub(crate) const KNOWN_BACKUP_KEYS: &[&str] = &[
    "cards",
    "custom_vocab",
    "review_logs",
    "grammar_cards",
    "grammar_progress",
    "grammar_srs",
    "grammar_review_logs",
    "reading_progress",
    "kanji_srs",
    "kanji_review_logs",
    "exam_history",
    "settings",
    "user_notes",
];

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct LegacyUserProgress {
    #[serde(default)]
    pub(crate) favorites: Vec<String>,
    #[serde(default)]
    pub(crate) mastered: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupReviewLog {
    pub(crate) id: String,
    pub(crate) vocab_id: String,
    pub(crate) rating: i32,
    pub(crate) state_before: i32,
    pub(crate) elapsed_days: i32,
    pub(crate) scheduled_days: i32,
    pub(crate) reviewed_at: i64,
    pub(crate) duration_ms: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupSetting {
    pub(crate) key: String,
    pub(crate) value: String,
    pub(crate) updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BackupGrammarProgress {
    pub(crate) grammar_id: String,
    pub(crate) is_mastered: bool,
    pub(crate) updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupGrammarSrs {
    pub(crate) grammar_id: String,
    pub(crate) state: i32,
    pub(crate) stability: f64,
    pub(crate) difficulty: f64,
    pub(crate) elapsed_days: i32,
    pub(crate) scheduled_days: i32,
    pub(crate) reps: i32,
    pub(crate) lapses: i32,
    pub(crate) due_at: i64,
    pub(crate) last_review: i64,
    pub(crate) updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupGrammarReviewLog {
    pub(crate) id: String,
    pub(crate) grammar_id: String,
    pub(crate) rating: i32,
    pub(crate) state_before: i32,
    pub(crate) elapsed_days: i32,
    pub(crate) scheduled_days: i32,
    pub(crate) reviewed_at: i64,
    pub(crate) duration_ms: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BackupReadingProgress {
    pub(crate) reading_id: String,
    pub(crate) best_score: i32,
    pub(crate) total_questions: i32,
    pub(crate) attempts: i32,
    pub(crate) completed_at: i64,
    pub(crate) updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupKanjiSrs {
    pub(crate) kanji_char: String,
    pub(crate) state: i32,
    pub(crate) stability: f64,
    pub(crate) difficulty: f64,
    pub(crate) due_at: i64,
    pub(crate) last_review: i64,
    pub(crate) reps: i32,
    pub(crate) lapses: i32,
    pub(crate) is_mastered: bool,
    #[serde(default)]
    pub(crate) best_stroke_score: i32,
    pub(crate) updated_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BackupKanjiReviewLog {
    pub(crate) kanji_char: String,
    pub(crate) rating: i32,
    #[serde(default)]
    pub(crate) stroke_score: i32,
    #[serde(default)]
    pub(crate) duration_ms: i64,
    pub(crate) reviewed_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct BackupExamHistory {
    pub(crate) id: String,
    pub(crate) jlpt_level: String,
    pub(crate) preset: String,
    pub(crate) total_score: i32,
    pub(crate) passed: bool,
    #[serde(default = "default_section_scores_json")]
    pub(crate) section_scores_json: String,
    pub(crate) taken_at: i64,
}

fn default_section_scores_json() -> String {
    "[]".to_string()
}

/// Internal backup card schema mirroring `SrsCardRecord` plus `mastered_updated_at`
/// so the UniFFI `SrsCardRecord` ABI remains 100% frozen while supporting LWW un-master sync.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupCard {
    pub(crate) vocab_id: String,
    pub(crate) state: i32,
    pub(crate) stability: f64,
    pub(crate) difficulty: f64,
    pub(crate) elapsed_days: i32,
    pub(crate) scheduled_days: i32,
    pub(crate) reps: i32,
    pub(crate) lapses: i32,
    pub(crate) due_at: i64,
    pub(crate) last_review: i64,
    pub(crate) is_favorite: bool,
    pub(crate) is_mastered: bool,
    pub(crate) updated_at: i64,
    #[serde(default)]
    pub(crate) favorite_updated_at: i64,
    #[serde(default)]
    pub(crate) mastered_updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct BackupPayload {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) format_version: Option<i32>,
    #[serde(default)]
    pub(crate) device_id: String,
    #[serde(default)]
    pub(crate) exported_at: i64,
    #[serde(default)]
    pub(crate) cards: Vec<BackupCard>,
    #[serde(default)]
    pub(crate) review_logs: Vec<BackupReviewLog>,
    #[serde(default)]
    pub(crate) settings: Vec<BackupSetting>,
    #[serde(default)]
    pub(crate) custom_vocab: Vec<CustomVocabRecord>,
    #[serde(default)]
    pub(crate) user_notes: Vec<UserNoteRecord>,
    #[serde(default)]
    pub(crate) grammar_progress: Vec<BackupGrammarProgress>,
    #[serde(default)]
    pub(crate) grammar_srs: Vec<BackupGrammarSrs>,
    #[serde(default)]
    pub(crate) grammar_review_logs: Vec<BackupGrammarReviewLog>,
    #[serde(default)]
    pub(crate) reading_progress: Vec<BackupReadingProgress>,
    #[serde(default)]
    pub(crate) kanji_srs: Vec<BackupKanjiSrs>,
    #[serde(default)]
    pub(crate) kanji_review_logs: Vec<BackupKanjiReviewLog>,
    #[serde(default)]
    pub(crate) exam_history: Vec<BackupExamHistory>,
}

impl Database {
    pub fn merge_cloud_backup_and_export(
        &mut self,
        existing_content: Option<&str>,
        passphrase: Option<&str>,
    ) -> Result<CloudSyncOutcome, KotoJpError> {
        let pass = passphrase.map(str::trim).filter(|p| !p.is_empty());
        let mut had_remote = false;
        let mut cards_merged = 0i32;
        let mut cards_updated = 0i32;
        let mut logs_added = 0i32;
        let mut grammar_merged = 0i32;
        let mut reading_merged = 0i32;

        if let Some(raw) = existing_content.map(str::trim).filter(|s| !s.is_empty()) {
            had_remote = true;
            let json_str = codec::decode_cloud_backup(raw, pass)?;
            let (res, gm, rm) = self.import_backup_json_detailed(&json_str)?;
            cards_merged = res.cards_merged;
            cards_updated = res.cards_updated;
            logs_added = res.logs_added;
            grammar_merged = gm;
            reading_merged = rm;
        }

        let fresh_json = self.export_backup_json()?;
        let merged_content = codec::encode_cloud_backup(&fresh_json, pass)?;

        Ok(CloudSyncOutcome {
            merged_content,
            cards_merged,
            cards_updated,
            logs_added,
            grammar_merged,
            reading_merged,
            had_remote,
        })
    }
}
