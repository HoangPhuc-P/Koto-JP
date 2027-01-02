use super::{
    normalize_jlpt_filter, now_unix_ms, now_unix_sec, Database, KanjiUndoSnapshot, UndoTarget,
    MAX_UNDO_STACK,
};
use crate::error::KotoJpError;
use crate::fsrs;
use crate::models::{CardState, KanjiCardEntry, KanjiInfo, ReviewRating, SrsCardRecord};
use rusqlite::{params, OptionalExtension};
use std::collections::HashSet;

const KANJI_SELECT_COLS: &str = "
    k.ch, k.hanviet, k.on_readings, k.kun_readings,
    k.meaning_vi, k.meaning_en, k.radical, k.stroke_count,
    k.jlpt, k.grade, k.stroke_paths
";

const KANJI_ORDER_BY: &str = "
    CASE k.jlpt
        WHEN 'N5' THEN 1
        WHEN 'N4' THEN 2
        WHEN 'N3' THEN 3
        WHEN 'N2' THEN 4
        WHEN 'N1' THEN 5
        ELSE 6
    END ASC,
    CASE WHEN k.grade > 0 THEN k.grade ELSE 99 END ASC,
    k.stroke_count ASC,
    k.ch ASC
";

fn map_kanji_info_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<KanjiInfo> {
    Ok(KanjiInfo {
        character: r.get(0)?,
        hanviet: r.get(1)?,
        on_readings: r.get(2)?,
        kun_readings: r.get(3)?,
        meaning_vi: r.get(4)?,
        meaning_en: r.get(5)?,
        radical: r.get(6)?,
        stroke_count: r.get(7)?,
        jlpt: r.get(8)?,
        grade: r.get(9)?,
        stroke_paths: r.get(10)?,
    })
}

fn map_kanji_card_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<KanjiCardEntry> {
    let info = map_kanji_info_row(r)?;
    Ok(KanjiCardEntry {
        info,
        srs_state: CardState::from_i32(r.get(11)?),
        due_at: r.get(12)?,
        reps: r.get(13)?,
        lapses: r.get(14)?,
        stability: r.get(15)?,
        difficulty: r.get(16)?,
        is_mastered: r.get::<_, i32>(17)? != 0,
        best_stroke_score: r.get(18)?,
    })
}

impl Database {
    fn get_kanji_info_single(&self, ch: &str) -> Result<Option<KanjiInfo>, KotoJpError> {
        let sql = format!("SELECT {KANJI_SELECT_COLS} FROM kanji_entries k WHERE k.ch = ?1");
        Ok(self
            .conn
            .query_row(&sql, params![ch], map_kanji_info_row)
            .optional()?)
    }

    fn get_or_default_kanji_srs(
        &self,
        ch: &str,
        now_s: i64,
    ) -> Result<(SrsCardRecord, i32), KotoJpError> {
        struct KanjiSrsRow {
            state: i32,
            stability: f64,
            difficulty: f64,
            due_at: i64,
            last_review: i64,
            reps: i32,
            lapses: i32,
            is_mastered: bool,
            best_stroke_score: i32,
            updated_at: i64,
        }

        let row = self
            .conn
            .query_row(
                "SELECT state, stability, difficulty, due_at, last_review, reps, lapses,
                        is_mastered, best_stroke_score, updated_at
                 FROM kanji_srs WHERE kanji_char = ?1",
                params![ch],
                |r| {
                    Ok(KanjiSrsRow {
                        state: r.get(0)?,
                        stability: r.get(1)?,
                        difficulty: r.get(2)?,
                        due_at: r.get(3)?,
                        last_review: r.get(4)?,
                        reps: r.get(5)?,
                        lapses: r.get(6)?,
                        is_mastered: r.get::<_, i32>(7)? != 0,
                        best_stroke_score: r.get(8)?,
                        updated_at: r.get(9)?,
                    })
                },
            )
            .optional()?;

        match row {
            Some(r) => {
                let elapsed_days = if r.last_review > 0 && now_s > r.last_review {
                    ((now_s - r.last_review) / 86_400) as i32
                } else {
                    0
                };
                let scheduled_days = if r.last_review > 0 && r.due_at > r.last_review {
                    ((r.due_at - r.last_review) / 86_400) as i32
                } else {
                    0
                };
                Ok((
                    SrsCardRecord {
                        vocab_id: ch.to_string(),
                        state: r.state,
                        stability: r.stability,
                        difficulty: r.difficulty,
                        elapsed_days,
                        scheduled_days,
                        reps: r.reps,
                        lapses: r.lapses,
                        due_at: r.due_at,
                        last_review: r.last_review,
                        is_favorite: false,
                        is_mastered: r.is_mastered,
                        updated_at: r.updated_at,
                        favorite_updated_at: 0,
                    },
                    r.best_stroke_score,
                ))
            }
            None => Ok((
                SrsCardRecord {
                    vocab_id: ch.to_string(),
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
                },
                0,
            )),
        }
    }

