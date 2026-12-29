use super::{
    escape_like, map_dict_row, map_vocab_row, next_prefix_bound, normalize_jlpt_filter,
    now_unix_ms, BulkImportGuard, Database,
};
use crate::deinflect;
use crate::error::KotoJpError;
use crate::japanese::{
    is_kanji_char, katakana_to_hiragana, normalize_romaji, strip_vietnamese_diacritics,
};
use crate::models::{DeinflectionMatch, DictEntry, KanjiInfo, QuickLookupResult, VocabEntry};
use crate::romaji;
use crate::sync;
use rusqlite::{params, OptionalExtension, Transaction};
use serde::Deserialize;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDictEntry {
    id: String,
    #[serde(default)]
    kanji: String,
    #[serde(default)]
    hiragana: String,
    #[serde(default)]
    romaji: String,
    #[serde(default)]
    hanviet: String,
    #[serde(default)]
    meaning_vi: String,
    #[serde(default)]
    meaning_en: String,
    #[serde(default)]
    word_type: String,
    #[serde(default)]
    pos_tags: String,
    #[serde(default)]
    level: String,
    #[serde(default = "default_pitch")]
    pitch_accent: i32,
    #[serde(default)]
    gairaigo_origin: String,
    #[serde(default)]
    example_jp: String,
    #[serde(default)]
    example_vi: String,
    #[serde(default)]
    freq_rank: i32,
    #[serde(default)]
    vocab_id: Option<String>,
}

