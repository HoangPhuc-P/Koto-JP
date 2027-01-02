use super::{
    append_filters, escape_like, map_vocab_row, normalize_jlpt_filter, now_unix_ms, now_unix_sec,
    BulkImportGuard, Database,
};
use crate::error::KotoJpError;
use crate::japanese::{katakana_to_hiragana, normalize_romaji, strip_vietnamese_diacritics};
use crate::models::{BackupImportResult, LessonSummary, VocabEntry};
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, OptionalExtension};
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawVocab {
    id: String,
    lesson: i32,
    #[serde(default)]
    lesson_title: String,
    #[serde(default)]
    kanji: String,
    #[serde(default)]
    hiragana: String,
    #[serde(default)]
    romaji: String,
    #[serde(default)]
    hanviet: String,
    #[serde(default)]
    meaning: String,
    #[serde(default)]
    word_type: String,
    #[serde(default)]
    level: String,
    #[serde(default)]
    example_jp: String,
    #[serde(default)]
    example_romaji: String,
    #[serde(default)]
    example_vi: String,
    #[serde(default)]
    note: String,
}

impl Database {
    pub fn import_vocab_json_gzip(&self, gz_bytes: &[u8]) -> Result<i32, KotoJpError> {
        let json_str = crate::sync::gunzip_utf8(gz_bytes)?;
        self.import_vocab_json(&json_str)
    }

