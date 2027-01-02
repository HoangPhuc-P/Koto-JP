mod kanji_mine;
mod lookup;

use super::{BulkImportGuard, Database};
use crate::error::KotoJpError;
use crate::japanese::{
    is_kanji_char, katakana_to_hiragana, normalize_romaji, strip_vietnamese_diacritics,
};
use crate::sync;
use rusqlite::params;
use serde::Deserialize;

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

pub(super) const DICT_SELECT_COLS: &str = "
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
}
