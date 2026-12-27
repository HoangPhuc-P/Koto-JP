use super::{
    escape_like, normalize_jlpt_filter, now_unix_ms, quiz::build_unique_options, Database,
};
use crate::error::KotoJpError;
use crate::japanese::{normalize_romaji, strip_vietnamese_diacritics};
use crate::models::{GrammarEntry, QuizQuestion};
use crate::sync;
use rand::seq::SliceRandom;
use rand::thread_rng;
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;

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
}

const GRAMMAR_SELECT_COLS: &str = "
    g.id, g.level, g.pattern, g.romaji, g.meaning_vi,
    g.formation, g.explanation_vi, g.example_jp, g.example_vi,
    g.example2_jp, g.example2_vi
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

impl Database {
    pub fn import_grammar_pack_gzip(&self, gz_bytes: &[u8]) -> Result<i32, KotoJpError> {
        let json_str = sync::gunzip_utf8(gz_bytes)?;
        let items: Vec<RawGrammarEntry> = serde_json::from_str(&json_str)?;

        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM grammar_entries", [])?;
        tx.execute("DELETE FROM grammar_fts", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO grammar_entries (
                    id, level, pattern, romaji, romaji_norm,
                    meaning_vi, meaning_vi_norm, formation,
                    explanation_vi, explanation_vi_norm,
                    example_jp, example_vi, example2_jp, example2_vi, sort_order
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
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
        let max_rows = limit.clamp(1, 300);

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
            if let Ok(mut stmt) = self.conn.prepare(&sql) {
                if has_lvl {
                    if let Ok(rows) = stmt.query_map(params![fts_q, lvl, max_rows], map_grammar_row)
                    {
                        for r in rows.flatten() {
                            out.push(r);
                        }
                    }
                } else if let Ok(rows) = stmt.query_map(params![fts_q, max_rows], map_grammar_row) {
                    for r in rows.flatten() {
                        out.push(r);
                    }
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

    fn load_grammar_pool(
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

        let mut questions = Vec::new();
        for target in candidates {
            if questions.len() >= want {
                break;
            }
            let mut distractors: Vec<&GrammarEntry> =
                all_pool.iter().filter(|g| g.id != target.id).collect();
            distractors.shuffle(&mut rng);

            let Some((opts, idx)) = build_unique_options(
                &target.meaning_vi,
                distractors.iter().map(|d| d.meaning_vi.as_str()),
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

        Ok(questions)
    }
}