fn default_pitch() -> i32 {
    -1
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawKanjiEntry {
    ch: String,
    #[serde(default)]
    hanviet: String,
    #[serde(default)]
    on_readings: String,
    #[serde(default)]
    kun_readings: String,
    #[serde(default)]
    meaning_vi: String,
    #[serde(default)]
    meaning_en: String,
    #[serde(default)]
    radical: String,
    #[serde(default)]
    stroke_count: i32,
    #[serde(default)]
    jlpt: String,
    #[serde(default)]
    grade: i32,
    #[serde(default)]
    stroke_paths: String,
}

pub(crate) fn extract_kanji_chars(text: &str) -> String {
    text.chars()
        .filter(|c| is_kanji_char(*c))
        .map(|c| c.to_string())
        .collect::<Vec<_>>()
        .join(" ")
}

const DICT_SELECT_COLS: &str = "
    d.id, d.kanji, d.hiragana, d.romaji, d.hanviet,
    d.meaning_vi, d.meaning_en, d.word_type, d.pos_tags,
    d.level, d.pitch_accent, d.gairaigo_origin,
    d.example_jp, d.example_vi, d.vocab_id, d.freq_rank,
    CASE WHEN d.vocab_id IS NOT NULL OR EXISTS(SELECT 1 FROM vocab v WHERE v.id = d.id) THEN 1 ELSE 0 END AS in_srs
";

impl Database {
    pub fn dict_count(&self) -> Result<i32, KotoJpError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM dict_entries", [], |r| r.get(0))?)
    }

    pub fn kanji_count(&self) -> Result<i32, KotoJpError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM kanji_entries", [], |r| r.get(0))?)
    }

    pub fn custom_vocab_count(&self) -> Result<i32, KotoJpError> {
        Ok(self
            .conn
            .query_row("SELECT COUNT(*) FROM vocab WHERE lesson = 0", [], |r| {
                r.get(0)
            })?)
    }

    pub fn import_dictionary_pack_gzip(&self, gz_bytes: &[u8]) -> Result<i32, KotoJpError> {
        let json_str = sync::gunzip_utf8(gz_bytes)?;
        let items: Vec<RawDictEntry> = serde_json::from_str(&json_str)?;

        let _bulk_guard = BulkImportGuard::new(&self.conn);
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM dict_entries", [])?;
        tx.execute("DELETE FROM dict_fts", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO dict_entries (
                    id, kanji, hiragana, hiragana_folded, romaji, romaji_norm,
                    hanviet, hanviet_norm, meaning_vi, meaning_vi_norm,
                    meaning_en, meaning_en_norm, word_type, pos_tags, level,
                    pitch_accent, gairaigo_origin, gairaigo_norm,
                    example_jp, example_vi, freq_rank, vocab_id
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6,
                    ?7, ?8, ?9, ?10,
                    ?11, ?12, ?13, ?14, ?15,
                    ?16, ?17, ?18,
                    ?19, ?20, ?21, ?22
                 )",
            )?;
            let mut fts_stmt = tx.prepare(
                "INSERT INTO dict_fts (
                    id, kanji, kanji_chars, hiragana_folded, romaji_norm, hanviet_norm,
                    meaning_vi_norm, meaning_en_norm, gairaigo_norm
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?;

            for it in &items {
                let h_fold = katakana_to_hiragana(&it.hiragana);
                let r_norm = normalize_romaji(&it.romaji);
                let hv_norm = strip_vietnamese_diacritics(&it.hanviet);
                let mvi_norm = strip_vietnamese_diacritics(&it.meaning_vi);
                let men_norm = it.meaning_en.to_ascii_lowercase();
                let g_norm = strip_vietnamese_diacritics(&it.gairaigo_origin);
                let k_chars = extract_kanji_chars(&it.kanji);
                stmt.execute(params![
                    it.id,
                    it.kanji,
                    it.hiragana,
                    h_fold,
                    it.romaji,
                    r_norm,
                    it.hanviet,
                    hv_norm,
                    it.meaning_vi,
                    mvi_norm,
                    it.meaning_en,
                    men_norm,
                    it.word_type,
                    it.pos_tags,
                    it.level,
                    it.pitch_accent,
                    it.gairaigo_origin,
                    g_norm,
                    it.example_jp,
                    it.example_vi,
                    it.freq_rank,
                    it.vocab_id,
                ])?;
                fts_stmt.execute(params![
                    it.id,
                    it.kanji,
                    k_chars,
                    h_fold,
                    format!("{} {}", it.romaji.to_ascii_lowercase(), r_norm),
                    hv_norm,
                    mvi_norm,
                    men_norm,
                    g_norm,
                ])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

    pub fn import_kanji_pack_gzip(&self, gz_bytes: &[u8]) -> Result<i32, KotoJpError> {
        let json_str = sync::gunzip_utf8(gz_bytes)?;
        let items: Vec<RawKanjiEntry> = serde_json::from_str(&json_str)?;

        let _bulk_guard = BulkImportGuard::new(&self.conn);
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM kanji_entries", [])?;
        {
            let mut stmt = tx.prepare(
                "INSERT OR REPLACE INTO kanji_entries (
                    ch, hanviet, hanviet_norm, on_readings, kun_readings,
                    meaning_vi, meaning_en, radical, stroke_count, jlpt, grade, stroke_paths
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            )?;
            for k in &items {
                stmt.execute(params![
                    k.ch,
                    k.hanviet,
                    strip_vietnamese_diacritics(&k.hanviet),
                    k.on_readings,
                    k.kun_readings,
                    k.meaning_vi,
                    k.meaning_en,
                    k.radical,
                    k.stroke_count,
                    k.jlpt,
                    k.grade,
                    k.stroke_paths,
                ])?;
            }
        }
        tx.commit()?;
        Ok(items.len() as i32)
    }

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

    pub fn lookup_kanji_breakdown(&self, text: &str) -> Result<Vec<KanjiInfo>, KotoJpError> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        let mut stmt = self.conn.prepare(
            "SELECT ch, hanviet, on_readings, kun_readings, meaning_vi, meaning_en, radical, stroke_count, jlpt, grade, stroke_paths
             FROM kanji_entries WHERE ch = ?1",
        )?;
        for ch in text.chars() {
            if !is_kanji_char(ch) || ch == '々' {
                continue;
            }
            let s = ch.to_string();
            if !seen.insert(s.clone()) {
                continue;
            }
            if let Some(info) = stmt
                .query_row(params![s], |r| {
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
                })
                .optional()?
            {
                out.push(info);
            }
        }
        Ok(out)
    }

    pub fn find_kanji_compounds(
        &self,
        kanji_ch: &str,
        limit: i32,
    ) -> Result<Vec<DictEntry>, KotoJpError> {
        let ch = kanji_ch.trim();
        if ch.is_empty() {
            return Ok(Vec::new());
        }
        let max_rows = limit.clamp(1, 50);
        // Prefer FTS5 kanji_chars match for instant indexed compound lookup
        if ch.chars().count() == 1 && ch.chars().all(is_kanji_char) {
            let fts_sql = format!(
                "SELECT {DICT_SELECT_COLS}
                 FROM dict_fts f
                 JOIN dict_entries d ON d.id = f.id
                 WHERE dict_fts MATCH ?1
                 ORDER BY d.freq_rank ASC
                 LIMIT ?2"
            );
            let q = format!("kanji_chars:{ch}");
            if let Ok(mut stmt) = self.conn.prepare(&fts_sql) {
                if let Ok(rows) = stmt.query_map(params![q, max_rows], map_dict_row) {
                    let out: Vec<DictEntry> = rows.flatten().collect();
                    if !out.is_empty() {
                        return Ok(out);
                    }
                }
            }
        }
        let like = format!("%{}%", escape_like(ch));
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {DICT_SELECT_COLS}
             FROM dict_entries d
             WHERE d.kanji LIKE ?1 ESCAPE '\\'
             ORDER BY d.freq_rank ASC
             LIMIT ?2"
        ))?;
        let rows = stmt.query_map(params![like, max_rows], map_dict_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn mine_dict_entry_to_srs(&self, dict_id: &str) -> Result<VocabEntry, KotoJpError> {
        let entry =
            self.get_dict_entry_by_id(dict_id)?
                .ok_or_else(|| KotoJpError::InvalidInput {
                    msg: "Không tìm thấy mục từ điển để thêm vào SRS.".into(),
                })?;

        let target_id = entry.vocab_id.clone().unwrap_or_else(|| entry.id.clone());
        if let Some(existing) = self.get_vocab_by_id(&target_id)? {
            return Ok(existing);
        }

        let meaning = if !entry.meaning_vi.is_empty() {
            entry.meaning_vi.clone()
        } else {
            entry.meaning_en.clone()
        };
        let now_m = now_unix_ms();
        let tx = self.conn.unchecked_transaction()?;
        tx.execute(
            "INSERT OR REPLACE INTO custom_vocab
             (id, kanji, hiragana, romaji, hanviet, meaning, word_type, level, example_jp, example_vi, note, updated_at, deleted)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, '', ?11, 0)",
            params![
                target_id,
                entry.kanji,
                entry.hiragana,
                entry.romaji,
                entry.hanviet,
                meaning,
                entry.word_type,
                if entry.level == "EXP" { "Của tôi" } else { &entry.level },
                entry.example_jp,
                entry.example_vi,
                now_m,
            ],
        )?;
        self.upsert_custom_into_vocab(
            &tx,
            &target_id,
            &entry.kanji,
            &entry.hiragana,
            &entry.romaji,
            &entry.hanviet,
            &meaning,
            &entry.word_type,
            if entry.level == "EXP" {
                "Của tôi"
            } else {
                &entry.level
            },
            &entry.example_jp,
            &entry.example_vi,
            "",
        )?;
        tx.commit()?;

        self.get_vocab_by_id(&target_id)?
            .ok_or_else(|| KotoJpError::Database {
                msg: "Không thể đọc lại từ vừa thêm.".into(),
            })
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn upsert_custom_into_vocab(
        &self,
        tx: &Transaction<'_>,
        id: &str,
        kanji: &str,
        hiragana: &str,
        romaji: &str,
        hanviet: &str,
        meaning: &str,
        word_type: &str,
        level: &str,
        example_jp: &str,
        example_vi: &str,
        note: &str,
    ) -> Result<(), KotoJpError> {
        let romaji_norm = normalize_romaji(romaji);
        let hanviet_norm = strip_vietnamese_diacritics(hanviet);
        let meaning_norm = strip_vietnamese_diacritics(meaning);
        let hira_folded = katakana_to_hiragana(hiragana);
        let ex_vi_norm = strip_vietnamese_diacritics(example_vi);

        tx.execute(
            "INSERT OR REPLACE INTO vocab
             (id, lesson, lesson_title, kanji, hiragana, romaji, romaji_norm, hanviet, hanviet_norm,
              meaning, meaning_norm, word_type, level, example_jp, example_romaji, example_vi, note)
             VALUES (?1, 0, 'Từ của tôi (Mined)', ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, '', ?13, ?14)",
            params![
                id, kanji, hiragana, romaji, romaji_norm, hanviet, hanviet_norm,
                meaning, meaning_norm, word_type, level, example_jp, example_vi, note
            ],
        )?;
        tx.execute("DELETE FROM vocab_fts WHERE id = ?1", params![id])?;
        tx.execute(
            "INSERT INTO vocab_fts (id, kanji, hiragana, romaji_norm, hanviet_norm, meaning_norm, example_jp, note)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                id,
                kanji,
                hira_folded,
                format!("{} {}", romaji, romaji_norm),
                hanviet_norm,
                format!("{} {}", meaning_norm, ex_vi_norm),
                example_jp,
                strip_vietnamese_diacritics(note),
            ],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO srs_cards
             (vocab_id, state, stability, difficulty, elapsed_days, scheduled_days, reps, lapses, due_at, last_review, is_favorite, is_mastered, updated_at, favorite_updated_at)
             VALUES (?1, 0, 0.0, 0.0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)",
            params![id],
        )?;
        Ok(())
    }

    pub fn get_custom_vocab_cards(&self, limit: i32) -> Result<Vec<VocabEntry>, KotoJpError> {
        let mut stmt = self.conn.prepare(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE v.lesson = 0
             ORDER BY COALESCE(s.due_at, 0) ASC, v.id ASC
             LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit.clamp(1, 500)], map_vocab_row)?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn get_user_note(&self, vocab_id: &str) -> Result<String, KotoJpError> {
        let note = self
            .conn
            .query_row(
                "SELECT note FROM user_notes WHERE vocab_id = ?1",
                params![vocab_id],
                |r| r.get::<_, String>(0),
            )
            .optional()?
            .unwrap_or_default();
        Ok(note)
    }

    pub fn set_user_note(&self, vocab_id: &str, note: &str) -> Result<(), KotoJpError> {
        let now_m = now_unix_ms();
        self.conn.execute(
            "INSERT INTO user_notes (vocab_id, note, updated_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(vocab_id) DO UPDATE SET note = excluded.note, updated_at = excluded.updated_at",
            params![vocab_id, note.trim(), now_m],
        )?;
        Ok(())
    }

    pub fn record_search_history(&self, query: &str) -> Result<(), KotoJpError> {
        let clean = query.trim();
        if clean.is_empty() || clean.chars().count() > 64 {
            return Ok(());
        }
        let now_m = now_unix_ms();
        self.conn.execute(
            "INSERT INTO search_history (query, searched_at) VALUES (?1, ?2)
             ON CONFLICT(query) DO UPDATE SET searched_at = excluded.searched_at",
            params![clean, now_m],
        )?;
        self.conn.execute(
            "DELETE FROM search_history WHERE query NOT IN (
                SELECT query FROM search_history ORDER BY searched_at DESC LIMIT 50
             )",
            [],
        )?;
        Ok(())
    }

    pub fn get_search_history(&self, limit: i32) -> Result<Vec<String>, KotoJpError> {
        let mut stmt = self
            .conn
            .prepare("SELECT query FROM search_history ORDER BY searched_at DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit.clamp(1, 50)], |r| r.get(0))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn clear_search_history(&self) -> Result<(), KotoJpError> {
        self.conn.execute("DELETE FROM search_history", [])?;
        Ok(())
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
