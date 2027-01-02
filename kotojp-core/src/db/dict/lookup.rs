use super::DICT_SELECT_COLS;
use crate::db::{escape_like, map_dict_row, next_prefix_bound, normalize_jlpt_filter, Database};
use crate::deinflect;
use crate::error::KotoJpError;
use crate::japanese::{
    is_kanji_char, katakana_to_hiragana, normalize_romaji, strip_vietnamese_diacritics,
};
use crate::models::{DeinflectionMatch, DictEntry, QuickLookupResult};
use crate::romaji;
use rusqlite::{params, OptionalExtension};
use std::collections::{HashMap, HashSet};

impl Database {
    /// Unified fast lookup across curated N5–N1, extended N5–N1 JMdict-VI, and user mined words.
    /// `source_filter`: 0=All, 1=Curriculum N5–N1, 2=Extended N5–N1, 3=My Mined Words.
    pub fn quick_lookup(
        &self,
        query: &str,
        source_filter: i32,
        limit: i32,
        offset: i32,
    ) -> Result<QuickLookupResult, KotoJpError> {
        self.quick_lookup_filtered(query, source_filter, -1, limit, offset)
    }

    /// Fast indexed lookup with optional `lesson_filter` (`> 0` filters directly to that lesson).
    /// Strategy:
    ///   1. Indexed exact & B-tree prefix range seek on `kanji`, `hiragana_folded`, `romaji_norm`.
    ///   2. Indexed exact lookup on deinflected verb/adjective base forms.
    ///   3. FTS5 `dict_fts MATCH` with BM25 ranking (covers Vietnamese, English, Hán Việt, Gairaigo, kanji chars).
    ///   4. Bounded substring fallback ONLY when fewer than `limit` results were found.
    pub fn quick_lookup_filtered(
        &self,
        query: &str,
        source_filter: i32,
        lesson_filter: i32,
        limit: i32,
        offset: i32,
    ) -> Result<QuickLookupResult, KotoJpError> {
        self.quick_lookup_with_level(query, source_filter, lesson_filter, "", limit, offset)
    }

