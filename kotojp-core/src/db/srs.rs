use super::{
    map_srs_card_row, map_vocab_row, normalize_jlpt_filter, now_unix_ms, now_unix_sec,
    parse_ymd_to_days, Database, UndoEntry, LEECH_MIN_LAPSES, MAX_UNDO_STACK,
};
use crate::error::KotoJpError;
use crate::fsrs;
use crate::models::{
    DailyStat, DashboardStats, MaturityStats, ReviewRating, SchedulePreview, SrsCardRecord,
    VocabEntry,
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

    /// Revert the most recent flashcard review, deleting its log row and restoring
    /// the prior SRS state while preserving any subsequent favorite toggle.
    pub fn undo_last_review(&mut self) -> Result<Option<String>, KotoJpError> {
        let Some(entry) = self.undo_stack.pop() else {
            return Ok(None);
        };

        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "DELETE FROM review_logs WHERE id = ?1",
            params![entry.log_id],
        )?;

        let (cur_fav, cur_fav_ts): (i32, i64) = tx
            .query_row(
                "SELECT COALESCE(is_favorite, 0), COALESCE(favorite_updated_at, 0)
                 FROM srs_cards WHERE vocab_id = ?1",
                params![entry.vocab_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?
            .unwrap_or((0, 0));

        match entry.prev_card {
            Some(prev) => {
                tx.execute(
                    "INSERT INTO srs_cards
                     (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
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
                       favorite_updated_at = excluded.favorite_updated_at",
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
                        if prev.is_mastered { 1 } else { 0 },
                        prev.updated_at,
                        cur_fav_ts,
                    ],
                )?;
            }
            None => {
                tx.execute(
                    "UPDATE srs_cards SET
                       state = 0,
                       stability = 0.0,
                       difficulty = 0.0,
                       elapsed_days = 0,
                       scheduled_days = 0,
                       reps = 0,
                       lapses = 0,
                       due_at = 0,
                       last_review = 0,
                       is_mastered = 0,
                       updated_at = 0,
                       is_favorite = ?2,
                       favorite_updated_at = ?3
                     WHERE vocab_id = ?1",
                    params![entry.vocab_id, cur_fav, cur_fav_ts],
                )?;
            }
        }
        tx.commit()?;
        Ok(Some(entry.vocab_id))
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
             (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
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
               updated_at = excluded.updated_at",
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
            self.undo_stack.push(UndoEntry {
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
                "SELECT date(reviewed_at, 'unixepoch', 'localtime') AS d, COUNT(*)
                 FROM review_logs
                 WHERE reviewed_at > 0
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

        let mut streak = 0i32;
        if let Some(today_day) = parse_ymd_to_days(&today_str) {
            let mut active_days: Vec<i64> = day_counts
                .iter()
                .filter(|(_, &c)| c > 0)
                .filter_map(|(d, _)| parse_ymd_to_days(d))
                .collect();
            active_days.sort_unstable_by(|a, b| b.cmp(a));
            if let Some(&latest) = active_days.first() {
                if latest == today_day || latest == today_day - 1 {
                    streak = 1;
                    let mut prev = latest;
                    for &cur in active_days.iter().skip(1) {
                        if prev - cur == 1 {
                            streak += 1;
                            prev = cur;
                        } else if cur < prev {
                            break;
                        }
                    }
                }
            }
        }

        let (total_logs, pass_logs): (i64, i64) = self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(CASE WHEN rating >= 2 THEN 1 ELSE 0 END), 0) FROM review_logs",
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
