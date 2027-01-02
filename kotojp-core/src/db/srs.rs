use super::{
    map_srs_card_row, map_vocab_row, normalize_jlpt_filter, now_unix_ms, now_unix_sec,
    parse_ymd_to_days, Database, UndoTarget, LEECH_MIN_LAPSES, MAX_UNDO_STACK,
};
use crate::error::KotoJpError;
use crate::fsrs;
use crate::models::{
    DailyPlanStatus, DailyStat, DashboardStats, LevelProgressSummary, MaturityStats, ReviewRating,
    SchedulePreview, SrsCardRecord, VocabEntry,
};
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, OptionalExtension};
use std::collections::{HashMap, HashSet};

impl Database {
    pub fn get_fsrs_retention(&self) -> f64 {
        self.get_setting("fsrs_retention")
            .ok()
            .flatten()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|&r| (0.75..=0.97).contains(&r))
            .unwrap_or(0.90)
    }

    pub(crate) fn get_existing_card(
        &self,
        vocab_id: &str,
    ) -> Result<Option<SrsCardRecord>, KotoJpError> {
        Ok(self
            .conn
            .query_row(
                "SELECT vocab_id, state, stability, difficulty, elapsed_days, scheduled_days,
                        reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at,
                        favorite_updated_at
                 FROM srs_cards WHERE vocab_id = ?1",
                params![vocab_id],
                map_srs_card_row,
            )
            .optional()?)
    }

    fn get_or_default_card(&self, vocab_id: &str) -> Result<SrsCardRecord, KotoJpError> {
        Ok(self.get_existing_card(vocab_id)?.unwrap_or(SrsCardRecord {
            vocab_id: vocab_id.to_string(),
            state: 0,
            stability: 0.0,
            difficulty: 0.0,
            elapsed_days: 0,
            scheduled_days: 0,
            reps: 0,
            lapses: 0,
            due_at: 0,
            last_review: 0,
            is_favorite: false,
            is_mastered: false,
            updated_at: 0,
            favorite_updated_at: 0,
        }))
    }

    pub fn preview_card_schedule(
        &self,
        vocab_id: &str,
        now_sec: Option<i64>,
    ) -> Result<SchedulePreview, KotoJpError> {
        let card = self.get_or_default_card(vocab_id)?;
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let retention = self.get_fsrs_retention();
        Ok(fsrs::preview_schedule_with_retention(&card, now, retention))
    }

    pub fn submit_review(
        &mut self,
        vocab_id: &str,
        rating: ReviewRating,
        duration_ms: i64,
        now_sec: Option<i64>,
    ) -> Result<SrsCardRecord, KotoJpError> {
        self.submit_review_with_mode(vocab_id, rating, duration_ms, now_sec, true)
    }

    /// Record a quiz response into daily goal, streak, heatmap, and SRS schedule
    /// without pushing onto the flashcard undo stack.
    pub fn submit_quiz_answer(
        &mut self,
        vocab_id: &str,
        is_correct: bool,
        duration_ms: i64,
        now_sec: Option<i64>,
    ) -> Result<SrsCardRecord, KotoJpError> {
        let rating = if is_correct {
            ReviewRating::Good
        } else {
            ReviewRating::Again
        };
        self.submit_review_with_mode(vocab_id, rating, duration_ms, now_sec, false)
    }

    pub fn can_undo_review(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn clear_review_undo(&mut self) {
        self.undo_stack.clear();
    }

    /// Revert the most recent flashcard, kanji, or grammar review, deleting its log row
    /// and restoring the prior SRS state with a strictly monotonic `updated_at` so LWW
    /// cloud/LAN sync never resurrects an undone review. Preserves favorite & mastered toggles.
    pub fn undo_last_review(&mut self) -> Result<Option<String>, KotoJpError> {
        let Some(entry) = self.undo_stack.pop() else {
            return Ok(None);
        };

        let tx = self.conn.unchecked_transaction()?;
        let undone_id = match entry {
            UndoTarget::Vocab {
                vocab_id,
                prev_card,
                log_id,
            } => {
                tx.execute("DELETE FROM review_logs WHERE id = ?1", params![log_id])?;

                let (cur_fav, cur_fav_ts, cur_mastered, cur_mastered_ts, cur_updated_at): (
                    i32,
                    i64,
                    i32,
                    i64,
                    i64,
                ) = tx
                    .query_row(
                        "SELECT COALESCE(is_favorite, 0), COALESCE(favorite_updated_at, 0),
                                COALESCE(is_mastered, 0), COALESCE(mastered_updated_at, 0),
                                COALESCE(updated_at, 0)
                         FROM srs_cards WHERE vocab_id = ?1",
                        params![vocab_id],
                        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
                    )
                    .optional()?
                    .unwrap_or((0, 0, 0, 0, 0));

                // Monotonic timestamp strictly greater than the undone review so LWW sync keeps the undo.
                let undo_ts = now_unix_ms().max(cur_updated_at.saturating_add(1));

                match prev_card {
                    Some(prev) => {
                        tx.execute(
                            "INSERT INTO srs_cards
                             (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at, mastered_updated_at)
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
                             ON CONFLICT(vocab_id) DO UPDATE SET
                               state = excluded.state,
                               stability = excluded.stability,
                               difficulty = excluded.difficulty,
                               elapsed_days = excluded.elapsed_days,
                               scheduled_days = excluded.scheduled_days,
                               reps = excluded.reps,
                               lapses = excluded.lapses,
                               due_at = excluded.due_at,
                               last_review = excluded.last_review,
                               is_favorite = excluded.is_favorite,
                               is_mastered = excluded.is_mastered,
                               updated_at = excluded.updated_at,
                               favorite_updated_at = excluded.favorite_updated_at,
                               mastered_updated_at = excluded.mastered_updated_at",
                            params![
                                prev.vocab_id,
                                prev.state,
                                prev.stability,
                                prev.difficulty,
                                prev.elapsed_days,
                                prev.scheduled_days,
                                prev.reps,
                                prev.lapses,
                                prev.due_at,
                                prev.last_review,
                                cur_fav,
                                cur_mastered,
                                undo_ts,
                                cur_fav_ts,
                                cur_mastered_ts,
                            ],
                        )?;
                    }
                    None => {
                        // Tombstone via monotonic updated_at instead of DELETE so sync doesn't resurrect.
                        tx.execute(
                            "INSERT INTO srs_cards
                             (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at, mastered_updated_at)
                             VALUES (?1, 0, 0.0, 0.0, 0, 0, 0, 0, 0, 0, ?2, ?3, ?4, ?5, ?6)
                             ON CONFLICT(vocab_id) DO UPDATE SET
                               state = 0,
                               stability = 0.0,
                               difficulty = 0.0,
                               elapsed_days = 0,
                               scheduled_days = 0,
                               reps = 0,
                               lapses = 0,
                               due_at = 0,
                               last_review = 0,
                               is_favorite = excluded.is_favorite,
                               is_mastered = excluded.is_mastered,
                               updated_at = excluded.updated_at,
                               favorite_updated_at = excluded.favorite_updated_at,
                               mastered_updated_at = excluded.mastered_updated_at",
                            params![
                                vocab_id,
                                cur_fav,
                                cur_mastered,
                                undo_ts,
                                cur_fav_ts,
                                cur_mastered_ts
                            ],
                        )?;
                    }
                }
                vocab_id
            }
            UndoTarget::Kanji {
                kanji_char,
                prev_state,
                log_row_id,
            } => {
                tx.execute(
                    "DELETE FROM kanji_review_logs WHERE id = ?1",
                    params![log_row_id],
                )?;
                let cur_updated_at: i64 = tx
                    .query_row(
                        "SELECT COALESCE(updated_at, 0) FROM kanji_srs WHERE kanji_char = ?1",
                        params![kanji_char],
                        |r| r.get(0),
                    )
                    .optional()?
                    .unwrap_or(0);
                let undo_ts = now_unix_ms().max(cur_updated_at.saturating_add(1));
                match prev_state {
                    Some(prev) => {
                        tx.execute(
                            "INSERT INTO kanji_srs
                             (kanji_char, state, stability, difficulty, due_at, last_review, reps, lapses, is_mastered, best_stroke_score, updated_at)
                             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)
                             ON CONFLICT(kanji_char) DO UPDATE SET
                               state = excluded.state,
                               stability = excluded.stability,
                               difficulty = excluded.difficulty,
                               due_at = excluded.due_at,
                               last_review = excluded.last_review,
                               reps = excluded.reps,
                               lapses = excluded.lapses,
                               is_mastered = excluded.is_mastered,
                               best_stroke_score = excluded.best_stroke_score,
                               updated_at = excluded.updated_at",
                            params![
                                kanji_char,
                                prev.state,
                                prev.stability,
                                prev.difficulty,
                                prev.due_at,
                                prev.last_review,
                                prev.reps,
                                prev.lapses,
                                if prev.is_mastered { 1 } else { 0 },
                                prev.best_stroke_score,
                                undo_ts,
                            ],
                        )?;
                    }
                    None => {
                        tx.execute(
                            "INSERT INTO kanji_srs
                             (kanji_char, state, stability, difficulty, due_at, last_review, reps, lapses, is_mastered, best_stroke_score, updated_at)
                             VALUES (?1, 0, 0.0, 0.0, 0, 0, 0, 0, 0, 0, ?2)
                             ON CONFLICT(kanji_char) DO UPDATE SET
                               state = 0,
                               stability = 0.0,
                               difficulty = 0.0,
                               due_at = 0,
                               last_review = 0,
                               reps = 0,
                               lapses = 0,
                               is_mastered = 0,
                               best_stroke_score = 0,
                               updated_at = excluded.updated_at",
                            params![kanji_char, undo_ts],
                        )?;
                    }
                }
                kanji_char
            }
            UndoTarget::Grammar {
                grammar_id,
                prev_state,
                log_id,
            } => {
                tx.execute(
                    "DELETE FROM grammar_review_logs WHERE id = ?1",
                    params![log_id],
                )?;
                let cur_updated_at: i64 = tx
                    .query_row(
                        "SELECT COALESCE(updated_at, 0) FROM grammar_srs WHERE grammar_id = ?1",
                        params![grammar_id],
                        |r| r.get(0),
                    )
                    .optional()?
                    .unwrap_or(0);
                let undo_ts = now_unix_ms().max(cur_updated_at.saturating_add(1));
                match prev_state {
                    Some(prev) => {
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
                               updated_at = excluded.updated_at",
                            params![
                                grammar_id,
                                prev.card.state,
                                prev.card.stability,
                                prev.card.difficulty,
                                prev.card.elapsed_days,
                                prev.card.scheduled_days,
                                prev.card.reps,
                                prev.card.lapses,
                                prev.card.due_at,
                                prev.card.last_review,
                                undo_ts,
                            ],
                        )?;
                        if let Some((was_mastered, _)) = prev.prev_progress {
                            tx.execute(
                                "INSERT INTO grammar_progress (grammar_id, is_mastered, updated_at)
                                 VALUES (?1, ?2, ?3)
                                 ON CONFLICT(grammar_id) DO UPDATE SET
                                   is_mastered = excluded.is_mastered,
                                   updated_at = excluded.updated_at",
                                params![grammar_id, if was_mastered { 1 } else { 0 }, undo_ts],
                            )?;
                        }
                    }
                    None => {
                        tx.execute(
                            "INSERT INTO grammar_srs
                             (grammar_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, updated_at)
                             VALUES (?1, 0, 0.0, 0.0, 0, 0, 0, 0, 0, 0, ?2)
                             ON CONFLICT(grammar_id) DO UPDATE SET
                               state = 0,
                               stability = 0.0,
                               difficulty = 0.0,
                               elapsed_days = 0,
                               scheduled_days = 0,
                               reps = 0,
                               lapses = 0,
                               due_at = 0,
                               last_review = 0,
                               updated_at = excluded.updated_at",
                            params![grammar_id, undo_ts],
                        )?;
                    }
                }
                grammar_id
            }
        };
        tx.commit()?;
        Ok(Some(undone_id))
    }

    fn submit_review_with_mode(
        &mut self,
        vocab_id: &str,
        rating: ReviewRating,
        duration_ms: i64,
        now_sec: Option<i64>,
        record_undo: bool,
    ) -> Result<SrsCardRecord, KotoJpError> {
        let now_s = now_sec.unwrap_or_else(now_unix_sec);
        let now_m = match now_sec {
            Some(s) => s.saturating_mul(1000),
            None => now_unix_ms(),
        };
        let prev_card = self.get_existing_card(vocab_id)?;
        let cur = prev_card.clone().unwrap_or(SrsCardRecord {
            vocab_id: vocab_id.to_string(),
            state: 0,
            stability: 0.0,
            difficulty: 0.0,
            elapsed_days: 0,
            scheduled_days: 0,
            reps: 0,
            lapses: 0,
            due_at: 0,
            last_review: 0,
            is_favorite: false,
            is_mastered: false,
            updated_at: 0,
            favorite_updated_at: 0,
        });
        let retention = self.get_fsrs_retention();
        let next = fsrs::schedule_review_with_retention(&cur, rating, now_s, now_m, retention);
        let device_id = self.get_device_id()?;
        let log_id = format!("{}_{}_{:x}", device_id, now_m, rand::random::<u32>());

        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO srs_cards
             (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at, mastered_updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, CASE WHEN ?12 = 1 THEN ?13 ELSE 0 END)
             ON CONFLICT(vocab_id) DO UPDATE SET
               state = excluded.state,
               stability = excluded.stability,
               difficulty = excluded.difficulty,
               elapsed_days = excluded.elapsed_days,
               scheduled_days = excluded.scheduled_days,
               reps = excluded.reps,
               lapses = excluded.lapses,
               due_at = excluded.due_at,
               last_review = excluded.last_review,
               is_mastered = excluded.is_mastered,
               updated_at = excluded.updated_at,
               mastered_updated_at = CASE WHEN srs_cards.is_mastered != excluded.is_mastered THEN excluded.updated_at ELSE srs_cards.mastered_updated_at END",
            params![
                next.vocab_id,
                next.state,
                next.stability,
                next.difficulty,
                next.elapsed_days,
                next.scheduled_days,
                next.reps,
                next.lapses,
                next.due_at,
                next.last_review,
                if next.is_favorite { 1 } else { 0 },
                if next.is_mastered { 1 } else { 0 },
                next.updated_at,
                next.favorite_updated_at,
            ],
        )?;
        tx.execute(
            "INSERT INTO review_logs (id, vocab_id, rating, state_before, elapsed_days, scheduled_days, reviewed_at, duration_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                log_id,
                vocab_id,
                rating.as_i32(),
                cur.state,
                next.elapsed_days,
                next.scheduled_days,
                now_s,
                duration_ms.clamp(0, 3_600_000),
            ],
        )?;
        tx.commit()?;

        if record_undo {
            if self.undo_stack.len() >= MAX_UNDO_STACK {
                self.undo_stack.remove(0);
            }
            self.undo_stack.push(UndoTarget::Vocab {
                vocab_id: vocab_id.to_string(),
                prev_card,
                log_id,
            });
        }
        Ok(next)
    }

    pub fn get_due_cards(
        &self,
        lesson_filter: i32,
        new_limit: i32,
        total_limit: i32,
        now_sec: Option<i64>,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.get_due_cards_by_level("", lesson_filter, new_limit, total_limit, now_sec)
    }

    pub fn get_due_cards_by_level(
        &self,
        jlpt_level: &str,
        lesson_filter: i32,
        new_limit: i32,
        total_limit: i32,
        now_sec: Option<i64>,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let safe_total = total_limit.clamp(0, 1000);
        let safe_new = new_limit.clamp(0, 1000);
        if safe_total == 0 {
            return Ok(vec![]);
        }

        let level_opt = normalize_jlpt_filter(jlpt_level);
        let mut out = Vec::new();
        let mut seen = HashSet::new();

        let mut sql_due = String::from(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             JOIN srs_cards s ON v.id = s.vocab_id
             WHERE s.state != 0 AND s.due_at <= ? ",
        );
        let mut due_params: Vec<Value> = vec![Value::Integer(now)];
        if lesson_filter != -1 {
            sql_due.push_str(" AND v.lesson = ? ");
            due_params.push(Value::Integer(lesson_filter as i64));
        }
        if let Some(lvl) = level_opt {
            sql_due.push_str(" AND v.level = ? ");
            due_params.push(Value::Text(lvl.to_string()));
        }
        sql_due.push_str(" ORDER BY s.due_at ASC LIMIT ?");
        due_params.push(Value::Integer(safe_total as i64));

        {
            let mut stmt = self.conn.prepare(&sql_due)?;
            let rows = stmt.query_map(params_from_iter(due_params.iter()), map_vocab_row)?;
            for r in rows {
                let item = r?;
                if seen.insert(item.id.clone()) {
                    out.push(item);
                }
            }
        }

        let remaining = (safe_total - out.len() as i32).min(safe_new);
        if remaining > 0 {
            let mut sql_new = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note,
                        COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                        COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                        COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
                 FROM vocab v
                 LEFT JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE COALESCE(s.state, 0) = 0 ",
            );
            let mut new_params: Vec<Value> = Vec::new();
            if lesson_filter != -1 {
                sql_new.push_str(" AND v.lesson = ? ");
                new_params.push(Value::Integer(lesson_filter as i64));
            }
            if let Some(lvl) = level_opt {
                sql_new.push_str(" AND v.level = ? ");
                new_params.push(Value::Text(lvl.to_string()));
            }
            sql_new.push_str(" ORDER BY v.lesson ASC, v.id ASC LIMIT ?");
            new_params.push(Value::Integer(remaining as i64));

            let mut stmt = self.conn.prepare(&sql_new)?;
            let rows = stmt.query_map(params_from_iter(new_params.iter()), map_vocab_row)?;
            for r in rows {
                let item = r?;
                if seen.insert(item.id.clone()) {
                    out.push(item);
                }
            }
        }

        Ok(out)
    }

    pub fn get_leech_words(&self, limit: i32) -> Result<Vec<VocabEntry>, KotoJpError> {
        let max_rows = limit.clamp(1, 200);
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    s.is_favorite, s.is_mastered, s.state, s.due_at, s.reps, s.lapses,
                    s.stability, s.difficulty
             FROM vocab v
             JOIN srs_cards s ON v.id = s.vocab_id
             WHERE s.lapses >= ?1
             ORDER BY s.lapses DESC, s.difficulty DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![LEECH_MIN_LAPSES, max_rows], map_vocab_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_dashboard_stats(&self, now_sec: Option<i64>) -> Result<DashboardStats, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let total_vocab = self.vocab_count()?;
        let total_lessons: i32 = self.conn.query_row(
            "SELECT COUNT(DISTINCT lesson) FROM vocab WHERE lesson > 0",
            [],
            |r| r.get(0),
        )?;

        let due_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v JOIN srs_cards s ON v.id = s.vocab_id WHERE s.state != 0 AND s.due_at <= ?1",
            params![now],
            |r| r.get(0),
        )?;
        let new_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v LEFT JOIN srs_cards s ON v.id = s.vocab_id WHERE COALESCE(s.state, 0) = 0",
            [],
            |r| r.get(0),
        )?;
        let mastered_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v JOIN srs_cards s ON v.id = s.vocab_id WHERE s.is_mastered = 1",
            [],
            |r| r.get(0),
        )?;
        let favorite_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v JOIN srs_cards s ON v.id = s.vocab_id WHERE s.is_favorite = 1",
            [],
            |r| r.get(0),
        )?;
        let leech_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v JOIN srs_cards s ON v.id = s.vocab_id WHERE s.lapses >= ?1",
            params![LEECH_MIN_LAPSES],
            |r| r.get(0),
        )?;

        let mut day_counts: HashMap<String, i32> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT d, SUM(c) FROM (
                    SELECT date(reviewed_at, 'unixepoch', 'localtime') AS d, COUNT(*) AS c
                    FROM review_logs
                    WHERE reviewed_at > 0
                    GROUP BY d
                    UNION ALL
                    SELECT date(reviewed_at, 'unixepoch', 'localtime') AS d, COUNT(*) AS c
                    FROM grammar_review_logs
                    WHERE reviewed_at > 0
                    GROUP BY d
                    UNION ALL
                    SELECT date(reviewed_at, 'unixepoch', 'localtime') AS d, COUNT(*) AS c
                    FROM kanji_review_logs
                    WHERE reviewed_at > 0
                    GROUP BY d
                 )
                 WHERE d IS NOT NULL
                 GROUP BY d",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((r.get::<_, Option<String>>(0)?, r.get::<_, i32>(1)?))
            })?;
            for r in rows {
                let (d_opt, c) = r?;
                if let Some(d) = d_opt {
                    day_counts.insert(d, c);
                }
            }
        }

        let today_str: String = self.conn.query_row(
            "SELECT date(?1, 'unixepoch', 'localtime')",
            params![now],
            |r| r.get(0),
        )?;
        let reviewed_today = *day_counts.get(&today_str).unwrap_or(&0);

        let mut heatmap_30d = Vec::with_capacity(30);
        {
            let mut stmt = self.conn.prepare(
                "WITH RECURSIVE dates(d, idx) AS (
                    SELECT date(?1, '-29 days'), 0
                    UNION ALL
                    SELECT date(d, '+1 day'), idx + 1 FROM dates WHERE idx < 29
                 )
                 SELECT d FROM dates ORDER BY idx ASC",
            )?;
            let rows = stmt.query_map(params![today_str], |r| r.get::<_, String>(0))?;
            for r in rows {
                let d_str = r?;
                let cnt = *day_counts.get(&d_str).unwrap_or(&0);
                heatmap_30d.push(DailyStat {
                    date: d_str,
                    count: cnt,
                });
            }
        }

        let (streak, _freezes, _freeze_used_recently) =
            compute_streak_with_freezes(&day_counts, &today_str);

        let (total_logs, pass_logs): (i64, i64) = self.conn.query_row(
            "SELECT
                (SELECT COUNT(*) FROM review_logs)
                + (SELECT COUNT(*) FROM grammar_review_logs)
                + (SELECT COUNT(*) FROM kanji_review_logs),
                COALESCE((SELECT SUM(CASE WHEN rating >= 2 THEN 1 ELSE 0 END) FROM review_logs), 0)
                + COALESCE((SELECT SUM(CASE WHEN rating >= 2 THEN 1 ELSE 0 END) FROM grammar_review_logs), 0)
                + COALESCE((SELECT SUM(CASE WHEN rating >= 2 THEN 1 ELSE 0 END) FROM kanji_review_logs), 0)",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let retention_rate = if total_logs > 0 {
            (pass_logs as f64 / total_logs as f64) * 100.0
        } else {
            0.0
        };

        Ok(DashboardStats {
            total_vocab,
            total_lessons,
            due_count,
            new_count,
            mastered_count,
            favorite_count,
            leech_count,
            reviewed_today,
            streak_days: streak,
            retention_rate,
            heatmap_30d,
        })
    }

    pub fn get_daily_plan_status(
        &self,
        now_sec: Option<i64>,
    ) -> Result<DailyPlanStatus, KotoJpError> {
        self.get_daily_plan_status_for_level("", now_sec)
    }

    pub fn get_daily_plan_status_for_level(
        &self,
        jlpt_level: &str,
        now_sec: Option<i64>,
    ) -> Result<DailyPlanStatus, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let level_opt = normalize_jlpt_filter(jlpt_level);
        let today_str: String = self.conn.query_row(
            "SELECT date(?1, 'unixepoch', 'localtime')",
            params![now],
            |r| r.get(0),
        )?;

        let daily_goal: i32 = self
            .get_setting("daily_goal")?
            .and_then(|s| s.trim().parse::<i32>().ok())
            .filter(|&n| (1..=5000).contains(&n))
            .unwrap_or(20);

        let mut day_counts: HashMap<String, i32> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT d, SUM(c) FROM (
                    SELECT date(reviewed_at, 'unixepoch', 'localtime') AS d, COUNT(*) AS c
                    FROM review_logs
                    WHERE reviewed_at > 0
                    GROUP BY d
                    UNION ALL
                    SELECT date(reviewed_at, 'unixepoch', 'localtime') AS d, COUNT(*) AS c
                    FROM grammar_review_logs
                    WHERE reviewed_at > 0
                    GROUP BY d
                    UNION ALL
                    SELECT date(reviewed_at, 'unixepoch', 'localtime') AS d, COUNT(*) AS c
                    FROM kanji_review_logs
                    WHERE reviewed_at > 0
                    GROUP BY d
                 )
                 WHERE d IS NOT NULL
                 GROUP BY d",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((r.get::<_, Option<String>>(0)?, r.get::<_, i32>(1)?))
            })?;
            for r in rows {
                let (d_opt, c) = r?;
                if let Some(d) = d_opt {
                    day_counts.insert(d, c);
                }
            }
        }

        let reviewed_today = *day_counts.get(&today_str).unwrap_or(&0);
        let (grammar_reviewed_today, kanji_reviewed_today, reading_done_today): (i32, i32, i32) =
            if let Some(lvl) = level_opt {
                let g_rev: i32 = self.conn.query_row(
                    "SELECT COUNT(*) FROM grammar_review_logs l
                     JOIN grammar_entries g ON g.id = l.grammar_id
                     WHERE l.reviewed_at > 0
                       AND date(l.reviewed_at, 'unixepoch', 'localtime') = ?1
                       AND g.level = ?2",
                    params![today_str, lvl],
                    |r| r.get(0),
                )?;
                let k_rev: i32 = self.conn.query_row(
                    "SELECT COUNT(*) FROM kanji_review_logs l
                     JOIN kanji_entries k ON k.ch = l.kanji_char
                     WHERE l.reviewed_at > 0
                       AND date(l.reviewed_at, 'unixepoch', 'localtime') = ?1
                       AND k.jlpt = ?2",
                    params![today_str, lvl],
                    |r| r.get(0),
                )?;
                let r_done: i32 = self.conn.query_row(
                    "SELECT COUNT(*) FROM reading_progress rp
                     JOIN reading_entries r ON r.id = rp.reading_id
                     WHERE rp.completed_at > 0
                       AND date(rp.completed_at, 'unixepoch', 'localtime') = ?1
                       AND r.level = ?2",
                    params![today_str, lvl],
                    |r| r.get(0),
                )?;
                (g_rev, k_rev, r_done)
            } else {
                let g_rev: i32 = self.conn.query_row(
                    "SELECT COUNT(*) FROM grammar_review_logs
                     WHERE reviewed_at > 0 AND date(reviewed_at, 'unixepoch', 'localtime') = ?1",
                    params![today_str],
                    |r| r.get(0),
                )?;
                let k_rev: i32 = self.conn.query_row(
                    "SELECT COUNT(*) FROM kanji_review_logs
                     WHERE reviewed_at > 0 AND date(reviewed_at, 'unixepoch', 'localtime') = ?1",
                    params![today_str],
                    |r| r.get(0),
                )?;
                let r_done: i32 = self.conn.query_row(
                    "SELECT COUNT(*) FROM reading_progress
                     WHERE completed_at > 0 AND date(completed_at, 'unixepoch', 'localtime') = ?1",
                    params![today_str],
                    |r| r.get(0),
                )?;
                (g_rev, k_rev, r_done)
            };

        let lvl_filter = level_opt.unwrap_or("");
        let grammar_due = self.grammar_due_count(lvl_filter, Some(now))?;
        let kanji_due = self.kanji_due_count(lvl_filter, Some(now))?;

        let (streak_days, streak_freezes, freeze_used_recently) =
            compute_streak_with_freezes(&day_counts, &today_str);

        Ok(DailyPlanStatus {
            reviewed_today,
            daily_goal,
            grammar_due,
            grammar_reviewed_today,
            kanji_due,
            kanji_reviewed_today,
            reading_done_today,
            streak_days,
            streak_freezes,
            freeze_used_recently,
        })
    }

    pub fn get_level_progress_summary(
        &self,
        jlpt_level: &str,
        now_sec: Option<i64>,
    ) -> Result<LevelProgressSummary, KotoJpError> {
        let level = normalize_jlpt_filter(jlpt_level).unwrap_or("N5");
        let now = now_sec.unwrap_or_else(now_unix_sec);

        let vocab_total: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab WHERE level = ?1",
            params![level],
            |r| r.get(0),
        )?;
        let vocab_mastered: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v
             JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.level = ?1 AND s.is_mastered = 1",
            params![level],
            |r| r.get(0),
        )?;
        let vocab_due: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM vocab v
             JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.level = ?1 AND s.state != 0 AND s.due_at <= ?2",
            params![level, now],
            |r| r.get(0),
        )?;

        let kanji_total: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM kanji_entries WHERE jlpt = ?1",
            params![level],
            |r| r.get(0),
        )?;
        let kanji_mastered: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM kanji_entries k
             JOIN kanji_srs ks ON k.ch = ks.kanji_char
             WHERE k.jlpt = ?1 AND ks.is_mastered = 1",
            params![level],
            |r| r.get(0),
        )?;
        let kanji_due = self.kanji_due_count(level, Some(now))?;

        let grammar_total: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM grammar_entries WHERE level = ?1",
            params![level],
            |r| r.get(0),
        )?;
        let grammar_mastered: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM grammar_entries g
             JOIN grammar_progress gp ON g.id = gp.grammar_id
             WHERE g.level = ?1 AND gp.is_mastered = 1",
            params![level],
            |r| r.get(0),
        )?;
        let grammar_due = self.grammar_due_count(level, Some(now))?;

        let reading_total: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM reading_entries WHERE level = ?1",
            params![level],
            |r| r.get(0),
        )?;
        let reading_completed: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM reading_entries r
             JOIN reading_progress rp ON r.id = rp.reading_id
             WHERE r.level = ?1 AND (rp.completed_at > 0 OR rp.attempts > 0)",
            params![level],
            |r| r.get(0),
        )?;

        let best_mock_score: i32 = self.conn.query_row(
            "SELECT COALESCE(MAX(total_score), 0) FROM exam_history WHERE jlpt_level = ?1",
            params![level],
            |r| r.get(0),
        )?;
        let mock_exam_passed_count: i32 = self.conn.query_row(
            "SELECT COUNT(*) FROM exam_history WHERE jlpt_level = ?1 AND passed = 1",
            params![level],
            |r| r.get(0),
        )?;

        Ok(LevelProgressSummary {
            level: level.to_string(),
            vocab_total,
            vocab_mastered,
            vocab_due,
            kanji_total,
            kanji_mastered,
            kanji_due,
            grammar_total,
            grammar_mastered,
            grammar_due,
            reading_total,
            reading_completed,
            best_mock_score,
            mock_exam_passed_count,
        })
    }

    pub fn get_all_level_progress(
        &self,
        now_sec: Option<i64>,
    ) -> Result<Vec<LevelProgressSummary>, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let mut out = Vec::with_capacity(5);
        for lvl in ["N5", "N4", "N3", "N2", "N1"] {
            out.push(self.get_level_progress_summary(lvl, Some(now))?);
        }
        Ok(out)
    }

    pub fn get_review_forecast(&self, days: i32) -> Result<Vec<DailyStat>, KotoJpError> {
        let n_days = days.clamp(1, 60);
        let now = now_unix_sec();
        let today_str: String = self.conn.query_row(
            "SELECT date(?1, 'unixepoch', 'localtime')",
            params![now],
            |r| r.get(0),
        )?;

        let mut counts: HashMap<String, i32> = HashMap::new();
        let mut overdue = 0i32;
        {
            let mut stmt = self.conn.prepare(
                "SELECT date(s.due_at, 'unixepoch', 'localtime') AS d, COUNT(*)
                 FROM vocab v
                 JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE s.state != 0
                 GROUP BY d",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((r.get::<_, Option<String>>(0)?, r.get::<_, i32>(1)?))
            })?;
            for r in rows {
                let (d_opt, c) = r?;
                match d_opt {
                    Some(d) if d > today_str => {
                        counts.insert(d, c);
                    }
                    _ => {
                        overdue += c;
                    }
                }
            }
        }

        let mut out = Vec::with_capacity(n_days as usize);
        let mut stmt = self.conn.prepare(
            "WITH RECURSIVE dates(d, idx) AS (
                SELECT ?1, 0
                UNION ALL
                SELECT date(d, '+1 day'), idx + 1 FROM dates WHERE idx < ?2
             )
             SELECT d FROM dates ORDER BY idx ASC",
        )?;
        let rows = stmt.query_map(params![today_str, n_days - 1], |r| r.get::<_, String>(0))?;
        for (i, r) in rows.enumerate() {
            let d = r?;
            let count = if i == 0 {
                overdue
            } else {
                *counts.get(&d).unwrap_or(&0)
            };
            out.push(DailyStat { date: d, count });
        }
        Ok(out)
    }

    pub fn get_card_maturity_stats(&self) -> Result<MaturityStats, KotoJpError> {
        let (new_c, learning_c, young_c, mature_c): (i32, i32, i32, i32) = self.conn.query_row(
            "SELECT
                SUM(CASE WHEN COALESCE(s.state, 0) = 0 THEN 1 ELSE 0 END),
                SUM(CASE WHEN COALESCE(s.state, 0) IN (1, 3) THEN 1 ELSE 0 END),
                SUM(CASE WHEN COALESCE(s.state, 0) = 2 AND COALESCE(s.scheduled_days, 0) < 14 THEN 1 ELSE 0 END),
                SUM(CASE WHEN COALESCE(s.state, 0) = 2 AND COALESCE(s.scheduled_days, 0) >= 14 THEN 1 ELSE 0 END)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id",
            [],
            |r| {
                Ok((
                    r.get::<_, Option<i32>>(0)?.unwrap_or(0),
                    r.get::<_, Option<i32>>(1)?.unwrap_or(0),
                    r.get::<_, Option<i32>>(2)?.unwrap_or(0),
                    r.get::<_, Option<i32>>(3)?.unwrap_or(0),
                ))
            },
        )?;
        Ok(MaturityStats {
            new_count: new_c,
            learning_count: learning_c,
            young_count: young_c,
            mature_count: mature_c,
        })
    }
}