    pub fn import_vocab_json(&self, json_str: &str) -> Result<i32, KotoJpError> {
        let clean = json_str.trim_start_matches('\u{FEFF}');
        let items: Vec<RawVocab> = serde_json::from_str(clean)?;
        if items.iter().any(|item| item.lesson <= 0) {
            return Err(KotoJpError::InvalidInput {
                msg: "Số bài học trong gói từ vựng phải lớn hơn 0.".into(),
            });
        }
        let incoming_ids: HashSet<&str> = items.iter().map(|i| i.id.as_str()).collect();

        let _bulk_guard = BulkImportGuard::new(&self.conn);
        let tx = self.conn.unchecked_transaction()?;
        {
            // Remove canonical vocab entries (lesson > 0) no longer present, preserving custom mined words (lesson = 0)
            let existing_ids: Vec<String> = {
                let mut stmt = tx.prepare("SELECT id FROM vocab WHERE lesson > 0")?;
                let rows = stmt.query_map([], |r| r.get(0))?;
                let mut ids = Vec::new();
                for r in rows {
                    ids.push(r?);
                }
                ids
            };
            {
                let mut del_stmt = tx.prepare("DELETE FROM vocab WHERE id = ?1")?;
                for eid in existing_ids {
                    if !incoming_ids.contains(eid.as_str()) {
                        del_stmt.execute(params![eid])?;
                    }
                }
            }

            tx.execute(
                "DELETE FROM vocab_fts WHERE id NOT IN (SELECT id FROM vocab WHERE lesson = 0)",
                [],
            )?;
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO vocab
                 (id, lesson, lesson_title, kanji, hiragana, romaji, romaji_norm, hanviet, hanviet_norm,
                  meaning, meaning_norm, word_type, level, example_jp, example_romaji, example_vi, note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17)",
            )?;
            let mut fts_stmt = tx.prepare(
                "INSERT INTO vocab_fts (id, kanji, hiragana, romaji_norm, hanviet_norm, meaning_norm, example_jp, note)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?;
            let mut srs_stmt = tx.prepare(
                "INSERT OR IGNORE INTO srs_cards
                 (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at)
                 VALUES (?1, 0, 0.0, 0.0, 0, 0, 0, 0, 0, 0, 0, 0, 0)",
            )?;

            for item in &items {
                let romaji_norm = normalize_romaji(&item.romaji);
                let hanviet_norm = strip_vietnamese_diacritics(&item.hanviet);
                let meaning_norm = strip_vietnamese_diacritics(&item.meaning);
                let hira_folded = katakana_to_hiragana(&item.hiragana);
                let ex_vi_norm = strip_vietnamese_diacritics(&item.example_vi);

                stmt.execute(params![
                    item.id,
                    item.lesson,
                    item.lesson_title,
                    item.kanji,
                    item.hiragana,
                    item.romaji,
                    romaji_norm,
                    item.hanviet,
                    hanviet_norm,
                    item.meaning,
                    meaning_norm,
                    item.word_type,
                    item.level,
                    item.example_jp,
                    item.example_romaji,
                    item.example_vi,
                    item.note,
                ])?;
                fts_stmt.execute(params![
                    item.id,
                    item.kanji,
                    hira_folded,
                    format!("{} {}", item.romaji, romaji_norm),
                    hanviet_norm,
                    format!("{} {}", meaning_norm, ex_vi_norm),
                    item.example_jp,
                    strip_vietnamese_diacritics(&item.note),
                ])?;
                srs_stmt.execute(params![item.id])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

    pub fn vocab_count(&self) -> Result<i32, KotoJpError> {
        let c: i32 = self
            .conn
            .query_row("SELECT COUNT(*) FROM vocab", [], |r| r.get(0))?;
        Ok(c)
    }

    /// Search vocabulary with Katakana/Hiragana folding, escaped LIKE wildcards,
    /// `example_vi` coverage, and deterministic relevance ranking.
    /// `lesson_filter`: `-1` for all.
    /// `status_filter`: `0=All, 1=Favorite, 2=Due, 3=Mastered, 4=Unlearned`.
    pub fn search_vocab(
        &self,
        query: &str,
        lesson_filter: i32,
        status_filter: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        let q = query.trim();
        let now = now_unix_sec();
        let max_rows = limit.clamp(1, 1000);

        if q.is_empty() {
            let mut sql = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note,
                        COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                        COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                        COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
                 FROM vocab v
                 LEFT JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE 1=1 ",
            );
            append_filters(&mut sql, lesson_filter, status_filter, now);
            sql.push_str(" ORDER BY v.lesson ASC, v.id ASC LIMIT ?1");
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![max_rows], map_vocab_row)?;
            let mut out = Vec::new();
            for r in rows {
                out.push(r?);
            }
            return Ok(out);
        }

        let q_hira = katakana_to_hiragana(q);
        let q_norm = strip_vietnamese_diacritics(q);
        let q_romaji = normalize_romaji(&q_norm);
        let fts_query = super::build_fts_query(&q_norm, &q_romaji);

        let mut seen = HashSet::new();
        let mut results: Vec<VocabEntry> = Vec::new();

        let escaped_raw = escape_like(q);
        let escaped_hira = escape_like(&q_hira);
        let escaped_norm = escape_like(&q_norm);
        let escaped_romaji = if q_romaji.is_empty() {
            escaped_norm.clone()
        } else {
            escape_like(&q_romaji)
        };

        let like_raw = format!("%{}%", escaped_raw);
        let like_hira = format!("%{}%", escaped_hira);
        let like_norm = format!("%{}%", escaped_norm);
        let like_romaji = format!("%{}%", escaped_romaji);
        let prefix_raw = format!("{}%", escaped_raw);
        let prefix_hira = format!("{}%", escaped_hira);
        let prefix_norm = format!("{}%", escaped_norm);
        let prefix_romaji = format!("{}%", escaped_romaji);

        // Stage A1: Indexed exact & B-tree prefix range seek on kanji, hiragana, romaji_norm
        let k_hi = super::next_prefix_bound(q).unwrap_or_else(|| format!("{}\u{10FFFF}", q));
        let h_hi =
            super::next_prefix_bound(&q_hira).unwrap_or_else(|| format!("{}\u{10FFFF}", q_hira));
        let r_q = if q_romaji.is_empty() {
            q_norm.as_str()
        } else {
            q_romaji.as_str()
        };
        let r_hi = super::next_prefix_bound(r_q).unwrap_or_else(|| format!("{}\u{10FFFF}", r_q));

        let mut prefix_sql = String::from(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE (
                (v.kanji >= ?1 AND v.kanji < ?2)
                OR (v.hiragana >= ?3 AND v.hiragana < ?4)
                OR (v.romaji_norm >= ?5 AND v.romaji_norm < ?6)
             ) ",
        );
        append_filters(&mut prefix_sql, lesson_filter, status_filter, now);
        prefix_sql.push_str(
            " ORDER BY
                CASE
                  WHEN v.kanji = ?1 OR v.hiragana = ?3 OR v.romaji_norm = ?5 THEN 0
                  ELSE 1
                END ASC,
                v.lesson ASC,
                v.id ASC
              LIMIT ?7",
        );
        {
            let mut stmt = self.conn.prepare(&prefix_sql)?;
            let rows = stmt.query_map(
                params![q, k_hi, q_hira, h_hi, r_q, r_hi, max_rows],
                map_vocab_row,
            )?;
            for r in rows {
                let item = r?;
                if seen.insert(item.id.clone()) {
                    results.push(item);
                }
            }
        }

        // Stage A2: FTS5 MATCH (covers meaning, hanviet, romaji, kanji, example_jp, note)
        if (results.len() as i32) < max_rows && !fts_query.is_empty() {
            let mut fts_sql = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note,
                        COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                        COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                        COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
                 FROM vocab_fts f
                 JOIN vocab v ON v.id = f.id
                 LEFT JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE vocab_fts MATCH ?1 ",
            );
            append_filters(&mut fts_sql, lesson_filter, status_filter, now);
            fts_sql.push_str(
                " ORDER BY
                    CASE
                      WHEN v.kanji = ?2 OR v.hiragana = ?3 OR v.romaji_norm = ?4 THEN 0
                      WHEN v.meaning_norm = ?5 OR v.hanviet_norm = ?5 THEN 1
                      WHEN v.meaning_norm LIKE ?6 ESCAPE '\\' THEN 2
                      ELSE 3
                    END ASC,
                    bm25(vocab_fts, 0.0, 10.0, 8.0, 6.0, 5.0, 4.0, 1.0, 0.5),
                    v.lesson ASC,
                    v.id ASC
                  LIMIT ?7",
            );

            let mut stmt = self.conn.prepare(&fts_sql)?;
            let fts_hits: Vec<VocabEntry> = match stmt.query_map(
                params![
                    fts_query,
                    q,
                    q_hira,
                    q_romaji,
                    q_norm,
                    prefix_norm,
                    max_rows
                ],
                map_vocab_row,
            ) {
                Ok(rows) => rows.collect::<Result<Vec<_>, _>>()?,
                Err(_) => Vec::new(),
            };
            for r in fts_hits {
                if seen.insert(r.id.clone()) {
                    results.push(r);
                    if results.len() as i32 >= max_rows {
                        break;
                    }
                }
            }
        }

        // Stage B: Bounded LIKE fallback ONLY when Stage A returned zero matches
        // (e.g., mid-word kana/kanji substring or literal wildcard chars not tokenized by FTS5)
        if results.is_empty() {
            let mut sql = String::from(
                "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                        v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                        v.note,
                        COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                        COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                        COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
                 FROM vocab v
                 LEFT JOIN srs_cards s ON v.id = s.vocab_id
                 WHERE (
                    v.kanji LIKE ?1 ESCAPE '\\'
                    OR v.hiragana LIKE ?2 ESCAPE '\\'
                    OR v.romaji_norm LIKE ?4 ESCAPE '\\'
                    OR v.hanviet_norm LIKE ?3 ESCAPE '\\'
                    OR v.meaning_norm LIKE ?3 ESCAPE '\\'
                    OR v.example_jp LIKE ?1 ESCAPE '\\'
                    OR v.example_vi LIKE ?1 ESCAPE '\\'
                    OR v.note LIKE ?1 ESCAPE '\\'
                 ) ",
            );
            append_filters(&mut sql, lesson_filter, status_filter, now);
            sql.push_str(
                " ORDER BY
                    CASE
                      WHEN v.kanji = ?5 OR v.hiragana = ?6 OR v.romaji_norm = ?7 THEN 0
                      WHEN v.kanji LIKE ?8 ESCAPE '\\' OR v.hiragana LIKE ?9 ESCAPE '\\' THEN 1
                      WHEN v.romaji_norm LIKE ?10 ESCAPE '\\' OR v.hanviet_norm LIKE ?11 ESCAPE '\\' THEN 2
                      WHEN v.meaning_norm LIKE ?3 ESCAPE '\\' THEN 3
                      ELSE 4
                    END ASC,
                    v.lesson ASC,
                    v.id ASC
                  LIMIT ?12",
            );

            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(
                params![
                    like_raw,
                    like_hira,
                    like_norm,
                    like_romaji,
                    q,
                    q_hira,
                    q_romaji,
                    prefix_raw,
                    prefix_hira,
                    prefix_romaji,
                    prefix_norm,
                    max_rows
                ],
                map_vocab_row,
            )?;
            for r in rows {
                let item = r?;
                if seen.insert(item.id.clone()) {
                    results.push(item);
                }
            }
        }

        Ok(results)
    }

