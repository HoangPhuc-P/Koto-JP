use super::{
    escape_like, normalize_jlpt_filter, now_unix_ms, now_unix_sec, quiz::build_unique_options,
    BulkImportGuard, Database,
};
use crate::error::KotoJpError;
use crate::fsrs;
use crate::japanese::{normalize_romaji, strip_vietnamese_diacritics};
use crate::models::{
    CardState, GrammarCardEntry, GrammarEntry, QuizQuestion, ReviewRating, SchedulePreview,
    SrsCardRecord,
};
use crate::sync;
use rand::seq::SliceRandom;
use rand::thread_rng;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawGrammarEntry {
    id: String,
    #[serde(default)]
    level: String,
    #[serde(default)]
    pattern: String,
    #[serde(default)]
    romaji: String,
    #[serde(default)]
    meaning_vi: String,
    #[serde(default)]
    formation: String,
    #[serde(default)]
    explanation_vi: String,
    #[serde(default)]
    example_jp: String,
    #[serde(default)]
    example_vi: String,
    #[serde(default)]
    example2_jp: String,
    #[serde(default)]
    example2_vi: String,
    #[serde(default)]
    blank_prompt_jp: String,
}

const GRAMMAR_SELECT_COLS: &str = "
    g.id, g.level, g.pattern, g.romaji, g.meaning_vi,
    g.formation, g.explanation_vi, g.example_jp, g.example_vi,
    g.example2_jp, g.example2_vi, g.blank_prompt_jp
";

fn map_grammar_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<GrammarEntry> {
    Ok(GrammarEntry {
        id: r.get(0)?,
        level: r.get(1)?,
        pattern: r.get(2)?,
        romaji: r.get(3)?,
        meaning_vi: r.get(4)?,
        formation: r.get(5)?,
        explanation_vi: r.get(6)?,
        example_jp: r.get(7)?,
        example_vi: r.get(8)?,
        example2_jp: r.get(9)?,
        example2_vi: r.get(10)?,
        blank_prompt_jp: r.get(11)?,
    })
}

fn map_grammar_card_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<GrammarCardEntry> {
    let entry = map_grammar_row(r)?;
    Ok(GrammarCardEntry {
        entry,
        srs_state: CardState::from_i32(r.get(12)?),
        due_at: r.get(13)?,
        reps: r.get(14)?,
        lapses: r.get(15)?,
        stability: r.get(16)?,
        difficulty: r.get(17)?,
        is_mastered: r.get::<_, i32>(18)? != 0,
    })
}

fn build_grammar_fts_query(q_norm: &str, q_romaji: &str) -> String {
    let mut terms: Vec<String> = q_norm
        .split_whitespace()
        .map(|w| {
            w.chars()
                .filter(|c| c.is_alphanumeric())
                .collect::<String>()
        })
        .filter(|s| !s.is_empty())
        .map(|s| format!("{s}*"))
        .collect();
    if terms.is_empty() && !q_romaji.is_empty() {
        let clean: String = q_romaji.chars().filter(|c| c.is_alphanumeric()).collect();
        if !clean.is_empty() {
            terms.push(format!("{clean}*"));
        }
    }
    terms.join(" ")
}

/// Extract clean candidate pattern tokens from a grammar pattern string (e.g. `〜てから` -> `てから`,
/// `〜ば〜ほど` -> `ほど`, `〜ながら（も）` -> `ながら`).
fn grammar_pattern_candidates(pattern: &str) -> Vec<String> {
    let mut out = Vec::new();
    let trimmed = pattern.trim();
    if trimmed.is_empty() {
        return out;
    }
    for part in trimmed.split(['/', '／', '・']) {
        let cleaned = part
            .replace(['〜', '～', '~', '…', '・'], "")
            .replace('　', "")
            .trim()
            .to_string();
        if !cleaned.is_empty() && !out.contains(&cleaned) {
            out.push(cleaned.clone());
        }
        if let Some(pos) = cleaned.find(['（', '(']) {
            let head = cleaned[..pos].trim().to_string();
            if !head.is_empty() && !out.contains(&head) {
                out.push(head);
            }
        }
    }
    // Prefer longer pattern matches first.
    out.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
    out
}