/// Compute `(streak_days, streak_freezes, freeze_used_recently)` deterministically from active days.
/// - Earns 1 Streak Freeze shield per 7 active streak days (capped at 3).
/// - A single 1-day gap (`gap == 2`) consumes 1 shield instead of breaking the streak.
/// - Also protects a 1-day gap right before today (`today_day - latest == 2`) if a shield is available.
fn compute_streak_with_freezes(
    day_counts: &HashMap<String, i32>,
    today_str: &str,
) -> (i32, i32, bool) {
    let Some(today_day) = parse_ymd_to_days(today_str) else {
        return (0, 0, false);
    };
    let mut active_days: Vec<i64> = day_counts
        .iter()
        .filter(|(_, &c)| c > 0)
        .filter_map(|(d, _)| parse_ymd_to_days(d))
        .filter(|&d| d <= today_day)
        .collect();
    if active_days.is_empty() {
        return (0, 0, false);
    }
    active_days.sort_unstable();
    active_days.dedup();

    let mut streak = 1i32;
    let mut toward_shield = 1i32;
    let mut freezes = 0i32;
    let mut last_freeze_day: Option<i64> = None;

    for win in active_days.windows(2) {
        let prev = win[0];
        let cur = win[1];
        let gap = cur - prev;
        if gap == 1 {
            streak += 1;
            toward_shield += 1;
            if toward_shield >= 7 {
                freezes = (freezes + 1).min(3);
                toward_shield = 0;
            }
        } else if gap == 2 && freezes > 0 {
            freezes -= 1;
            last_freeze_day = Some(prev + 1);
            streak += 1;
            // Do not increment `toward_shield` on a recovery step across a shield-protected missed day
            // so a consumed shield cannot be immediately refunded.
        } else {
            streak = 1;
            toward_shield = 1;
        }
    }

    let latest = *active_days.last().unwrap_or(&0);
    let tail_gap = today_day - latest;
    if tail_gap == 0 || tail_gap == 1 {
        // Streak is live
    } else if tail_gap == 2 && freezes > 0 {
        // Yesterday missed, protected by a freeze shield
        freezes -= 1;
        last_freeze_day = Some(today_day - 1);
    } else {
        streak = 0;
    }

    let freeze_used_recently = last_freeze_day
        .map(|fd| (today_day - fd) <= 7)
        .unwrap_or(false);
    (streak, freezes, freeze_used_recently)
}