    pub fn kanji_due_count(
        &self,
        jlpt_level: &str,
        now_sec: Option<i64>,
    ) -> Result<i32, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let c: i32 = if let Some(lvl) = normalize_jlpt_filter(jlpt_level) {
            self.conn.query_row(
                "SELECT COUNT(*) FROM kanji_entries k
                 JOIN kanji_srs ks ON ks.kanji_char = k.ch
                 WHERE ks.state != 0 AND ks.due_at <= ?1 AND k.jlpt = ?2",
                params![now, lvl],
                |r| r.get(0),
            )?
        } else {
            self.conn.query_row(
                "SELECT COUNT(*) FROM kanji_entries k
                 JOIN kanji_srs ks ON ks.kanji_char = k.ch
                 WHERE ks.state != 0 AND ks.due_at <= ?1",
                params![now],
                |r| r.get(0),
            )?
        };
        Ok(c)
    }

    pub fn get_due_kanji_cards(
        &self,
        jlpt_level: &str,
        new_limit: i32,
        total_limit: i32,
        now_sec: Option<i64>,
    ) -> Result<Vec<KanjiCardEntry>, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let safe_total = total_limit.clamp(0, 500);
        let safe_new = new_limit.clamp(0, 500);
        if safe_total == 0 {
            return Ok(vec![]);
        }

        let level_opt = normalize_jlpt_filter(jlpt_level);
        let mut out = Vec::new();
        let mut seen = HashSet::new();

        {
            let sql = if level_opt.is_some() {
                format!(
                    "SELECT {KANJI_SELECT_COLS},
                            ks.state, ks.due_at, ks.reps, ks.lapses, ks.stability, ks.difficulty,
                            ks.is_mastered, ks.best_stroke_score
                     FROM kanji_entries k
                     JOIN kanji_srs ks ON ks.kanji_char = k.ch
                     WHERE ks.state != 0 AND ks.due_at <= ?1 AND k.jlpt = ?2
                     ORDER BY ks.due_at ASC, {KANJI_ORDER_BY}
                     LIMIT ?3"
                )
            } else {
                format!(
                    "SELECT {KANJI_SELECT_COLS},
                            ks.state, ks.due_at, ks.reps, ks.lapses, ks.stability, ks.difficulty,
                            ks.is_mastered, ks.best_stroke_score
                     FROM kanji_entries k
                     JOIN kanji_srs ks ON ks.kanji_char = k.ch
                     WHERE ks.state != 0 AND ks.due_at <= ?1
                     ORDER BY ks.due_at ASC, {KANJI_ORDER_BY}
                     LIMIT ?2"
                )
            };
            let mut stmt = self.conn.prepare(&sql)?;
            if let Some(lvl) = level_opt {
                let rows = stmt.query_map(params![now, lvl, safe_total], map_kanji_card_row)?;
                for r in rows {
                    let item = r?;
                    if seen.insert(item.info.character.clone()) {
                        out.push(item);
                    }
                }
            } else {
                let rows = stmt.query_map(params![now, safe_total], map_kanji_card_row)?;
                for r in rows {
                    let item = r?;
                    if seen.insert(item.info.character.clone()) {
                        out.push(item);
                    }
                }
            }
        }

        let remaining = (safe_total - out.len() as i32).min(safe_new);
        if remaining > 0 {
            let sql = if level_opt.is_some() {
                format!(
                    "SELECT {KANJI_SELECT_COLS},
                            COALESCE(ks.state, 0), COALESCE(ks.due_at, 0), COALESCE(ks.reps, 0),
                            COALESCE(ks.lapses, 0), COALESCE(ks.stability, 0.0),
                            COALESCE(ks.difficulty, 0.0), COALESCE(ks.is_mastered, 0),
                            COALESCE(ks.best_stroke_score, 0)
                     FROM kanji_entries k
                     LEFT JOIN kanji_srs ks ON ks.kanji_char = k.ch
                     WHERE COALESCE(ks.state, 0) = 0 AND k.jlpt = ?1
                     ORDER BY {KANJI_ORDER_BY}
                     LIMIT ?2"
                )
            } else {
                format!(
                    "SELECT {KANJI_SELECT_COLS},
                            COALESCE(ks.state, 0), COALESCE(ks.due_at, 0), COALESCE(ks.reps, 0),
                            COALESCE(ks.lapses, 0), COALESCE(ks.stability, 0.0),
                            COALESCE(ks.difficulty, 0.0), COALESCE(ks.is_mastered, 0),
                            COALESCE(ks.best_stroke_score, 0)
                     FROM kanji_entries k
                     LEFT JOIN kanji_srs ks ON ks.kanji_char = k.ch
                     WHERE COALESCE(ks.state, 0) = 0
                     ORDER BY {KANJI_ORDER_BY}
                     LIMIT ?1"
                )
            };
            let mut stmt = self.conn.prepare(&sql)?;
            if let Some(lvl) = level_opt {
                let rows = stmt.query_map(params![lvl, remaining], map_kanji_card_row)?;
                for r in rows {
                    let item = r?;
                    if seen.insert(item.info.character.clone()) {
                        out.push(item);
                    }
                }
            } else {
                let rows = stmt.query_map(params![remaining], map_kanji_card_row)?;
                for r in rows {
                    let item = r?;
                    if seen.insert(item.info.character.clone()) {
                        out.push(item);
                    }
                }
            }
        }

        Ok(out)
    }

    pub fn list_kanji_by_level(
        &self,
        jlpt_level: &str,
        limit: i32,
    ) -> Result<Vec<KanjiCardEntry>, KotoJpError> {
        let safe_limit = limit.clamp(1, 2500);
        let level_opt = normalize_jlpt_filter(jlpt_level);
        let mut out = Vec::new();

        if let Some(lvl) = level_opt {
            let sql = format!(
                "SELECT {KANJI_SELECT_COLS},
                        COALESCE(ks.state, 0), COALESCE(ks.due_at, 0), COALESCE(ks.reps, 0),
                        COALESCE(ks.lapses, 0), COALESCE(ks.stability, 0.0),
                        COALESCE(ks.difficulty, 0.0), COALESCE(ks.is_mastered, 0),
                        COALESCE(ks.best_stroke_score, 0)
                 FROM kanji_entries k
                 LEFT JOIN kanji_srs ks ON ks.kanji_char = k.ch
                 WHERE k.jlpt = ?1
                 ORDER BY {KANJI_ORDER_BY}
                 LIMIT ?2"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![lvl, safe_limit], map_kanji_card_row)?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let sql = format!(
                "SELECT {KANJI_SELECT_COLS},
                        COALESCE(ks.state, 0), COALESCE(ks.due_at, 0), COALESCE(ks.reps, 0),
                        COALESCE(ks.lapses, 0), COALESCE(ks.stability, 0.0),
                        COALESCE(ks.difficulty, 0.0), COALESCE(ks.is_mastered, 0),
                        COALESCE(ks.best_stroke_score, 0)
                 FROM kanji_entries k
                 LEFT JOIN kanji_srs ks ON ks.kanji_char = k.ch
                 ORDER BY {KANJI_ORDER_BY}
                 LIMIT ?1"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![safe_limit], map_kanji_card_row)?;
            for r in rows {
                out.push(r?);
            }
        }

        Ok(out)
    }

    pub fn submit_kanji_review(
        &mut self,
        kanji_char: &str,
        rating: ReviewRating,
        stroke_score: i32,
        duration_ms: i64,
        now_sec: Option<i64>,
    ) -> Result<KanjiCardEntry, KotoJpError> {
        let ch = kanji_char.trim();
        if ch.is_empty() {
            return Err(KotoJpError::InvalidInput {
                msg: "Ký tự Kanji không hợp lệ.".into(),
            });
        }
        let now_s = now_sec.unwrap_or_else(now_unix_sec);
        let now_m = match now_sec {
            Some(s) => s.saturating_mul(1000),
            None => now_unix_ms(),
        };
        let safe_stroke = stroke_score.clamp(0, 100);
        let prev_snapshot: Option<KanjiUndoSnapshot> = self
            .conn
            .query_row(
                "SELECT state, stability, difficulty, due_at, last_review, reps, lapses,
                        is_mastered, best_stroke_score
                 FROM kanji_srs WHERE kanji_char = ?1",
                params![ch],
                |r| {
                    Ok(KanjiUndoSnapshot {
                        state: r.get(0)?,
                        stability: r.get(1)?,
                        difficulty: r.get(2)?,
                        due_at: r.get(3)?,
                        last_review: r.get(4)?,
                        reps: r.get(5)?,
                        lapses: r.get(6)?,
                        is_mastered: r.get::<_, i32>(7)? != 0,
                        best_stroke_score: r.get(8)?,
                    })
                },
            )
            .optional()?;
        let (cur, prev_best) = self.get_or_default_kanji_srs(ch, now_s)?;
        let retention = self.get_fsrs_retention();
        let next = fsrs::schedule_review_with_retention(&cur, rating, now_s, now_m, retention);
        let best_stroke_score = prev_best.max(safe_stroke);

        let tx = self.conn.unchecked_transaction()?;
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
               best_stroke_score = MAX(kanji_srs.best_stroke_score, excluded.best_stroke_score),
               updated_at = excluded.updated_at",
            params![
                ch,
                next.state,
                next.stability,
                next.difficulty,
                next.due_at,
                next.last_review,
                next.reps,
                next.lapses,
                if next.is_mastered { 1 } else { 0 },
                best_stroke_score,
                next.updated_at,
            ],
        )?;
        tx.execute(
            "INSERT INTO kanji_review_logs (kanji_char, rating, stroke_score, duration_ms, reviewed_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                ch,
                rating.as_i32(),
                safe_stroke,
                duration_ms.clamp(0, 3_600_000),
                now_s,
            ],
        )?;
        let log_row_id = tx.last_insert_rowid();
        tx.commit()?;

        if self.undo_stack.len() >= MAX_UNDO_STACK {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(UndoTarget::Kanji {
            kanji_char: ch.to_string(),
            prev_state: prev_snapshot,
            log_row_id,
        });

        let info = self.get_kanji_info_single(ch)?.unwrap_or(KanjiInfo {
            character: ch.to_string(),
            hanviet: String::new(),
            on_readings: String::new(),
            kun_readings: String::new(),
            meaning_vi: String::new(),
            meaning_en: String::new(),
            radical: String::new(),
            stroke_count: 0,
            jlpt: String::new(),
            grade: 0,
            stroke_paths: String::new(),
        });

        Ok(KanjiCardEntry {
            info,
            srs_state: CardState::from_i32(next.state),
            due_at: next.due_at,
            reps: next.reps,
            lapses: next.lapses,
            stability: next.stability,
            difficulty: next.difficulty,
            is_mastered: next.is_mastered,
            best_stroke_score,
        })
    }
}
