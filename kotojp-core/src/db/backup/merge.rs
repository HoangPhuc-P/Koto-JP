use super::codec::{
    is_valid_sync_setting, parse_backup_payload, parse_legacy_progress, sanitize_card,
    serialize_backup_payload,
};
use super::{
    BackupCard, BackupExamHistory, BackupGrammarProgress, BackupGrammarReviewLog, BackupGrammarSrs,
    BackupKanjiReviewLog, BackupKanjiSrs, BackupPayload, BackupReadingProgress, BackupReviewLog,
    BackupSetting, BACKUP_FORMAT_VERSION,
};
use crate::db::{
    is_syncable_setting, normalize_jlpt_filter, now_unix_ms, now_unix_sec,
    reading::better_reading_score, Database, SYNCABLE_SETTINGS,
};
use crate::error::KotoJpError;
use crate::models::{BackupImportResult, CustomVocabRecord, UserNoteRecord};
use rusqlite::{params, OptionalExtension, Transaction};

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

type LocalCardMeta = (i64, i32, i32, i32, i64, i64, i64, f64);

/// Strictly commutative total order so `merge(A, B) == merge(B, A)` across devices.
fn srs_progress_key(
    reps: i32,
    last_review: i64,
    updated_at: i64,
    stability: f64,
) -> (i32, i64, i64, u64) {
    let s_norm = if stability.is_finite() && stability >= 0.0 {
        stability.to_bits()
    } else {
        0
    };
    (reps, last_review, updated_at, s_norm)
}

impl Database {
    pub fn import_legacy_progress_json(&self, json_str: &str) -> Result<i32, KotoJpError> {
        let prog = parse_legacy_progress(json_str)?;
        let now_s = now_unix_sec();
        let now_m = now_unix_ms();
        let mut updated = 0i32;

        let tx = self.conn.unchecked_transaction()?;
        for vid in &prog.favorites {
            let n = tx.execute(
                "INSERT INTO srs_cards (vocab_id, is_favorite, updated_at, favorite_updated_at) VALUES (?1, 1, 0, ?2)
                 ON CONFLICT(vocab_id) DO UPDATE SET is_favorite = 1, favorite_updated_at = MAX(favorite_updated_at, excluded.favorite_updated_at)",
                params![vid, now_m],
            )?;
            updated += n as i32;
        }
        for vid in &prog.mastered {
            let n = tx.execute(
                "INSERT INTO srs_cards (vocab_id, state, stability, difficulty, scheduled_days, reps, due_at, last_review, is_mastered, updated_at, mastered_updated_at)
                 VALUES (?1, 2, 21.0, 5.0, 21, 1, ?2, ?3, 1, ?4, ?4)
                 ON CONFLICT(vocab_id) DO UPDATE SET
                    is_mastered = 1,
                    state = CASE WHEN srs_cards.state = 0 THEN 2 ELSE srs_cards.state END,
                    stability = CASE WHEN srs_cards.stability <= 0.0 THEN 21.0 ELSE srs_cards.stability END,
                    difficulty = CASE WHEN srs_cards.difficulty <= 0.0 THEN 5.0 ELSE srs_cards.difficulty END,
                    scheduled_days = CASE WHEN srs_cards.scheduled_days = 0 THEN 21 ELSE srs_cards.scheduled_days END,
                    reps = CASE WHEN srs_cards.reps = 0 THEN 1 ELSE srs_cards.reps END,
                    last_review = CASE WHEN srs_cards.last_review = 0 THEN excluded.last_review ELSE srs_cards.last_review END,
                    due_at = CASE WHEN srs_cards.due_at = 0 THEN excluded.due_at ELSE srs_cards.due_at END,
                    updated_at = MAX(srs_cards.updated_at, excluded.updated_at),
                    mastered_updated_at = MAX(srs_cards.mastered_updated_at, excluded.mastered_updated_at)",
                params![vid, now_s + 21 * 86_400, now_s, now_m],
            )?;
            updated += n as i32;
        }
        tx.commit()?;
        Ok(updated)
    }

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

