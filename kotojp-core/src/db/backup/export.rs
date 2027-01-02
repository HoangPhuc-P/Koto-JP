use super::codec::serialize_backup_payload;
use super::{
    BackupCard, BackupExamHistory, BackupGrammarProgress, BackupGrammarReviewLog, BackupGrammarSrs,
    BackupKanjiReviewLog, BackupKanjiSrs, BackupPayload, BackupReadingProgress, BackupReviewLog,
    BackupSetting, BACKUP_FORMAT_VERSION,
};
use crate::db::{now_unix_ms, Database, SYNCABLE_SETTINGS};
use crate::error::KotoJpError;
use crate::models::{CustomVocabRecord, UserNoteRecord};

type V42BackupItems = (
    Vec<BackupGrammarSrs>,
    Vec<BackupGrammarReviewLog>,
    Vec<BackupReadingProgress>,
);

type V50BackupItems = (
    Vec<BackupKanjiSrs>,
    Vec<BackupKanjiReviewLog>,
    Vec<BackupExamHistory>,
);

impl Database {
    pub fn export_backup_json(&self) -> Result<String, KotoJpError> {
        let device_id = self.get_device_id()?;
        let exported_at = now_unix_ms();

        let mut cards = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT vocab_id, state, stability, difficulty, elapsed_days, scheduled_days,
                        reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at,
                        COALESCE(favorite_updated_at, 0), COALESCE(mastered_updated_at, 0)
                 FROM srs_cards",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(BackupCard {
                    vocab_id: r.get(0)?,
                    state: r.get(1)?,
                    stability: r.get(2)?,
                    difficulty: r.get(3)?,
                    elapsed_days: r.get(4)?,
                    scheduled_days: r.get(5)?,
                    reps: r.get(6)?,
                    lapses: r.get(7)?,
                    due_at: r.get(8)?,
                    last_review: r.get(9)?,
                    is_favorite: r.get::<_, i32>(10)? != 0,
                    is_mastered: r.get::<_, i32>(11)? != 0,
                    updated_at: r.get(12)?,
                    favorite_updated_at: r.get(13)?,
                    mastered_updated_at: r.get(14)?,
                })
            })?;
            for r in rows {
                cards.push(r?);
            }
        }

        let mut review_logs = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, vocab_id, rating, state_before, elapsed_days, scheduled_days, reviewed_at, duration_ms
                 FROM review_logs",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(BackupReviewLog {
                    id: r.get(0)?,
                    vocab_id: r.get(1)?,
                    rating: r.get(2)?,
                    state_before: r.get(3)?,
                    elapsed_days: r.get(4)?,
                    scheduled_days: r.get(5)?,
                    reviewed_at: r.get(6)?,
                    duration_ms: r.get(7)?,
                })
            })?;
            for r in rows {
                review_logs.push(r?);
            }
        }

        let mut settings = Vec::new();
        {
            let placeholders = SYNCABLE_SETTINGS
                .iter()
                .map(|_| "?")
                .collect::<Vec<_>>()
                .join(", ");
            let sql = format!(
                "SELECT key, value, updated_at FROM app_settings WHERE key IN ({placeholders})"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows =
                stmt.query_map(rusqlite::params_from_iter(SYNCABLE_SETTINGS.iter()), |r| {
                    Ok(BackupSetting {
                        key: r.get(0)?,
                        value: r.get(1)?,
                        updated_at: r.get(2)?,
                    })
                })?;
            for r in rows {
                settings.push(r?);
            }
        }

        let (custom_vocab, user_notes) = self.export_ext_backup_items()?;
        let grammar_progress = self.export_grammar_progress_items()?;
        let (grammar_srs, grammar_review_logs, reading_progress) =
            self.export_v42_backup_items()?;
        let (kanji_srs, kanji_review_logs, exam_history) = self.export_v50_backup_items()?;
        let payload = BackupPayload {
            format_version: Some(BACKUP_FORMAT_VERSION),
            device_id,
            exported_at,
            cards,
            review_logs,
            settings,
            custom_vocab,
            user_notes,
            grammar_progress,
            grammar_srs,
            grammar_review_logs,
            reading_progress,
            kanji_srs,
            kanji_review_logs,
            exam_history,
        };
        serialize_backup_payload(&payload)
    }

    pub(crate) fn export_ext_backup_items(
        &self,
    ) -> Result<(Vec<CustomVocabRecord>, Vec<UserNoteRecord>), KotoJpError> {
        let mut custom = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi, note, updated_at, deleted
                 FROM custom_vocab",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(CustomVocabRecord {
                    id: r.get(0)?,
                    kanji: r.get(1)?,
                    hiragana: r.get(2)?,
                    romaji: r.get(3)?,
                    hanviet: r.get(4)?,
                    meaning: r.get(5)?,
                    word_type: r.get(6)?,
                    level: r.get(7)?,
                    example_jp: r.get(8)?,
                    example_vi: r.get(9)?,
                    note: r.get(10)?,
                    updated_at: r.get(11)?,
                    deleted: r.get::<_, i32>(12)? != 0,
                })
            })?;
            for r in rows {
                custom.push(r?);
            }
        }

        let mut notes = Vec::new();
        {
            let mut stmt = self
                .conn
                .prepare("SELECT vocab_id, note, updated_at FROM user_notes")?;
            let rows = stmt.query_map([], |r| {
                Ok(UserNoteRecord {
                    vocab_id: r.get(0)?,
                    note: r.get(1)?,
                    updated_at: r.get(2)?,
                })
            })?;
            for r in rows {
                notes.push(r?);
            }
        }

        Ok((custom, notes))
    }

    fn export_grammar_progress_items(&self) -> Result<Vec<BackupGrammarProgress>, KotoJpError> {
        let mut out = Vec::new();
        let mut stmt = self
            .conn
            .prepare("SELECT grammar_id, is_mastered, updated_at FROM grammar_progress")?;
        let rows = stmt.query_map([], |r| {
            Ok(BackupGrammarProgress {
                grammar_id: r.get(0)?,
                is_mastered: r.get::<_, i32>(1)? != 0,
                updated_at: r.get(2)?,
            })
        })?;
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    fn export_v42_backup_items(&self) -> Result<V42BackupItems, KotoJpError> {
        let mut grammar_srs = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT grammar_id, state, stability, difficulty, elapsed_days, scheduled_days,
                        reps, lapses, due_at, last_review, updated_at
                 FROM grammar_srs",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(BackupGrammarSrs {
                    grammar_id: r.get(0)?,
                    state: r.get(1)?,
                    stability: r.get(2)?,
                    difficulty: r.get(3)?,
                    elapsed_days: r.get(4)?,
                    scheduled_days: r.get(5)?,
                    reps: r.get(6)?,
                    lapses: r.get(7)?,
                    due_at: r.get(8)?,
                    last_review: r.get(9)?,
                    updated_at: r.get(10)?,
                })
            })?;
            for r in rows {
                grammar_srs.push(r?);
            }
        }

        let mut grammar_logs = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, grammar_id, rating, state_before, elapsed_days, scheduled_days,
                        reviewed_at, duration_ms
                 FROM grammar_review_logs",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(BackupGrammarReviewLog {
                    id: r.get(0)?,
                    grammar_id: r.get(1)?,
                    rating: r.get(2)?,
                    state_before: r.get(3)?,
                    elapsed_days: r.get(4)?,
                    scheduled_days: r.get(5)?,
                    reviewed_at: r.get(6)?,
                    duration_ms: r.get(7)?,
                })
            })?;
            for r in rows {
                grammar_logs.push(r?);
            }
        }

        let mut reading_progress = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT reading_id, best_score, total_questions, attempts, completed_at, updated_at
                 FROM reading_progress",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(BackupReadingProgress {
                    reading_id: r.get(0)?,
                    best_score: r.get(1)?,
                    total_questions: r.get(2)?,
                    attempts: r.get(3)?,
                    completed_at: r.get(4)?,
                    updated_at: r.get(5)?,
                })
            })?;
            for r in rows {
                reading_progress.push(r?);
            }
        }

        Ok((grammar_srs, grammar_logs, reading_progress))
    }

    fn export_v50_backup_items(&self) -> Result<V50BackupItems, KotoJpError> {
        let mut kanji_srs = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT kanji_char, state, stability, difficulty, due_at, last_review,
                        reps, lapses, is_mastered, best_stroke_score, updated_at
                 FROM kanji_srs",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(BackupKanjiSrs {
                    kanji_char: r.get(0)?,
                    state: r.get(1)?,
                    stability: r.get(2)?,
                    difficulty: r.get(3)?,
                    due_at: r.get(4)?,
                    last_review: r.get(5)?,
                    reps: r.get(6)?,
                    lapses: r.get(7)?,
                    is_mastered: r.get::<_, i32>(8)? != 0,
                    best_stroke_score: r.get(9)?,
                    updated_at: r.get(10)?,
                })
            })?;
            for r in rows {
                kanji_srs.push(r?);
            }
        }

        let mut kanji_logs = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT kanji_char, rating, stroke_score, duration_ms, reviewed_at
                 FROM kanji_review_logs",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(BackupKanjiReviewLog {
                    kanji_char: r.get(0)?,
                    rating: r.get(1)?,
                    stroke_score: r.get(2)?,
                    duration_ms: r.get(3)?,
                    reviewed_at: r.get(4)?,
                })
            })?;
            for r in rows {
                kanji_logs.push(r?);
            }
        }

        let mut exam_history = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, jlpt_level, preset, total_score, passed, section_scores_json, taken_at
                 FROM exam_history",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(BackupExamHistory {
                    id: r.get(0)?,
                    jlpt_level: r.get(1)?,
                    preset: r.get(2)?,
                    total_score: r.get(3)?,
                    passed: r.get::<_, i32>(4)? != 0,
                    section_scores_json: r.get(5)?,
                    taken_at: r.get(6)?,
                })
            })?;
            for r in rows {
                exam_history.push(r?);
            }
        }

        Ok((kanji_srs, kanji_logs, exam_history))
    }
}
