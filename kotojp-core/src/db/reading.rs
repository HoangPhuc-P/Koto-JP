use super::{normalize_jlpt_filter, now_unix_ms, now_unix_sec, BulkImportGuard, Database};
use crate::error::KotoJpError;
use crate::models::{ReadingPassageDetail, ReadingPassageSummary, ReadingQuestion};
use crate::sync;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawReadingEntry {
    id: String,
    #[serde(default)]
    level: String,
    #[serde(default)]
    title_jp: String,
    #[serde(default)]
    title_vi: String,
    #[serde(default)]
    passage_jp: String,
    #[serde(default)]
    passage_furigana: String,
    #[serde(default)]
    translation_vi: String,
    #[serde(default)]
    key_vocab: Vec<String>,
    #[serde(default)]
    questions: Vec<ReadingQuestion>,
}

/// Compare two `(best_score, total_questions)` pairs by accuracy ratio without
/// floating-point rounding, keeping each score strictly paired with its own total.
pub(crate) fn better_reading_score(
    score_a: i32,
    total_a: i32,
    score_b: i32,
    total_b: i32,
) -> (i32, i32) {
    let sa = score_a.max(0);
    let ta = total_a.max(0);
    let sb = score_b.max(0);
    let tb = total_b.max(0);
    if ta == 0 && tb == 0 {
        return (sa.max(sb), 0);
    }
    if ta == 0 {
        return (sb, tb);
    }
    if tb == 0 {
        return (sa, ta);
    }
    let lhs = (sa as i64).saturating_mul(tb as i64);
    let rhs = (sb as i64).saturating_mul(ta as i64);
    if lhs > rhs {
        (sa, ta)
    } else if rhs > lhs {
        (sb, tb)
    } else if (ta, sa) >= (tb, sb) {
        (sa, ta)
    } else {
        (sb, tb)
    }
}