    /// Atomically merge a `.kotojp` backup (cards, logs, whitelisted settings, custom vocab,
    /// user notes, grammar SRS/logs, reading progress, kanji SRS/logs, and exam history)
    /// inside a SINGLE SQLite transaction.
    pub fn import_backup_json(
        &mut self,
        json_str: &str,
    ) -> Result<BackupImportResult, KotoJpError> {
        let (res, _, _) = self.import_backup_json_detailed(json_str)?;
        Ok(res)
    }

    pub(super) fn import_backup_json_detailed(
        &mut self,
        json_str: &str,
    ) -> Result<(BackupImportResult, i32, i32), KotoJpError> {
        let payload = parse_backup_payload(json_str)?;

        let tx = self.conn.unchecked_transaction()?;
        let mut cards_merged = 0i32;
        let mut cards_updated = 0i32;
        let mut logs_added = 0i32;
        let mut settings_updated = 0i32;

        for raw_card in &payload.cards {
            if raw_card.vocab_id.trim().is_empty() {
                continue;
            }
            cards_merged += 1;
            let c = sanitize_card(raw_card);
            let local: Option<LocalCardMeta> = tx
                .query_row(
                    "SELECT updated_at, reps, is_favorite, is_mastered, last_review,
                            COALESCE(favorite_updated_at, 0), COALESCE(mastered_updated_at, 0), stability
                     FROM srs_cards WHERE vocab_id = ?1",
                    params![c.vocab_id],
                    |r| {
                        Ok((
                            r.get(0)?,
                            r.get(1)?,
                            r.get(2)?,
                            r.get(3)?,
                            r.get(4)?,
                            r.get(5)?,
                            r.get(6)?,
                            r.get(7)?,
                        ))
                    },
                )
                .optional()?;

            match local {
                None => {
                    tx.execute(
                        "INSERT INTO srs_cards
                         (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at, mastered_updated_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
                        params![
                            c.vocab_id,
                            c.state,
                            c.stability,
                            c.difficulty,
                            c.elapsed_days,
                            c.scheduled_days,
                            c.reps,
                            c.lapses,
                            c.due_at,
                            c.last_review,
                            if c.is_favorite { 1 } else { 0 },
                            if c.is_mastered { 1 } else { 0 },
                            c.updated_at,
                            c.favorite_updated_at,
                            c.mastered_updated_at,
                        ],
                    )?;
                    cards_updated += 1;
                }
                Some((
                    local_ts,
                    local_reps,
                    local_fav_int,
                    local_mastered_int,
                    local_last_review,
                    local_fav_ts,
                    local_mastered_ts,
                    local_stability,
                )) => {
                    let local_fav = local_fav_int != 0;
                    let local_mastered = local_mastered_int != 0;
                    let (merged_fav, merged_fav_ts) =
                        if c.favorite_updated_at > 0 || local_fav_ts > 0 {
                            if c.favorite_updated_at > local_fav_ts {
                                (c.is_favorite, c.favorite_updated_at)
                            } else if local_fav_ts > c.favorite_updated_at {
                                (local_fav, local_fav_ts)
                            } else {
                                (local_fav || c.is_favorite, local_fav_ts)
                            }
                        } else {
                            (local_fav || c.is_favorite, 0)
                        };

                    let incoming_key =
                        srs_progress_key(c.reps, c.last_review, c.updated_at, c.stability);
                    let local_key =
                        srs_progress_key(local_reps, local_last_review, local_ts, local_stability);
                    let take_incoming_srs = incoming_key > local_key;

                    let (merged_mastered, merged_mastered_ts) =
                        if c.mastered_updated_at > 0 || local_mastered_ts > 0 {
                            if c.mastered_updated_at > local_mastered_ts {
                                (c.is_mastered, c.mastered_updated_at)
                            } else if local_mastered_ts > c.mastered_updated_at {
                                (local_mastered, local_mastered_ts)
                            } else {
                                (local_mastered || c.is_mastered, local_mastered_ts)
                            }
                        } else if take_incoming_srs {
                            (c.is_mastered, 0)
                        } else {
                            (local_mastered, 0)
                        };

                    if take_incoming_srs {
                        tx.execute(
                            "UPDATE srs_cards SET
                               state = ?2,
                               stability = ?3,
                               difficulty = ?4,
                               elapsed_days = ?5,
                               scheduled_days = ?6,
                               reps = ?7,
                               lapses = ?8,
                               due_at = ?9,
                               last_review = ?10,
                               is_favorite = ?11,
                               is_mastered = ?12,
                               updated_at = MAX(updated_at, ?13),
                               favorite_updated_at = ?14,
                               mastered_updated_at = ?15
                             WHERE vocab_id = ?1",
                            params![
                                c.vocab_id,
                                c.state,
                                c.stability,
                                c.difficulty,
                                c.elapsed_days,
                                c.scheduled_days,
                                c.reps,
                                c.lapses,
                                c.due_at,
                                c.last_review,
                                if merged_fav { 1 } else { 0 },
                                if merged_mastered { 1 } else { 0 },
                                c.updated_at,
                                merged_fav_ts,
                                merged_mastered_ts,
                            ],
                        )?;
                        cards_updated += 1;
                    } else if merged_fav != local_fav
                        || merged_fav_ts != local_fav_ts
                        || merged_mastered != local_mastered
                        || merged_mastered_ts != local_mastered_ts
                    {
                        tx.execute(
                            "UPDATE srs_cards SET
                               is_favorite = ?2,
                               favorite_updated_at = ?3,
                               is_mastered = ?4,
                               mastered_updated_at = ?5
                             WHERE vocab_id = ?1",
                            params![
                                c.vocab_id,
                                if merged_fav { 1 } else { 0 },
                                merged_fav_ts,
                                if merged_mastered { 1 } else { 0 },
                                merged_mastered_ts,
                            ],
                        )?;
                        cards_updated += 1;
                    }
                }
            }
        }

        {
            let mut log_stmt = tx.prepare(
                "INSERT OR IGNORE INTO review_logs (id, vocab_id, rating, state_before, elapsed_days, scheduled_days, reviewed_at, duration_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            for l in &payload.review_logs {
                if l.id.trim().is_empty() || l.vocab_id.trim().is_empty() {
                    continue;
                }
                let inserted = log_stmt.execute(params![
                    l.id,
                    l.vocab_id,
                    l.rating.clamp(1, 4),
                    l.state_before.clamp(0, 3),
                    l.elapsed_days.max(0),
                    l.scheduled_days.clamp(0, 36_500),
                    l.reviewed_at.max(0),
                    l.duration_ms.clamp(0, 3_600_000),
                ])?;
                logs_added += inserted as i32;
            }
        }

        for s in &payload.settings {
            if !is_syncable_setting(&s.key) || !is_valid_sync_setting(&s.key, &s.value) {
                continue;
            }
            let incoming_ts = s.updated_at.max(0);
            let local: Option<(String, i64)> = tx
                .query_row(
                    "SELECT value, updated_at FROM app_settings WHERE key = ?1",
                    params![s.key],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            let should_write = match local {
                None => true,
                Some((local_val, local_ts)) => {
                    incoming_ts > local_ts || (incoming_ts == local_ts && s.value > local_val)
                }
            };
            if should_write {
                tx.execute(
                    "INSERT INTO app_settings (key, value, updated_at) VALUES (?1, ?2, ?3)
                     ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
                    params![s.key, s.value, incoming_ts],
                )?;
                settings_updated += 1;
            }
        }

        let ext_updated = self.import_ext_backup_items_tx(
            &tx,
            &payload.custom_vocab,
            &payload.user_notes,
            &payload.grammar_progress,
        )?;
        let (grammar_merged, grammar_logs_added, reading_merged) = self
            .import_v42_backup_items_tx(
                &tx,
                &payload.grammar_srs,
                &payload.grammar_review_logs,
                &payload.reading_progress,
            )?;
        let (kanji_merged, kanji_logs_added, exam_merged) = self.import_v50_backup_items_tx(
            &tx,
            &payload.kanji_srs,
            &payload.kanji_review_logs,
            &payload.exam_history,
        )?;

        tx.commit()?;
        self.undo_stack.clear();
        let res = BackupImportResult {
            cards_merged,
            cards_updated: cards_updated + ext_updated + kanji_merged + exam_merged,
            logs_added: logs_added + grammar_logs_added + kanji_logs_added,
            settings_updated,
        };
        Ok((res, grammar_merged, reading_merged))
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

    fn import_ext_backup_items_tx(
        &self,
        tx: &Transaction<'_>,
        custom_vocab: &[CustomVocabRecord],
        user_notes: &[UserNoteRecord],
        grammar_progress: &[BackupGrammarProgress],
    ) -> Result<i32, KotoJpError> {
        let mut changed = 0i32;

        for cv in custom_vocab {
            if cv.id.trim().is_empty() {
                continue;
            }
            // Never allow a custom_vocab record in a backup to overwrite or delete FTS for canonical curriculum vocab (lesson > 0).
            let existing_lesson: Option<i32> = tx
                .query_row(
                    "SELECT lesson FROM vocab WHERE id = ?1",
                    params![cv.id],
                    |r| r.get(0),
                )
                .optional()?;
            if existing_lesson.map(|l| l > 0).unwrap_or(false) {
                continue;
            }
            let incoming_ts = cv.updated_at.max(0);
            let local_ts: Option<i64> = tx
                .query_row(
                    "SELECT updated_at FROM custom_vocab WHERE id = ?1",
                    params![cv.id],
                    |r| r.get(0),
                )
                .optional()?;
            if local_ts.map(|t| incoming_ts > t).unwrap_or(true) {
                tx.execute(
                    "INSERT OR REPLACE INTO custom_vocab
                     (id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi, note, updated_at, deleted)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
                    params![
                        cv.id,
                        cv.kanji,
                        cv.hiragana,
                        cv.romaji,
                        cv.hanviet,
                        cv.meaning,
                        cv.word_type,
                        cv.level,
                        cv.example_jp,
                        cv.example_vi,
                        cv.note,
                        incoming_ts,
                        if cv.deleted { 1 } else { 0 },
                    ],
                )?;
                if cv.deleted {
                    let deleted = tx.execute(
                        "DELETE FROM vocab WHERE id = ?1 AND lesson = 0",
                        params![cv.id],
                    )?;
                    if deleted > 0 {
                        tx.execute("DELETE FROM vocab_fts WHERE id = ?1", params![cv.id])?;
                    }
                } else {
                    self.upsert_custom_into_vocab(
                        tx,
                        &cv.id,
                        &cv.kanji,
                        &cv.hiragana,
                        &cv.romaji,
                        &cv.hanviet,
                        &cv.meaning,
                        &cv.word_type,
                        &cv.level,
                        &cv.example_jp,
                        &cv.example_vi,
                        &cv.note,
                    )?;
                }
                changed += 1;
            }
        }

        for n in user_notes {
            if n.vocab_id.trim().is_empty() {
                continue;
            }
            let incoming_ts = n.updated_at.max(0);
            let local_ts: Option<i64> = tx
                .query_row(
                    "SELECT updated_at FROM user_notes WHERE vocab_id = ?1",
                    params![n.vocab_id],
                    |r| r.get(0),
                )
                .optional()?;
            if local_ts.map(|t| incoming_ts > t).unwrap_or(true) {
                tx.execute(
                    "INSERT OR REPLACE INTO user_notes (vocab_id, note, updated_at) VALUES (?1, ?2, ?3)",
                    params![n.vocab_id, n.note, incoming_ts],
                )?;
                changed += 1;
            }
        }

        for gp in grammar_progress {
            let gid = gp.grammar_id.trim();
            if gid.is_empty() {
                continue;
            }
            let incoming_ts = gp.updated_at.max(0);
            let local: Option<(i32, i64)> = tx
                .query_row(
                    "SELECT is_mastered, updated_at FROM grammar_progress WHERE grammar_id = ?1",
                    params![gid],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .optional()?;
            match local {
                None => {
                    tx.execute(
                        "INSERT INTO grammar_progress (grammar_id, is_mastered, updated_at)
                         VALUES (?1, ?2, ?3)",
                        params![gid, if gp.is_mastered { 1 } else { 0 }, incoming_ts],
                    )?;
                    changed += 1;
                }
                Some((local_m_int, local_ts)) => {
                    let local_m = local_m_int != 0;
                    if incoming_ts > local_ts {
                        tx.execute(
                            "UPDATE grammar_progress SET is_mastered = ?2, updated_at = ?3
                             WHERE grammar_id = ?1",
                            params![gid, if gp.is_mastered { 1 } else { 0 }, incoming_ts],
                        )?;
                        changed += 1;
                    } else if incoming_ts == local_ts && gp.is_mastered && !local_m {
                        tx.execute(
                            "UPDATE grammar_progress SET is_mastered = 1 WHERE grammar_id = ?1",
                            params![gid],
                        )?;
                        changed += 1;
                    }
                }
            }
        }

        Ok(changed)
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

    fn import_v42_backup_items_tx(
        &self,
        tx: &Transaction<'_>,
        grammar_srs: &[BackupGrammarSrs],
        grammar_logs: &[BackupGrammarReviewLog],
        reading_progress: &[BackupReadingProgress],
    ) -> Result<(i32, i32, i32), KotoJpError> {
        let mut grammar_merged = 0i32;
        let mut grammar_logs_added = 0i32;
        let mut reading_merged = 0i32;

        for raw in grammar_srs {
            let gid = raw.grammar_id.trim();
            if gid.is_empty() {
                continue;
            }
            let stability = if raw.stability.is_finite() {
                raw.stability.clamp(0.0, 36_500.0)
            } else {
                0.0
            };
            let difficulty = if raw.difficulty.is_finite() {
                raw.difficulty.clamp(0.0, 10.0)
            } else {
                0.0
            };
            let state = raw.state.clamp(0, 3);
            let elapsed_days = raw.elapsed_days.max(0);
            let scheduled_days = raw.scheduled_days.clamp(0, 36_500);
            let reps = raw.reps.max(0);
            let lapses = raw.lapses.max(0);
            let due_at = raw.due_at.max(0);
            let last_review = raw.last_review.max(0);
            let updated_at = raw.updated_at.max(0);

            let local: Option<(i32, i64, i64, f64)> = tx
                .query_row(
                    "SELECT reps, last_review, updated_at, stability FROM grammar_srs WHERE grammar_id = ?1",
                    params![gid],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .optional()?;

            let should_write = match local {
                None => true,
                Some((l_reps, l_last, l_ts, l_stab)) => {
                    srs_progress_key(reps, last_review, updated_at, stability)
                        > srs_progress_key(l_reps, l_last, l_ts, l_stab)
                }
            };
            if should_write {
                tx.execute(
                    "INSERT INTO grammar_srs
                     (grammar_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                     ON CONFLICT(grammar_id) DO UPDATE SET
                       state = excluded.state,
                       stability = excluded.stability,
                       difficulty = excluded.difficulty,
                       elapsed_days = excluded.elapsed_days,
                       scheduled_days = excluded.scheduled_days,
                       reps = excluded.reps,
                       lapses = excluded.lapses,
                       due_at = excluded.due_at,
                       last_review = excluded.last_review,
                       updated_at = MAX(grammar_srs.updated_at, excluded.updated_at)",
                    params![
                        gid,
                        state,
                        stability,
                        difficulty,
                        elapsed_days,
                        scheduled_days,
                        reps,
                        lapses,
                        due_at,
                        last_review,
                        updated_at,
                    ],
                )?;
                grammar_merged += 1;
            }
        }

        {
            let mut stmt = tx.prepare(
                "INSERT OR IGNORE INTO grammar_review_logs
                 (id, grammar_id, rating, state_before, elapsed_days, scheduled_days, reviewed_at, duration_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            for l in grammar_logs {
                if l.id.trim().is_empty() || l.grammar_id.trim().is_empty() {
                    continue;
                }
                let n = stmt.execute(params![
                    l.id,
                    l.grammar_id,
                    l.rating.clamp(1, 4),
                    l.state_before.clamp(0, 3),
                    l.elapsed_days.max(0),
                    l.scheduled_days.clamp(0, 36_500),
                    l.reviewed_at.max(0),
                    l.duration_ms.clamp(0, 3_600_000),
                ])?;
                grammar_logs_added += n as i32;
            }
        }

        for rp in reading_progress {
            let rid = rp.reading_id.trim();
            if rid.is_empty() {
                continue;
            }
            let total_questions = rp.total_questions.max(0);
            let best_score = rp.best_score.clamp(0, total_questions);
            let attempts = rp.attempts.max(0);
            let completed_at = rp.completed_at.max(0);
            let updated_at = rp.updated_at.max(0);

            let local: Option<(i32, i32, i32, i64, i64)> = tx
                .query_row(
                    "SELECT best_score, total_questions, attempts, completed_at, updated_at
                     FROM reading_progress WHERE reading_id = ?1",
                    params![rid],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;

            match local {
                None => {
                    tx.execute(
                        "INSERT INTO reading_progress
                         (reading_id, best_score, total_questions, attempts, completed_at, updated_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                        params![
                            rid,
                            best_score,
                            total_questions,
                            attempts,
                            completed_at,
                            updated_at
                        ],
                    )?;
                    reading_merged += 1;
                }
                Some((l_best, l_tot, l_att, l_comp, l_ts)) => {
                    let (m_best, m_tot) =
                        better_reading_score(l_best, l_tot, best_score, total_questions);
                    let m_att = l_att.max(attempts);
                    let m_comp = l_comp.max(completed_at);
                    let m_ts = l_ts.max(updated_at);
                    if (m_best, m_tot, m_att, m_comp, m_ts) != (l_best, l_tot, l_att, l_comp, l_ts)
                    {
                        tx.execute(
                            "UPDATE reading_progress SET
                               best_score = ?2,
                               total_questions = ?3,
                               attempts = ?4,
                               completed_at = ?5,
                               updated_at = ?6
                             WHERE reading_id = ?1",
                            params![rid, m_best, m_tot, m_att, m_comp, m_ts],
                        )?;
                        reading_merged += 1;
                    }
                }
            }
        }

        Ok((grammar_merged, grammar_logs_added, reading_merged))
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

    fn import_v50_backup_items_tx(
        &self,
        tx: &Transaction<'_>,
        kanji_srs: &[BackupKanjiSrs],
        kanji_logs: &[BackupKanjiReviewLog],
        exam_history: &[BackupExamHistory],
    ) -> Result<(i32, i32, i32), KotoJpError> {
        let mut kanji_merged = 0i32;
        let mut kanji_logs_added = 0i32;
        let mut exam_merged = 0i32;

        for raw in kanji_srs {
            let ch = raw.kanji_char.trim();
            if ch.is_empty() {
                continue;
            }
            let stability = if raw.stability.is_finite() {
                raw.stability.clamp(0.0, 36_500.0)
            } else {
                0.0
            };
            let difficulty = if raw.difficulty.is_finite() {
                raw.difficulty.clamp(0.0, 10.0)
            } else {
                0.0
            };
            let state = raw.state.clamp(0, 3);
            let due_at = raw.due_at.max(0);
            let last_review = raw.last_review.max(0);
            let reps = raw.reps.max(0);
            let lapses = raw.lapses.max(0);
            let best_stroke_score = raw.best_stroke_score.clamp(0, 100);
            let updated_at = raw.updated_at.max(0);

            let local: Option<(i32, i64, i64, f64, i32)> = tx
                .query_row(
                    "SELECT reps, last_review, updated_at, stability, best_stroke_score
                     FROM kanji_srs WHERE kanji_char = ?1",
                    params![ch],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                )
                .optional()?;

            match local {
                None => {
                    tx.execute(
                        "INSERT INTO kanji_srs
                         (kanji_char, state, stability, difficulty, due_at, last_review, reps, lapses, is_mastered, best_stroke_score, updated_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                        params![
                            ch,
                            state,
                            stability,
                            difficulty,
                            due_at,
                            last_review,
                            reps,
                            lapses,
                            if raw.is_mastered { 1 } else { 0 },
                            best_stroke_score,
                            updated_at,
                        ],
                    )?;
                    kanji_merged += 1;
                }
                Some((l_reps, l_last, l_ts, l_stab, l_best)) => {
                    let take_incoming = srs_progress_key(reps, last_review, updated_at, stability)
                        > srs_progress_key(l_reps, l_last, l_ts, l_stab);
                    let merged_best = l_best.max(best_stroke_score);
                    if take_incoming {
                        tx.execute(
                            "UPDATE kanji_srs SET
                               state = ?2,
                               stability = ?3,
                               difficulty = ?4,
                               due_at = ?5,
                               last_review = ?6,
                               reps = ?7,
                               lapses = ?8,
                               is_mastered = ?9,
                               best_stroke_score = ?10,
                               updated_at = MAX(updated_at, ?11)
                             WHERE kanji_char = ?1",
                            params![
                                ch,
                                state,
                                stability,
                                difficulty,
                                due_at,
                                last_review,
                                reps,
                                lapses,
                                if raw.is_mastered { 1 } else { 0 },
                                merged_best,
                                updated_at,
                            ],
                        )?;
                        kanji_merged += 1;
                    } else if merged_best > l_best {
                        tx.execute(
                            "UPDATE kanji_srs SET best_stroke_score = ?2 WHERE kanji_char = ?1",
                            params![ch, merged_best],
                        )?;
                        kanji_merged += 1;
                    }
                }
            }
        }

        {
            let mut exists_stmt = tx.prepare(
                "SELECT 1 FROM kanji_review_logs
                 WHERE kanji_char = ?1 AND reviewed_at = ?2 AND rating = ?3 AND stroke_score = ?4 AND duration_ms = ?5
                 LIMIT 1",
            )?;
            let mut ins_stmt = tx.prepare(
                "INSERT INTO kanji_review_logs (kanji_char, rating, stroke_score, duration_ms, reviewed_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )?;
            for l in kanji_logs {
                let ch = l.kanji_char.trim();
                if ch.is_empty() {
                    continue;
                }
                let rating = l.rating.clamp(1, 4);
                let stroke_score = l.stroke_score.clamp(0, 100);
                let duration_ms = l.duration_ms.clamp(0, 3_600_000);
                let reviewed_at = l.reviewed_at.max(0);
                let exists: Option<i32> = exists_stmt
                    .query_row(
                        params![ch, reviewed_at, rating, stroke_score, duration_ms],
                        |r| r.get(0),
                    )
                    .optional()?;
                if exists.is_none() {
                    ins_stmt.execute(params![
                        ch,
                        rating,
                        stroke_score,
                        duration_ms,
                        reviewed_at
                    ])?;
                    kanji_logs_added += 1;
                }
            }
        }

        for ex in exam_history {
            let id = ex.id.trim();
            if id.is_empty() {
                continue;
            }
            let level = normalize_jlpt_filter(&ex.jlpt_level).unwrap_or("N5");
            let preset = if ex.preset.trim().eq_ignore_ascii_case("full") {
                "full"
            } else {
                "quick"
            };
            let total_score = ex.total_score.clamp(0, 100);
            let passed = if ex.passed { 1 } else { 0 };
            let section_scores_json = if ex.section_scores_json.trim().is_empty() {
                "[]"
            } else {
                ex.section_scores_json.trim()
            };
            let taken_at = ex.taken_at.max(0);

            let local_taken: Option<i64> = tx
                .query_row(
                    "SELECT taken_at FROM exam_history WHERE id = ?1",
                    params![id],
                    |r| r.get(0),
                )
                .optional()?;

            match local_taken {
                None => {
                    tx.execute(
                        "INSERT INTO exam_history
                         (id, jlpt_level, preset, total_score, passed, section_scores_json, taken_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![
                            id,
                            level,
                            preset,
                            total_score,
                            passed,
                            section_scores_json,
                            taken_at,
                        ],
                    )?;
                    exam_merged += 1;
                }
                Some(l_taken) if taken_at > l_taken => {
                    tx.execute(
                        "UPDATE exam_history SET
                           jlpt_level = ?2,
                           preset = ?3,
                           total_score = ?4,
                           passed = ?5,
                           section_scores_json = ?6,
                           taken_at = ?7
                         WHERE id = ?1",
                        params![
                            id,
                            level,
                            preset,
                            total_score,
                            passed,
                            section_scores_json,
                            taken_at,
                        ],
                    )?;
                    exam_merged += 1;
                }
                _ => {}
            }
        }

        Ok((kanji_merged, kanji_logs_added, exam_merged))
    }
}