pub(crate) fn make_grammar_fill_blank(entry: &GrammarEntry) -> Option<(String, String)> {
    let explicit = entry.blank_prompt_jp.trim();
    if !explicit.is_empty()
        && (explicit.contains("＿＿") || explicit.contains("___") || explicit.contains("（　"))
    {
        return Some((explicit.to_string(), entry.example_vi.clone()));
    }

    let candidates = grammar_pattern_candidates(&entry.pattern);
    for (jp, vi) in [
        (entry.example_jp.trim(), entry.example_vi.trim()),
        (entry.example2_jp.trim(), entry.example2_vi.trim()),
    ] {
        if jp.is_empty() {
            continue;
        }
        for cand in &candidates {
            if cand.chars().count() >= 1 && jp.contains(cand.as_str()) {
                return Some((jp.replacen(cand.as_str(), "（＿＿＿）", 1), vi.to_string()));
            }
        }
    }
    None
}

impl Database {
    pub fn import_grammar_pack_gzip(&self, gz_bytes: &[u8]) -> Result<i32, KotoJpError> {
        let json_str = sync::gunzip_utf8(gz_bytes)?;
        let items: Vec<RawGrammarEntry> = serde_json::from_str(&json_str)?;

        let _bulk_guard = BulkImportGuard::new(&self.conn);
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM grammar_entries", [])?;
        tx.execute("DELETE FROM grammar_fts", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO grammar_entries (
                    id, level, pattern, romaji, romaji_norm,
                    meaning_vi, meaning_vi_norm, formation,
                    explanation_vi, explanation_vi_norm,
                    example_jp, example_vi, example2_jp, example2_vi, blank_prompt_jp, sort_order
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
            )?;
            let mut fts_stmt = tx.prepare(
                "INSERT INTO grammar_fts (
                    id, level, pattern, romaji_norm, meaning_vi_norm, formation, explanation_vi_norm
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )?;
            for (idx, g) in items.iter().enumerate() {
                let r_norm = normalize_romaji(&g.romaji);
                let m_norm = strip_vietnamese_diacritics(&g.meaning_vi);
                let e_norm = strip_vietnamese_diacritics(&g.explanation_vi);
                stmt.execute(params![
                    g.id,
                    g.level,
                    g.pattern,
                    g.romaji,
                    r_norm,
                    g.meaning_vi,
                    m_norm,
                    g.formation,
                    g.explanation_vi,
                    e_norm,
                    g.example_jp,
                    g.example_vi,
                    g.example2_jp,
                    g.example2_vi,
                    g.blank_prompt_jp,
                    idx as i32,
                ])?;
                fts_stmt.execute(params![
                    g.id,
                    g.level,
                    g.pattern,
                    format!("{} {}", g.romaji.to_ascii_lowercase(), r_norm),
                    m_norm,
                    g.formation,
                    e_norm,
                ])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

    pub fn grammar_count(&self) -> Result<i32, KotoJpError> {
        let c: i32 = self
            .conn
            .query_row("SELECT COUNT(*) FROM grammar_entries", [], |r| r.get(0))?;
        Ok(c)
    }

    pub fn search_grammar(
        &self,
        query: &str,
        level_filter: &str,
        limit: i32,
    ) -> Result<Vec<GrammarEntry>, KotoJpError> {
        let q = query.trim();
        let lvl = level_filter.trim().to_ascii_uppercase();
        let has_lvl = matches!(lvl.as_str(), "N5" | "N4" | "N3" | "N2" | "N1");
        let max_rows = limit.clamp(1, 500);

        if q.is_empty() {
            let sql = if has_lvl {
                format!(
                    "SELECT {GRAMMAR_SELECT_COLS} FROM grammar_entries g
                     WHERE g.level = ?1 ORDER BY g.sort_order ASC LIMIT ?2"
                )
            } else {
                format!(
                    "SELECT {GRAMMAR_SELECT_COLS} FROM grammar_entries g
                     ORDER BY g.sort_order ASC LIMIT ?1"
                )
            };
            let mut stmt = self.conn.prepare(&sql)?;
            let mut out = Vec::new();
            if has_lvl {
                let rows = stmt.query_map(params![lvl, max_rows], map_grammar_row)?;
                for r in rows {
                    out.push(r?);
                }
            } else {
                let rows = stmt.query_map(params![max_rows], map_grammar_row)?;
                for r in rows {
                    out.push(r?);
                }
            }
            return Ok(out);
        }

        let q_norm = strip_vietnamese_diacritics(q);
        let q_romaji = normalize_romaji(&q_norm);
        let fts_q = build_grammar_fts_query(&q_norm, &q_romaji);
        let mut out = Vec::new();

        if !fts_q.is_empty() {
            let sql = if has_lvl {
                format!(
                    "SELECT {GRAMMAR_SELECT_COLS} FROM grammar_fts f
                     JOIN grammar_entries g ON g.id = f.id
                     WHERE grammar_fts MATCH ?1 AND g.level = ?2
                     ORDER BY bm25(grammar_fts, 0.0, 2.0, 10.0, 8.0, 7.0, 5.0, 3.0), g.sort_order ASC
                     LIMIT ?3"
                )
            } else {
                format!(
                    "SELECT {GRAMMAR_SELECT_COLS} FROM grammar_fts f
                     JOIN grammar_entries g ON g.id = f.id
                     WHERE grammar_fts MATCH ?1
                     ORDER BY bm25(grammar_fts, 0.0, 2.0, 10.0, 8.0, 7.0, 5.0, 3.0), g.sort_order ASC
                     LIMIT ?2"
                )
            };
            let mut stmt = self.conn.prepare(&sql)?;
            if has_lvl {
                if let Ok(rows) = stmt.query_map(params![fts_q, lvl, max_rows], map_grammar_row) {
                    for r in rows {
                        out.push(r?);
                    }
                }
            } else if let Ok(rows) = stmt.query_map(params![fts_q, max_rows], map_grammar_row) {
                for r in rows {
                    out.push(r?);
                }
            }
        }

        if out.is_empty() {
            let like_raw = format!("%{}%", escape_like(q));
            let like_norm = format!("%{}%", escape_like(&q_norm));
            let sql = if has_lvl {
                format!(
                    "SELECT {GRAMMAR_SELECT_COLS} FROM grammar_entries g
                     WHERE g.level = ?3 AND (
                        g.pattern LIKE ?1 ESCAPE '\\'
                        OR g.formation LIKE ?1 ESCAPE '\\'
                        OR g.romaji_norm LIKE ?2 ESCAPE '\\'
                        OR g.meaning_vi_norm LIKE ?2 ESCAPE '\\'
                        OR g.explanation_vi_norm LIKE ?2 ESCAPE '\\'
                     ) ORDER BY g.sort_order ASC LIMIT ?4"
                )
            } else {
                format!(
                    "SELECT {GRAMMAR_SELECT_COLS} FROM grammar_entries g
                     WHERE (
                        g.pattern LIKE ?1 ESCAPE '\\'
                        OR g.formation LIKE ?1 ESCAPE '\\'
                        OR g.romaji_norm LIKE ?2 ESCAPE '\\'
                        OR g.meaning_vi_norm LIKE ?2 ESCAPE '\\'
                        OR g.explanation_vi_norm LIKE ?2 ESCAPE '\\'
                     ) ORDER BY g.sort_order ASC LIMIT ?3"
                )
            };
            let mut stmt = self.conn.prepare(&sql)?;
            if has_lvl {
                let rows =
                    stmt.query_map(params![like_raw, like_norm, lvl, max_rows], map_grammar_row)?;
                for r in rows {
                    out.push(r?);
                }
            } else {
                let rows =
                    stmt.query_map(params![like_raw, like_norm, max_rows], map_grammar_row)?;
                for r in rows {
                    out.push(r?);
                }
            }
        }

        Ok(out)
    }

    pub fn toggle_grammar_mastered(&self, grammar_id: &str) -> Result<bool, KotoJpError> {
        let gid = grammar_id.trim();
        if gid.is_empty() {
            return Err(KotoJpError::InvalidInput {
                msg: "Mã ngữ pháp không hợp lệ.".into(),
            });
        }
        let now_m = now_unix_ms();
        let cur: i32 = self
            .conn
            .query_row(
                "SELECT COALESCE(is_mastered, 0) FROM grammar_progress WHERE grammar_id = ?1",
                params![gid],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);
        let next = if cur == 0 { 1 } else { 0 };
        self.conn.execute(
            "INSERT INTO grammar_progress (grammar_id, is_mastered, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(grammar_id) DO UPDATE SET
                is_mastered = excluded.is_mastered,
                updated_at = excluded.updated_at",
            params![gid, next, now_m],
        )?;
        Ok(next == 1)
    }

    pub fn list_mastered_grammar_ids(&self) -> Result<Vec<String>, KotoJpError> {
        let mut stmt = self.conn.prepare(
            "SELECT grammar_id FROM grammar_progress WHERE is_mastered = 1 ORDER BY grammar_id ASC",
        )?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    fn get_or_default_grammar_card(&self, grammar_id: &str) -> Result<SrsCardRecord, KotoJpError> {
        let row: Option<SrsCardRecord> = self
            .conn
            .query_row(
                "SELECT gs.grammar_id, gs.state, gs.stability, gs.difficulty, gs.elapsed_days,
                        gs.scheduled_days, gs.reps, gs.lapses, gs.due_at, gs.last_review,
                        COALESCE(gp.is_mastered, 0), gs.updated_at
                 FROM grammar_srs gs
                 LEFT JOIN grammar_progress gp ON gp.grammar_id = gs.grammar_id
                 WHERE gs.grammar_id = ?1",
                params![grammar_id],
                |r| {
                    Ok(SrsCardRecord {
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
                        is_favorite: false,
                        is_mastered: r.get::<_, i32>(10)? != 0,
                        updated_at: r.get(11)?,
                        favorite_updated_at: 0,
                    })
                },
            )
            .optional()?;
        if let Some(card) = row {
            return Ok(card);
        }
        let is_mastered = self
            .conn
            .query_row(
                "SELECT COALESCE(is_mastered, 0) FROM grammar_progress WHERE grammar_id = ?1",
                params![grammar_id],
                |r| r.get::<_, i32>(0),
            )
            .optional()?
            .unwrap_or(0)
            != 0;
        Ok(SrsCardRecord {
            vocab_id: grammar_id.to_string(),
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
            is_mastered,
            updated_at: 0,
            favorite_updated_at: 0,
        })
    }

    pub fn get_due_grammar_cards(
        &self,
        jlpt_level: &str,
        new_limit: i32,
        total_limit: i32,
        now_sec: Option<i64>,
    ) -> Result<Vec<GrammarCardEntry>, KotoJpError> {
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
                    "SELECT {GRAMMAR_SELECT_COLS},
                            gs.state, gs.due_at, gs.reps, gs.lapses, gs.stability, gs.difficulty,
                            COALESCE(gp.is_mastered, 0)
                     FROM grammar_entries g
                     JOIN grammar_srs gs ON gs.grammar_id = g.id
                     LEFT JOIN grammar_progress gp ON gp.grammar_id = g.id
                     WHERE gs.state != 0 AND gs.due_at <= ?1 AND g.level = ?2
                     ORDER BY gs.due_at ASC, g.sort_order ASC
                     LIMIT ?3"
                )
            } else {
                format!(
                    "SELECT {GRAMMAR_SELECT_COLS},
                            gs.state, gs.due_at, gs.reps, gs.lapses, gs.stability, gs.difficulty,
                            COALESCE(gp.is_mastered, 0)
                     FROM grammar_entries g
                     JOIN grammar_srs gs ON gs.grammar_id = g.id
                     LEFT JOIN grammar_progress gp ON gp.grammar_id = g.id
                     WHERE gs.state != 0 AND gs.due_at <= ?1
                     ORDER BY gs.due_at ASC, g.sort_order ASC
                     LIMIT ?2"
                )
            };
            let mut stmt = self.conn.prepare(&sql)?;
            if let Some(lvl) = level_opt {
                let rows = stmt.query_map(params![now, lvl, safe_total], map_grammar_card_row)?;
                for r in rows {
                    let item = r?;
                    if seen.insert(item.entry.id.clone()) {
                        out.push(item);
                    }
                }
            } else {
                let rows = stmt.query_map(params![now, safe_total], map_grammar_card_row)?;
                for r in rows {
                    let item = r?;
                    if seen.insert(item.entry.id.clone()) {
                        out.push(item);
                    }
                }
            }
        }

        let remaining = (safe_total - out.len() as i32).min(safe_new);
        if remaining > 0 {
            let sql = if level_opt.is_some() {
                format!(
                    "SELECT {GRAMMAR_SELECT_COLS},
                            COALESCE(gs.state, 0), COALESCE(gs.due_at, 0), COALESCE(gs.reps, 0),
                            COALESCE(gs.lapses, 0), COALESCE(gs.stability, 0.0),
                            COALESCE(gs.difficulty, 0.0), COALESCE(gp.is_mastered, 0)
                     FROM grammar_entries g
                     LEFT JOIN grammar_srs gs ON gs.grammar_id = g.id
                     LEFT JOIN grammar_progress gp ON gp.grammar_id = g.id
                     WHERE COALESCE(gs.state, 0) = 0 AND g.level = ?1
                     ORDER BY g.sort_order ASC, g.id ASC
                     LIMIT ?2"
                )
            } else {
                format!(
                    "SELECT {GRAMMAR_SELECT_COLS},
                            COALESCE(gs.state, 0), COALESCE(gs.due_at, 0), COALESCE(gs.reps, 0),
                            COALESCE(gs.lapses, 0), COALESCE(gs.stability, 0.0),
                            COALESCE(gs.difficulty, 0.0), COALESCE(gp.is_mastered, 0)
                     FROM grammar_entries g
                     LEFT JOIN grammar_srs gs ON gs.grammar_id = g.id
                     LEFT JOIN grammar_progress gp ON gp.grammar_id = g.id
                     WHERE COALESCE(gs.state, 0) = 0
                     ORDER BY g.sort_order ASC, g.id ASC
                     LIMIT ?1"
                )
            };
            let mut stmt = self.conn.prepare(&sql)?;
            if let Some(lvl) = level_opt {
                let rows = stmt.query_map(params![lvl, remaining], map_grammar_card_row)?;
                for r in rows {
                    let item = r?;
                    if seen.insert(item.entry.id.clone()) {
                        out.push(item);
                    }
                }
            } else {
                let rows = stmt.query_map(params![remaining], map_grammar_card_row)?;
                for r in rows {
                    let item = r?;
                    if seen.insert(item.entry.id.clone()) {
                        out.push(item);
                    }
                }
            }
        }

        Ok(out)
    }

    pub fn preview_grammar_schedule(
        &self,
        grammar_id: &str,
        now_sec: Option<i64>,
    ) -> Result<SchedulePreview, KotoJpError> {
        let gid = grammar_id.trim();
        if gid.is_empty() {
            return Err(KotoJpError::InvalidInput {
                msg: "Mã ngữ pháp không hợp lệ.".into(),
            });
        }
        let card = self.get_or_default_grammar_card(gid)?;
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let retention = self.get_fsrs_retention();
        Ok(fsrs::preview_schedule_with_retention(&card, now, retention))
    }

    pub fn submit_grammar_review(
        &mut self,
        grammar_id: &str,
        rating: ReviewRating,
        duration_ms: i64,
        now_sec: Option<i64>,
    ) -> Result<SrsCardRecord, KotoJpError> {
        let gid = grammar_id.trim();
        if gid.is_empty() {
            return Err(KotoJpError::InvalidInput {
                msg: "Mã ngữ pháp không hợp lệ.".into(),
            });
        }
        let now_s = now_sec.unwrap_or_else(now_unix_sec);
        let now_m = match now_sec {
            Some(s) => s.saturating_mul(1000),
            None => now_unix_ms(),
        };
        let has_prev_srs = self
            .conn
            .query_row(
                "SELECT 1 FROM grammar_srs WHERE grammar_id = ?1",
                params![gid],
                |r| r.get::<_, i32>(0),
            )
            .optional()?
            .is_some();
        let prev_progress: Option<(bool, i64)> = self
            .conn
            .query_row(
                "SELECT is_mastered, updated_at FROM grammar_progress WHERE grammar_id = ?1",
                params![gid],
                |r| Ok((r.get::<_, i32>(0)? != 0, r.get(1)?)),
            )
            .optional()?;
        let cur = self.get_or_default_grammar_card(gid)?;
        let retention = self.get_fsrs_retention();
        let next = fsrs::schedule_review_with_retention(&cur, rating, now_s, now_m, retention);
        let device_id = self.get_device_id()?;
        let log_id = format!("g_{}_{}_{:x}", device_id, now_m, rand::random::<u32>());

        let tx = self.conn.unchecked_transaction()?;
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
                gid,
                next.state,
                next.stability,
                next.difficulty,
                next.elapsed_days,
                next.scheduled_days,
                next.reps,
                next.lapses,
                next.due_at,
                next.last_review,
                next.updated_at,
            ],
        )?;
        if next.scheduled_days >= fsrs::MASTERED_INTERVAL_DAYS {
            tx.execute(
                "INSERT INTO grammar_progress (grammar_id, is_mastered, updated_at)
                 VALUES (?1, 1, ?2)
                 ON CONFLICT(grammar_id) DO UPDATE SET
                   is_mastered = 1,
                   updated_at = excluded.updated_at",
                params![gid, now_m],
            )?;
        } else if rating == ReviewRating::Again && cur.state == CardState::Review as i32 {
            tx.execute(
                "INSERT INTO grammar_progress (grammar_id, is_mastered, updated_at)
                 VALUES (?1, 0, ?2)
                 ON CONFLICT(grammar_id) DO UPDATE SET
                   is_mastered = 0,
                   updated_at = excluded.updated_at",
                params![gid, now_m],
            )?;
        }
        tx.execute(
            "INSERT INTO grammar_review_logs
             (id, grammar_id, rating, state_before, elapsed_days, scheduled_days, reviewed_at, duration_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                log_id,
                gid,
                rating.as_i32(),
                cur.state,
                next.elapsed_days,
                next.scheduled_days,
                now_s,
                duration_ms.clamp(0, 3_600_000),
            ],
        )?;
        tx.commit()?;
        if self.undo_stack.len() >= super::MAX_UNDO_STACK {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(super::UndoTarget::Grammar {
            grammar_id: gid.to_string(),
            prev_state: if has_prev_srs {
                Some(super::GrammarUndoSnapshot {
                    card: cur,
                    prev_progress,
                })
            } else {
                None
            },
            log_id,
        });
        Ok(next)
    }

