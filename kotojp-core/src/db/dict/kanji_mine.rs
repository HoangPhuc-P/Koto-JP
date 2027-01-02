use super::DICT_SELECT_COLS;
use crate::db::{escape_like, map_dict_row, map_vocab_row, now_unix_ms, Database};
use crate::error::KotoJpError;
use crate::japanese::{
    is_kanji_char, katakana_to_hiragana, normalize_romaji, strip_vietnamese_diacritics,
};
use crate::models::{DictEntry, KanjiInfo, VocabEntry};
use rusqlite::{params, OptionalExtension, Transaction};
use std::collections::HashSet;

impl Database {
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
}