    pub fn quick_lookup_with_level(
        &self,
        query: &str,
        source_filter: i32,
        lesson_filter: i32,
        jlpt_level: &str,
        limit: i32,
        offset: i32,
    ) -> Result<QuickLookupResult, KotoJpError> {
        let q = query.trim();
        let max_rows = limit.clamp(1, 200);
        let skip = offset.max(0);
        let fetch_limit = if skip == 0 {
            max_rows
        } else {
            skip.saturating_add(max_rows).min(1000)
        };
        let level_opt = normalize_jlpt_filter(jlpt_level);

        if source_filter == 3 {
            let entries = self.query_mined_as_dict(q, level_opt, max_rows, skip)?;
            return Ok(QuickLookupResult {
                query: q.to_string(),
                deinflections: Vec::new(),
                entries,
            });
        }

        let mut source_sql = if lesson_filter > 0 {
            format!(
                " AND d.vocab_id IN (SELECT id FROM vocab WHERE lesson = {}) ",
                lesson_filter
            )
        } else {
            match source_filter {
                1 => " AND d.vocab_id IS NOT NULL ".to_string(),
                2 => " AND d.vocab_id IS NULL ".to_string(),
                _ => String::new(),
            }
        };
        if let Some(lvl) = level_opt {
            source_sql.push_str(&format!(" AND d.level = '{lvl}' "));
        }

        if q.is_empty() {
            let sql = format!(
                "SELECT {DICT_SELECT_COLS}
                 FROM dict_entries d
                 WHERE 1=1 {source_sql}
                 ORDER BY d.freq_rank ASC
                 LIMIT ?1 OFFSET ?2"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![max_rows, skip], map_dict_row)?;
            let mut entries = Vec::new();
            for r in rows {
                entries.push(r?);
            }
            return Ok(QuickLookupResult {
                query: String::new(),
                deinflections: Vec::new(),
                entries,
            });
        }

        let q_hira = katakana_to_hiragana(q);
        let q_norm = strip_vietnamese_diacritics(q);
        let q_romaji = normalize_romaji(&q_norm);
        let is_latin = romaji::is_latin_query(q);
        let romaji_hira = if is_latin {
            romaji::romaji_to_hiragana(q)
        } else {
            String::new()
        };

        let mut raw_deinf = deinflect::deinflect(&q_hira);
        if is_latin && !romaji_hira.is_empty() && romaji_hira != q_hira {
            raw_deinf.extend(deinflect::deinflect(&romaji_hira));
        }
        let mut seen_base = HashSet::new();
        let mut base_reasons: HashMap<String, String> = HashMap::new();
        let mut base_candidates = Vec::new();
        for c in raw_deinf {
            if seen_base.insert(c.base_form.clone()) {
                base_reasons.insert(c.base_form.clone(), c.reasons.join(" ← "));
                base_candidates.push(c.base_form);
            }
        }

        let mut seen_ids = HashSet::new();
        let mut results: Vec<DictEntry> = Vec::new();
        let mut matched_deinflections = Vec::new();

        // STEP 1: Indexed exact + B-tree prefix range seek on kanji, hiragana_folded, romaji_norm
        let k_hi = next_prefix_bound(q).unwrap_or_else(|| format!("{}\u{10FFFF}", q));
        let h_hi = next_prefix_bound(&q_hira).unwrap_or_else(|| format!("{}\u{10FFFF}", q_hira));
        let r_q = if q_romaji.is_empty() {
            q_norm.as_str()
        } else {
            q_romaji.as_str()
        };
        let r_hi = next_prefix_bound(r_q).unwrap_or_else(|| format!("{}\u{10FFFF}", r_q));
        let rh_q = if romaji_hira.is_empty() {
            q_hira.as_str()
        } else {
            romaji_hira.as_str()
        };
        let rh_hi = next_prefix_bound(rh_q).unwrap_or_else(|| format!("{}\u{10FFFF}", rh_q));

        let prefix_sql = format!(
            "SELECT {DICT_SELECT_COLS}
             FROM dict_entries d
             WHERE (
                (d.kanji >= ?1 AND d.kanji < ?2)
                OR (d.hiragana_folded >= ?3 AND d.hiragana_folded < ?4)
                OR (d.hiragana_folded >= ?5 AND d.hiragana_folded < ?6)
                OR (d.romaji_norm >= ?7 AND d.romaji_norm < ?8)
             ) {source_sql}
             ORDER BY
                CASE
                  WHEN d.kanji = ?1 OR d.hiragana_folded = ?3 OR d.hiragana_folded = ?5 OR d.romaji_norm = ?7 THEN 0
                  WHEN d.vocab_id IS NOT NULL THEN 1
                  ELSE 2
                END ASC,
                d.freq_rank ASC
             LIMIT ?9"
        );
        {
            let mut stmt = self.conn.prepare(&prefix_sql)?;
            let rows = stmt.query_map(
                params![q, k_hi, q_hira, h_hi, rh_q, rh_hi, r_q, r_hi, fetch_limit],
                map_dict_row,
            )?;
            for r in rows {
                let e = r?;
                if seen_ids.insert(e.id.clone()) {
                    results.push(e);
                }
            }
        }

        // STEP 2: Match deinflected dictionary base forms (indexed exact seek)
        if !base_candidates.is_empty() {
            let mut d_stmt = self.conn.prepare(&format!(
                "SELECT {DICT_SELECT_COLS}
                 FROM dict_entries d
                 WHERE (d.kanji = ?1 OR d.hiragana_folded = ?1) {source_sql}
                 ORDER BY d.freq_rank ASC
                 LIMIT 3"
            ))?;
            let mut deinf_hits = Vec::new();
            for base in &base_candidates {
                let rows = d_stmt.query_map(params![base], map_dict_row)?;
                for row in rows {
                    let r = row?;
                    let display_base = if r.kanji.is_empty() {
                        &r.hiragana
                    } else {
                        &r.kanji
                    };
                    if let Some(reason) = base_reasons.get(base) {
                        if matched_deinflections.len() < 4
                            && !matched_deinflections
                                .iter()
                                .any(|m: &DeinflectionMatch| m.base_form == *display_base)
                        {
                            matched_deinflections.push(DeinflectionMatch {
                                surface: q.to_string(),
                                base_form: display_base.clone(),
                                reason: reason.clone(),
                            });
                        }
                    }
                    if seen_ids.insert(r.id.clone()) {
                        deinf_hits.push(r);
                    }
                }
                if deinf_hits.len() >= 12 {
                    break;
                }
            }
            if !deinf_hits.is_empty() {
                let has_exact = results
                    .first()
                    .map(|e| {
                        let e_hira = katakana_to_hiragana(&e.hiragana);
                        let e_rom = normalize_romaji(&e.romaji);
                        e.kanji == q
                            || e_hira == q_hira
                            || (!q_romaji.is_empty() && e_rom == q_romaji)
                            || (!romaji_hira.is_empty() && e_hira == romaji_hira)
                    })
                    .unwrap_or(false);
                if has_exact {
                    results.extend(deinf_hits);
                } else {
                    deinf_hits.extend(results);
                    results = deinf_hits;
                }
                results.truncate(fetch_limit as usize);
            }
        }

        // STEP 3: Fast FTS5 `dict_fts MATCH` with BM25 + primary-meaning relevance ranking
        if (results.len() as i32) < fetch_limit {
            let fts_q = build_dict_fts_query(q, &q_hira, &q_norm, &q_romaji);
            if !fts_q.is_empty() {
                let pre_norm = format!("{}%", escape_like(&q_norm));
                let exact_semi = format!("{};%", escape_like(&q_norm));
                let exact_paren = format!("{} (%", escape_like(&q_norm));
                let fts_sql = format!(
                    "SELECT {DICT_SELECT_COLS}
                     FROM dict_fts f
                     JOIN dict_entries d ON d.id = f.id
                     WHERE dict_fts MATCH ?1 {source_sql}
                     ORDER BY
                        CASE
                          WHEN d.meaning_vi_norm = ?2 OR d.meaning_en_norm = ?2 THEN 0
                          WHEN d.meaning_vi_norm LIKE ?4 ESCAPE '\\'
                            OR d.meaning_vi_norm LIKE ?5 ESCAPE '\\'
                            OR d.meaning_en_norm LIKE ?4 ESCAPE '\\'
                            OR d.meaning_en_norm LIKE ?5 ESCAPE '\\' THEN 1
                          WHEN d.meaning_vi_norm LIKE ?3 ESCAPE '\\' OR d.meaning_en_norm LIKE ?3 ESCAPE '\\' THEN 2
                          WHEN d.vocab_id IS NOT NULL THEN 3
                          ELSE 4
                        END ASC,
                        CASE WHEN d.vocab_id IS NOT NULL THEN 0 ELSE 1 END ASC,
                        d.freq_rank ASC,
                        bm25(dict_fts, 0.0, 12.0, 9.0, 10.0, 8.0, 7.0, 8.0, 5.0, 4.0)
                     LIMIT ?6"
                );
                let mut stmt = self.conn.prepare(&fts_sql)?;
                let fts_hits: Vec<DictEntry> = match stmt.query_map(
                    params![
                        fts_q,
                        q_norm,
                        pre_norm,
                        exact_semi,
                        exact_paren,
                        fetch_limit
                    ],
                    map_dict_row,
                ) {
                    Ok(rows) => rows.collect::<Result<Vec<_>, _>>()?,
                    Err(_) => Vec::new(),
                };
                for r in fts_hits {
                    if seen_ids.insert(r.id.clone()) {
                        results.push(r);
                        if results.len() as i32 >= fetch_limit {
                            break;
                        }
                    }
                }
            }
        }

        // STEP 4: Bounded substring fallback ONLY when Steps 1-3 found nothing (or <5 hits for Japanese text)
        let need_substring_fallback = results.is_empty() || (!is_latin && results.len() < 5);
        if need_substring_fallback && q.chars().count() >= 2 {
            let need = (fetch_limit - results.len() as i32).max(1);
            let esc_raw = escape_like(q);
            let esc_hira = escape_like(&q_hira);
            let esc_norm = escape_like(&q_norm);
            let like_raw = format!("%{esc_raw}%");
            let like_hira = format!("%{esc_hira}%");
            let like_norm = format!("%{esc_norm}%");
            let fb_sql = format!(
                "SELECT {DICT_SELECT_COLS}
                 FROM dict_entries d
                 WHERE (
                    d.kanji LIKE ?1 ESCAPE '\\'
                    OR d.hiragana_folded LIKE ?2 ESCAPE '\\'
                    OR d.meaning_vi_norm LIKE ?3 ESCAPE '\\'
                 ) {source_sql}
                 ORDER BY CASE WHEN d.vocab_id IS NOT NULL THEN 0 ELSE 1 END ASC, d.freq_rank ASC
                 LIMIT ?4"
            );
            let mut stmt = self.conn.prepare(&fb_sql)?;
            let rows = stmt.query_map(
                params![like_raw, like_hira, like_norm, need * 2],
                map_dict_row,
            )?;
            for row in rows {
                let r = row?;
                if seen_ids.insert(r.id.clone()) {
                    results.push(r);
                    if results.len() as i32 >= fetch_limit {
                        break;
                    }
                }
            }
        }

        if skip > 0 {
            results = results
                .into_iter()
                .skip(skip as usize)
                .take(max_rows as usize)
                .collect();
        }

        Ok(QuickLookupResult {
            query: q.to_string(),
            deinflections: matched_deinflections,
            entries: results,
        })
    }

    fn query_mined_as_dict(
        &self,
        query: &str,
        level_filter: Option<&str>,
        limit: i32,
        offset: i32,
    ) -> Result<Vec<DictEntry>, KotoJpError> {
        let q = query.trim();
        let level_sql = match level_filter {
            Some(lvl) => format!(" AND level = '{lvl}' "),
            None => String::new(),
        };
        let mut out = Vec::new();
        if q.is_empty() {
            let sql = format!(
                "SELECT id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi
                 FROM vocab WHERE lesson = 0 {level_sql} ORDER BY id ASC LIMIT ?1 OFFSET ?2"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![limit, offset], |r| {
                let id: String = r.get(0)?;
                Ok(DictEntry {
                    vocab_id: Some(id.clone()),
                    id,
                    kanji: r.get(1)?,
                    hiragana: r.get(2)?,
                    romaji: r.get(3)?,
                    hanviet: r.get(4)?,
                    meaning_vi: r.get(5)?,
                    meaning_en: String::new(),
                    word_type: r.get(6)?,
                    pos_tags: String::new(),
                    level: r.get(7)?,
                    pitch_accent: -1,
                    gairaigo_origin: String::new(),
                    example_jp: r.get(8)?,
                    example_vi: r.get(9)?,
                    is_in_srs: true,
                    freq_rank: 0,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let like = format!("%{}%", escape_like(&strip_vietnamese_diacritics(q)));
            let like_raw = format!("%{}%", escape_like(q));
            let like_hira = format!("%{}%", escape_like(&katakana_to_hiragana(q)));
            let sql = format!(
                "SELECT id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi
                 FROM vocab
                 WHERE lesson = 0 {level_sql} AND (kanji LIKE ?1 ESCAPE '\\' OR hiragana LIKE ?1 ESCAPE '\\' OR hiragana LIKE ?3 ESCAPE '\\' OR romaji_norm LIKE ?2 ESCAPE '\\' OR meaning_norm LIKE ?2 ESCAPE '\\' OR hanviet_norm LIKE ?2 ESCAPE '\\')
                 ORDER BY id ASC LIMIT ?4 OFFSET ?5"
            );
            let mut stmt = self.conn.prepare(&sql)?;
            let rows = stmt.query_map(params![like_raw, like, like_hira, limit, offset], |r| {
                let id: String = r.get(0)?;
                Ok(DictEntry {
                    vocab_id: Some(id.clone()),
                    id,
                    kanji: r.get(1)?,
                    hiragana: r.get(2)?,
                    romaji: r.get(3)?,
                    hanviet: r.get(4)?,
                    meaning_vi: r.get(5)?,
                    meaning_en: String::new(),
                    word_type: r.get(6)?,
                    pos_tags: String::new(),
                    level: r.get(7)?,
                    pitch_accent: -1,
                    gairaigo_origin: String::new(),
                    example_jp: r.get(8)?,
                    example_vi: r.get(9)?,
                    is_in_srs: true,
                    freq_rank: 0,
                })
            })?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    pub fn get_dict_entry_by_id(&self, id: &str) -> Result<Option<DictEntry>, KotoJpError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {DICT_SELECT_COLS}
             FROM dict_entries d
             WHERE d.id = ?1 OR d.vocab_id = ?1
             LIMIT 1"
        ))?;
        Ok(stmt.query_row(params![id], map_dict_row).optional()?)
    }

    pub fn explain_query_plan_dict_prefix(&self, q: &str) -> Vec<String> {
        let hi = next_prefix_bound(q).unwrap_or_else(|| format!("{}\u{10FFFF}", q));
        let rh = romaji::romaji_to_hiragana(q);
        let rh_q = if rh.is_empty() { q } else { rh.as_str() };
        let rh_hi = next_prefix_bound(rh_q).unwrap_or_else(|| format!("{}\u{10FFFF}", rh_q));
        let mut out = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare(
            "EXPLAIN QUERY PLAN SELECT id FROM dict_entries WHERE (kanji >= ?1 AND kanji < ?2) OR (hiragana_folded >= ?1 AND hiragana_folded < ?2) OR (hiragana_folded >= ?3 AND hiragana_folded < ?4) OR (romaji_norm >= ?1 AND romaji_norm < ?2) LIMIT 20",
        ) {
            if let Ok(rows) = stmt.query_map(params![q, hi, rh_q, rh_hi], |r| r.get::<_, String>(3)) {
                for r in rows.flatten() {
                    out.push(r);
                }
            }
        }
        out
    }

    pub fn explain_query_plan_dict_fts(&self, q: &str) -> Vec<String> {
        let fts_q = build_dict_fts_query(q, q, q, q);
        let mut out = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare(
            "EXPLAIN QUERY PLAN SELECT d.id FROM dict_fts f JOIN dict_entries d ON d.id = f.id WHERE dict_fts MATCH ?1 LIMIT 20",
        ) {
            if let Ok(rows) = stmt.query_map(params![fts_q], |r| r.get::<_, String>(3)) {
                for r in rows.flatten() {
                    out.push(r);
                }
            }
        }
        out
    }
}

fn build_dict_fts_query(q_raw: &str, q_hira: &str, q_norm: &str, q_romaji: &str) -> String {
    let kanji_tokens: Vec<String> = q_raw
        .chars()
        .filter(|c| is_kanji_char(*c))
        .map(|c| format!("kanji_chars:{c}"))
        .collect();
    if !kanji_tokens.is_empty() {
        let mut all_terms = kanji_tokens;
        // Preserve ASCII search terms for mixed kanji+latin queries (e.g. "日本 visa").
        for word in q_norm.split_whitespace() {
            let ascii: String = word.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            if !ascii.is_empty() {
                all_terms.push(format!("{ascii}*"));
            }
        }
        return all_terms.join(" ");
    }

    let source = if q_hira != q_raw && !q_hira.is_empty() {
        q_hira
    } else {
        q_norm
    };
    let mut terms: Vec<String> = source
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