    pub fn grammar_due_count(
        &self,
        jlpt_level: &str,
        now_sec: Option<i64>,
    ) -> Result<i32, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let c: i32 = if let Some(lvl) = normalize_jlpt_filter(jlpt_level) {
            self.conn.query_row(
                "SELECT COUNT(*) FROM grammar_entries g
                 JOIN grammar_srs gs ON gs.grammar_id = g.id
                 WHERE gs.state != 0 AND gs.due_at <= ?1 AND g.level = ?2",
                params![now, lvl],
                |r| r.get(0),
            )?
        } else {
            self.conn.query_row(
                "SELECT COUNT(*) FROM grammar_entries g
                 JOIN grammar_srs gs ON gs.grammar_id = g.id
                 WHERE gs.state != 0 AND gs.due_at <= ?1",
                params![now],
                |r| r.get(0),
            )?
        };
        Ok(c)
    }

    pub(crate) fn load_grammar_pool(
        &self,
        jlpt_level: Option<&str>,
    ) -> Result<Vec<GrammarEntry>, KotoJpError> {
        let mut out = Vec::new();
        if let Some(lvl) = jlpt_level {
            let sql = format!(
                "SELECT {GRAMMAR_SELECT_COLS} FROM grammar_entries g
                 WHERE g.level = ?1 ORDER BY RANDOM()"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![lvl], map_grammar_row)?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let sql =
                format!("SELECT {GRAMMAR_SELECT_COLS} FROM grammar_entries g ORDER BY RANDOM()");
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map([], map_grammar_row)?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    pub fn generate_grammar_quiz(
        &self,
        jlpt_level: &str,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.generate_grammar_quiz_by_mode(jlpt_level, "meaning", count)
    }

    pub fn generate_grammar_quiz_by_mode(
        &self,
        jlpt_level: &str,
        mode: &str,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        let want = count.clamp(1, 50) as usize;
        let level_opt = normalize_jlpt_filter(jlpt_level);
        let pool = self.load_grammar_pool(level_opt)?;
        if pool.is_empty() {
            return Ok(vec![]);
        }
        let all_pool = if pool.len() < 4 && level_opt.is_some() {
            self.load_grammar_pool(None)?
        } else {
            pool.clone()
        };
        if all_pool.len() < 4 {
            return Ok(vec![]);
        }

        let mut rng = thread_rng();
        let mut candidates = pool;
        candidates.shuffle(&mut rng);
        let is_fill_blank = mode.trim().eq_ignore_ascii_case("fill_blank");

        let mut questions = Vec::new();
        for target in candidates {
            if questions.len() >= want {
                break;
            }
            let mut same_lvl: Vec<&GrammarEntry> = all_pool
                .iter()
                .filter(|g| g.id != target.id && g.level == target.level)
                .collect();
            let mut other_lvl: Vec<&GrammarEntry> = all_pool
                .iter()
                .filter(|g| g.id != target.id && g.level != target.level)
                .collect();
            same_lvl.shuffle(&mut rng);
            other_lvl.shuffle(&mut rng);

            if is_fill_blank {
                let Some((blanked, vi_context)) = make_grammar_fill_blank(&target) else {
                    continue;
                };
                let Some((opts, idx)) = build_unique_options(
                    &target.pattern,
                    same_lvl
                        .iter()
                        .chain(other_lvl.iter())
                        .map(|d| d.pattern.as_str()),
                    &mut rng,
                ) else {
                    continue;
                };
                let hint = if target.formation.trim().is_empty() {
                    target.meaning_vi.clone()
                } else {
                    format!("{} · {}", target.meaning_vi, target.formation)
                };
                questions.push(QuizQuestion {
                    vocab_id: target.id.clone(),
                    mode: "fill_blank".to_string(),
                    prompt: blanked,
                    sub_prompt: vi_context,
                    correct_answer: target.pattern.trim().to_string(),
                    options: opts,
                    correct_index: idx,
                    hint,
                });
            } else {
                let Some((opts, idx)) = build_unique_options(
                    &target.meaning_vi,
                    same_lvl
                        .iter()
                        .chain(other_lvl.iter())
                        .map(|d| d.meaning_vi.as_str()),
                    &mut rng,
                ) else {
                    continue;
                };

                let sub_prompt = if target.formation.trim().is_empty() {
                    target.level.clone()
                } else if target.level.trim().is_empty() {
                    target.formation.clone()
                } else {
                    format!("{} · {}", target.level, target.formation)
                };
                let hint = if !target.example_jp.trim().is_empty() {
                    target.example_jp.clone()
                } else {
                    target.explanation_vi.clone()
                };

                questions.push(QuizQuestion {
                    vocab_id: target.id.clone(),
                    mode: "grammar".to_string(),
                    prompt: target.pattern.clone(),
                    sub_prompt,
                    correct_answer: target.meaning_vi.trim().to_string(),
                    options: opts,
                    correct_index: idx,
                    hint,
                });
            }
        }

        Ok(questions)
    }
}