    pub fn get_vocab_by_id(&self, vocab_id: &str) -> Result<Option<VocabEntry>, KotoJpError> {
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.id = ?1",
        )?;
        Ok(stmt
            .query_row(params![vocab_id], map_vocab_row)
            .optional()?)
    }

    pub fn toggle_favorite(&self, vocab_id: &str) -> Result<bool, KotoJpError> {
        let now_m = now_unix_ms();
        let cur: i32 = self
            .conn
            .query_row(
                "SELECT COALESCE(is_favorite, 0) FROM srs_cards WHERE vocab_id = ?1",
                params![vocab_id],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);
        let next = if cur == 0 { 1 } else { 0 };
        self.conn.execute(
            "INSERT INTO srs_cards (vocab_id, is_favorite, updated_at, favorite_updated_at) VALUES (?1, ?2, 0, ?3)
             ON CONFLICT(vocab_id) DO UPDATE SET is_favorite = excluded.is_favorite, favorite_updated_at = excluded.favorite_updated_at",
            params![vocab_id, next, now_m],
        )?;
        Ok(next == 1)
    }

    pub fn toggle_mastered(&self, vocab_id: &str) -> Result<bool, KotoJpError> {
        let now_s = now_unix_sec();
        let now_m = now_unix_ms();
        let cur: i32 = self
            .conn
            .query_row(
                "SELECT COALESCE(is_mastered, 0) FROM srs_cards WHERE vocab_id = ?1",
                params![vocab_id],
                |r| r.get(0),
            )
            .optional()?
            .unwrap_or(0);
        let next = if cur == 0 { 1 } else { 0 };
        if next == 1 {
            self.conn.execute(
                "INSERT INTO srs_cards (vocab_id, state, stability, difficulty, scheduled_days, reps, due_at, last_review, is_mastered, updated_at, mastered_updated_at)
                 VALUES (?1, 2, 21.0, 5.0, 21, 1, ?2, ?3, 1, ?4, ?4)
                 ON CONFLICT(vocab_id) DO UPDATE SET
                    is_mastered = 1,
                    state = 2,
                    stability = CASE WHEN srs_cards.stability < 21.0 THEN 21.0 ELSE srs_cards.stability END,
                    difficulty = CASE WHEN srs_cards.difficulty <= 0.0 THEN 5.0 ELSE srs_cards.difficulty END,
                    scheduled_days = CASE WHEN srs_cards.scheduled_days < 21 THEN 21 ELSE srs_cards.scheduled_days END,
                    reps = CASE WHEN srs_cards.reps < 1 THEN 1 ELSE srs_cards.reps END,
                    last_review = CASE WHEN srs_cards.last_review = 0 THEN ?3 ELSE srs_cards.last_review END,
                    due_at = CASE WHEN srs_cards.due_at < ?2 THEN ?2 ELSE srs_cards.due_at END,
                    updated_at = ?4,
                    mastered_updated_at = ?4",
                params![vocab_id, now_s + 21 * 86_400, now_s, now_m],
            )?;
        } else {
            self.conn.execute(
                "INSERT INTO srs_cards (vocab_id, is_mastered, updated_at, mastered_updated_at)
                 VALUES (?1, 0, 0, ?2)
                 ON CONFLICT(vocab_id) DO UPDATE SET
                    is_mastered = 0,
                    mastered_updated_at = excluded.mastered_updated_at",
                params![vocab_id, now_m],
            )?;
        }
        Ok(next == 1)
    }

    pub fn get_lesson_practice_cards(
        &self,
        lesson: i32,
        limit: i32,
        now_sec: Option<i64>,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let max_rows = limit.clamp(1, 200);
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.lesson = ?1
             ORDER BY
               CASE
                 WHEN COALESCE(s.state, 0) != 0 AND COALESCE(s.due_at, 0) <= ?2 THEN 0
                 WHEN COALESCE(s.state, 0) = 0 THEN 1
                 WHEN COALESCE(s.is_mastered, 0) = 0 THEN 2
                 ELSE 3
               END ASC,
               COALESCE(s.due_at, 0) ASC,
               v.id ASC
             LIMIT ?3",
        )?;
        let rows = stmt.query_map(params![lesson, now, max_rows], map_vocab_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_lesson_summaries(
        &self,
        now_sec: Option<i64>,
    ) -> Result<Vec<LessonSummary>, KotoJpError> {
        let now = now_sec.unwrap_or_else(now_unix_sec);
        let mut stmt = self.conn.prepare(
            "SELECT v.lesson,
                    MIN(v.lesson_title),
                    MIN(v.level),
                    COUNT(*),
                    SUM(CASE WHEN COALESCE(s.is_mastered, 0) = 1 THEN 1 ELSE 0 END),
                    SUM(CASE WHEN COALESCE(s.state, 0) != 0 AND COALESCE(s.due_at, 0) <= ?1 THEN 1 ELSE 0 END),
                    SUM(CASE WHEN COALESCE(s.is_favorite, 0) = 1 THEN 1 ELSE 0 END)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.lesson > 0
             GROUP BY v.lesson
             ORDER BY v.lesson ASC",
        )?;
        let rows = stmt.query_map(params![now], |r| {
            Ok(LessonSummary {
                lesson: r.get(0)?,
                title: r.get(1)?,
                level: r.get(2)?,
                total: r.get(3)?,
                mastered: r.get(4)?,
                due: r.get(5)?,
                favorites: r.get(6)?,
            })
        })?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn export_anki_tsv(
        &self,
        jlpt_level: &str,
        lesson_filter: i32,
    ) -> Result<String, KotoJpError> {
        let level_opt = normalize_jlpt_filter(jlpt_level);
        let mut sql = String::from(
            "SELECT v.lesson, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.level, v.example_jp, v.example_vi
             FROM vocab v
             WHERE 1=1 ",
        );
        let mut bind: Vec<Value> = Vec::new();
        if lesson_filter != -1 {
            sql.push_str(" AND v.lesson = ? ");
            bind.push(Value::Integer(lesson_filter as i64));
        }
        if let Some(lvl) = level_opt {
            sql.push_str(" AND v.level = ? ");
            bind.push(Value::Text(lvl.to_string()));
        }
        sql.push_str(" ORDER BY v.lesson ASC, v.id ASC");

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(bind.iter()), |r| {
            Ok((
                r.get::<_, i32>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, String>(8)?,
            ))
        })?;

        let mut out = String::from(
            "Kanji\tHiragana\tRomaji\tHanViet\tMeaningVi\tExampleJp\tExampleVi\tTags\n",
        );
        for row in rows {
            let (lesson, kanji, hiragana, romaji, hanviet, meaning, level, example_jp, example_vi) =
                row?;
            let mut tags = vec!["KotoJP".to_string()];
            let lvl_tag = sanitize_anki_tag(&level);
            if !lvl_tag.is_empty() {
                tags.push(format!("JLPT_{lvl_tag}"));
            }
            if lesson > 0 {
                tags.push(format!("Lesson_{lesson:02}"));
            } else {
                tags.push("Mined".to_string());
            }

            out.push_str(&sanitize_tsv_field(&kanji));
            out.push('\t');
            out.push_str(&sanitize_tsv_field(&hiragana));
            out.push('\t');
            out.push_str(&sanitize_tsv_field(&romaji));
            out.push('\t');
            out.push_str(&sanitize_tsv_field(&hanviet));
            out.push('\t');
            out.push_str(&sanitize_tsv_field(&meaning));
            out.push('\t');
            out.push_str(&sanitize_tsv_field(&example_jp));
            out.push('\t');
            out.push_str(&sanitize_tsv_field(&example_vi));
            out.push('\t');
            out.push_str(&tags.join(" "));
            out.push('\n');
        }
        Ok(out)
    }

    /// Import custom vocabulary from an Anki-exported `.tsv` (or tab-separated) text file
    /// into lesson 0 (`Từ của tôi`). Skips headers/comments and deduplicates by `(kanji, hiragana)`.
    pub fn import_anki_tsv(&self, tsv_content: &str) -> Result<BackupImportResult, KotoJpError> {
        const MAX_TSV_BYTES: usize = 16 * 1024 * 1024;
        const MAX_TSV_ROWS: usize = 10_000;
        if tsv_content.len() > MAX_TSV_BYTES {
            return Err(KotoJpError::InvalidInput {
                msg: "Tệp TSV vượt quá giới hạn an toàn (16 MB).".into(),
            });
        }
        let clean = tsv_content.trim_start_matches('\u{FEFF}');
        let now_m = now_unix_ms();

        let mut existing: HashSet<(String, String)> = HashSet::new();
        {
            let mut stmt = self
                .conn
                .prepare("SELECT kanji, hiragana FROM vocab WHERE lesson = 0")?;
            let rows =
                stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            for r in rows {
                let (k, h) = r?;
                existing.insert((k.trim().to_string(), h.trim().to_string()));
            }
        }

        let tx = self.conn.unchecked_transaction()?;
        let mut parsed_rows = 0i32;
        let mut inserted_rows = 0i32;

        for (line_idx, raw_line) in clean.lines().enumerate() {
            if parsed_rows as usize >= MAX_TSV_ROWS {
                break;
            }
            let line = raw_line.trim_end_matches('\r');
            if line.trim().is_empty() || line.trim_start().starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').map(|c| c.trim()).collect();
            if cols.len() < 2 {
                continue;
            }
            // Skip common header row on line 0/1.
            if line_idx <= 1 {
                let c0 = cols[0].to_ascii_lowercase();
                let c1 = cols[1].to_ascii_lowercase();
                if (c0 == "kanji" || c0 == "front" || c0 == "word")
                    && (c1 == "hiragana" || c1 == "reading" || c1 == "meaning" || c1 == "back")
                {
                    continue;
                }
            }

            let kanji = cols[0];
            let (hiragana, meaning, romaji, hanviet, example_jp, example_vi, level) =
                if cols.len() == 2 {
                    (cols[0], cols[1], "", "", "", "", "Của tôi")
                } else if cols.len() >= 7 {
                    // Matches KotoJP export_anki_tsv layout:
                    // Kanji | Hiragana | Romaji | HanViet | MeaningVi | ExampleJp | ExampleVi | Tags
                    let tags = cols.get(7).copied().unwrap_or("");
                    let lvl = if tags.contains("JLPT_N5") {
                        "N5"
                    } else if tags.contains("JLPT_N4") {
                        "N4"
                    } else if tags.contains("JLPT_N3") {
                        "N3"
                    } else if tags.contains("JLPT_N2") {
                        "N2"
                    } else if tags.contains("JLPT_N1") {
                        "N1"
                    } else {
                        "Của tôi"
                    };
                    (cols[1], cols[4], cols[2], cols[3], cols[5], cols[6], lvl)
                } else {
                    (
                        cols[1],
                        cols.get(2).copied().unwrap_or(""),
                        cols.get(3).copied().unwrap_or(""),
                        cols.get(4).copied().unwrap_or(""),
                        cols.get(5).copied().unwrap_or(""),
                        "",
                        "Của tôi",
                    )
                };

            if kanji.is_empty() || meaning.is_empty() {
                continue;
            }
            parsed_rows += 1;
            let key = (kanji.to_string(), hiragana.to_string());
            if existing.contains(&key) {
                continue;
            }
            existing.insert(key);

            let id = format!(
                "anki_{}_{}_{:x}",
                now_m,
                inserted_rows,
                rand::random::<u32>()
            );
            tx.execute(
                "INSERT OR REPLACE INTO custom_vocab
                 (id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi, note, updated_at, deleted)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, '', ?7, ?8, ?9, 'Nhập từ Anki', ?10, 0)",
                params![
                    id, kanji, hiragana, romaji, hanviet, meaning, level, example_jp, example_vi,
                    now_m
                ],
            )?;
            self.upsert_custom_into_vocab(
                &tx,
                &id,
                kanji,
                hiragana,
                romaji,
                hanviet,
                meaning,
                "",
                level,
                example_jp,
                example_vi,
                "Nhập từ Anki",
            )?;
            inserted_rows += 1;
        }
        tx.commit()?;

        Ok(BackupImportResult {
            cards_merged: parsed_rows,
            cards_updated: inserted_rows,
            logs_added: 0,
            settings_updated: 0,
        })
    }
}

fn sanitize_tsv_field(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = false;
    for ch in input.trim().chars() {
        if matches!(ch, '\t' | '\n' | '\r' | '\u{000B}' | '\u{000C}') {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = ch == ' ';
        }
    }
    out.trim().to_string()
}

fn sanitize_anki_tag(input: &str) -> String {
    input
        .trim()
        .chars()
        .map(|c| if c.is_whitespace() { '_' } else { c })
        .collect()
}