impl Database {
    pub fn import_reading_pack_gzip(&self, gz_bytes: &[u8]) -> Result<i32, KotoJpError> {
        let json_str = sync::gunzip_utf8(gz_bytes)?;
        let items: Vec<RawReadingEntry> = serde_json::from_str(&json_str)?;

        let _bulk_guard = BulkImportGuard::new(&self.conn);
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM reading_entries", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO reading_entries (
                    id, level, title_jp, title_vi, passage_jp, passage_furigana,
                    translation_vi, key_vocab_json, questions_json, sort_order
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            )?;
            for (idx, item) in items.iter().enumerate() {
                let key_vocab_json = serde_json::to_string(&item.key_vocab)?;
                let questions_json = serde_json::to_string(&item.questions)?;
                stmt.execute(params![
                    item.id,
                    item.level,
                    item.title_jp,
                    item.title_vi,
                    item.passage_jp,
                    item.passage_furigana,
                    item.translation_vi,
                    key_vocab_json,
                    questions_json,
                    idx as i32,
                ])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

    pub fn reading_count(&self) -> Result<i32, KotoJpError> {
        let c: i32 = self
            .conn
            .query_row("SELECT COUNT(*) FROM reading_entries", [], |r| r.get(0))?;
        Ok(c)
    }

    pub fn list_reading_passages(
        &self,
        jlpt_level: &str,
        limit: i32,
    ) -> Result<Vec<ReadingPassageSummary>, KotoJpError> {
        let max_rows = limit.clamp(1, 200);
        let level_opt = normalize_jlpt_filter(jlpt_level);

        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<ReadingPassageSummary> {
            let questions_json: String = r.get(4)?;
            let parsed_q_count = serde_json::from_str::<Vec<ReadingQuestion>>(&questions_json)
                .map(|v| v.len() as i32)
                .unwrap_or(0);
            let best_score: i32 = r.get(5)?;
            let stored_total: i32 = r.get(6)?;
            let attempts: i32 = r.get(7)?;
            let completed_at: i64 = r.get(8)?;
            let total_questions = if stored_total > 0 {
                stored_total
            } else {
                parsed_q_count
            };
            Ok(ReadingPassageSummary {
                id: r.get(0)?,
                level: r.get(1)?,
                title_jp: r.get(2)?,
                title_vi: r.get(3)?,
                question_count: parsed_q_count,
                best_score,
                total_questions,
                attempts,
                completed: completed_at > 0 || attempts > 0,
            })
        };

        let mut out = Vec::new();
        if let Some(lvl) = level_opt {
            let mut stmt = self.conn.prepare(
                "SELECT r.id, r.level, r.title_jp, r.title_vi, r.questions_json,
                        COALESCE(p.best_score, 0), COALESCE(p.total_questions, 0),
                        COALESCE(p.attempts, 0), COALESCE(p.completed_at, 0)
                 FROM reading_entries r
                 LEFT JOIN reading_progress p ON p.reading_id = r.id
                 WHERE r.level = ?1
                 ORDER BY r.sort_order ASC, r.id ASC
                 LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![lvl, max_rows], map_row)?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT r.id, r.level, r.title_jp, r.title_vi, r.questions_json,
                        COALESCE(p.best_score, 0), COALESCE(p.total_questions, 0),
                        COALESCE(p.attempts, 0), COALESCE(p.completed_at, 0)
                 FROM reading_entries r
                 LEFT JOIN reading_progress p ON p.reading_id = r.id
                 ORDER BY r.sort_order ASC, r.id ASC
                 LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![max_rows], map_row)?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    pub fn get_reading_passage(
        &self,
        reading_id: &str,
    ) -> Result<Option<ReadingPassageDetail>, KotoJpError> {
        let rid = reading_id.trim();
        if rid.is_empty() {
            return Ok(None);
        }
        let row = self
            .conn
            .query_row(
                "SELECT r.id, r.level, r.title_jp, r.title_vi, r.passage_jp,
                        r.passage_furigana, r.translation_vi, r.key_vocab_json,
                        r.questions_json, COALESCE(p.best_score, 0), COALESCE(p.attempts, 0)
                 FROM reading_entries r
                 LEFT JOIN reading_progress p ON p.reading_id = r.id
                 WHERE r.id = ?1",
                params![rid],
                |r| {
                    let kv_json: String = r.get(7)?;
                    let q_json: String = r.get(8)?;
                    let key_vocab =
                        serde_json::from_str::<Vec<String>>(&kv_json).unwrap_or_default();
                    let questions =
                        serde_json::from_str::<Vec<ReadingQuestion>>(&q_json).unwrap_or_default();
                    Ok(ReadingPassageDetail {
                        id: r.get(0)?,
                        level: r.get(1)?,
                        title_jp: r.get(2)?,
                        title_vi: r.get(3)?,
                        passage_jp: r.get(4)?,
                        passage_furigana: r.get(5)?,
                        translation_vi: r.get(6)?,
                        key_vocab,
                        questions,
                        best_score: r.get(9)?,
                        attempts: r.get(10)?,
                    })
                },
            )
            .optional()?;
        Ok(row)
    }

    pub fn submit_reading_result(
        &self,
        reading_id: &str,
        score: i32,
        total: i32,
        now_sec: Option<i64>,
    ) -> Result<(), KotoJpError> {
        let rid = reading_id.trim();
        if rid.is_empty() {
            return Err(KotoJpError::InvalidInput {
                msg: "Mã bài đọc hiểu không hợp lệ.".into(),
            });
        }
        let safe_total = total.max(0);
        let safe_score = score.clamp(0, safe_total);
        let now_s = now_sec.unwrap_or_else(now_unix_sec);
        let now_m = match now_sec {
            Some(s) => s.saturating_mul(1000),
            None => now_unix_ms(),
        };
        let tx = self.conn.unchecked_transaction()?;
        let existing: Option<(i32, i32)> = tx
            .query_row(
                "SELECT best_score, total_questions FROM reading_progress WHERE reading_id = ?1",
                params![rid],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (best_score, best_total) = match existing {
            Some((prev_s, prev_t)) => better_reading_score(prev_s, prev_t, safe_score, safe_total),
            None => (safe_score, safe_total),
        };
        tx.execute(
            "INSERT INTO reading_progress
             (reading_id, best_score, total_questions, attempts, completed_at, updated_at)
             VALUES (?1, ?2, ?3, 1, ?4, ?5)
             ON CONFLICT(reading_id) DO UPDATE SET
               best_score = ?2,
               total_questions = ?3,
               attempts = reading_progress.attempts + 1,
               completed_at = MAX(reading_progress.completed_at, excluded.completed_at),
               updated_at = excluded.updated_at",
            params![rid, best_score, best_total, now_s, now_m],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn load_reading_pool(
        &self,
        jlpt_level: Option<&str>,
    ) -> Result<Vec<ReadingPassageDetail>, KotoJpError> {
        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<ReadingPassageDetail> {
            let kv_json: String = r.get(7)?;
            let q_json: String = r.get(8)?;
            let key_vocab = serde_json::from_str::<Vec<String>>(&kv_json).unwrap_or_default();
            let questions =
                serde_json::from_str::<Vec<ReadingQuestion>>(&q_json).unwrap_or_default();
            Ok(ReadingPassageDetail {
                id: r.get(0)?,
                level: r.get(1)?,
                title_jp: r.get(2)?,
                title_vi: r.get(3)?,
                passage_jp: r.get(4)?,
                passage_furigana: r.get(5)?,
                translation_vi: r.get(6)?,
                key_vocab,
                questions,
                best_score: 0,
                attempts: 0,
            })
        };

        let mut out = Vec::new();
        if let Some(lvl) = jlpt_level {
            let mut stmt = self.conn.prepare(
                "SELECT id, level, title_jp, title_vi, passage_jp, passage_furigana,
                        translation_vi, key_vocab_json, questions_json
                 FROM reading_entries WHERE level = ?1 ORDER BY RANDOM()",
            )?;
            let rows = stmt.query_map(params![lvl], map_row)?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT id, level, title_jp, title_vi, passage_jp, passage_furigana,
                        translation_vi, key_vocab_json, questions_json
                 FROM reading_entries ORDER BY RANDOM()",
            )?;
            let rows = stmt.query_map([], map_row)?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }
}
