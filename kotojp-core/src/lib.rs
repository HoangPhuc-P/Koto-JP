pub mod conjugate;
pub mod db;
pub mod deinflect;
pub mod error;
pub mod fsrs;
pub mod japanese;
pub mod kana;
pub mod models;
pub mod romaji;
pub mod sync;

use crate::db::Database;
use crate::error::KotoJpError;
use crate::models::{
    BackupImportResult, ConjugationRow, DailyStat, DashboardStats, DictEntry, GrammarEntry,
    KanaItem, KanjiInfo, LessonSummary, MaturityStats, QuickLookupResult, QuizQuestion,
    ReviewRating, RubySegment, SchedulePreview, SrsCardRecord, VocabEntry,
};
use std::sync::{Arc, Mutex};

uniffi::setup_scaffolding!();

/// Single canonical dataset version shared by Windows, macOS, Android, and iOS.
pub const VOCAB_DATASET_VERSION: &str = "2026-12-27-v4.1.0-n5-n1-themed-gz";
/// Offline extended Vietnamese dictionary + Jōyō KanjiVG pack version.
pub const DICT_PACK_VERSION: &str = "2026-12-27-jmdict-vi-23k-kvg-v41";
/// Offline Vietnamese JLPT N5–N1 grammar pack version.
pub const GRAMMAR_PACK_VERSION: &str = "2026-12-27-grammar-vi-150-v41";

#[uniffi::export]
pub fn vocab_dataset_version() -> String {
    VOCAB_DATASET_VERSION.to_string()
}

#[uniffi::export]
pub fn dict_pack_version() -> String {
    DICT_PACK_VERSION.to_string()
}

#[uniffi::export]
pub fn grammar_pack_version() -> String {
    GRAMMAR_PACK_VERSION.to_string()
}

#[uniffi::export]
pub fn parse_furigana(surface: String, reading: String) -> Vec<RubySegment> {
    japanese::parse_furigana(&surface, &reading)
}

#[uniffi::export]
pub fn romaji_to_kana(input: String) -> String {
    romaji::romaji_to_hiragana(&input)
}

#[uniffi::export]
pub fn conjugate_word(surface: String, reading: String, pos_tags: String) -> Vec<ConjugationRow> {
    conjugate::conjugate_word(&surface, &reading, &pos_tags)
}

#[uniffi::export]
pub fn list_kana_chart(script: String) -> Vec<KanaItem> {
    kana::list_kana_chart(&script)
}

#[uniffi::export]
pub fn encrypt_sync_payload(json: String, key_b64: String) -> Result<Vec<u8>, KotoJpError> {
    let key = sync::decode_sync_key(&key_b64)?;
    sync::encrypt_sync_payload(&json, &key)
}

#[uniffi::export]
pub fn decrypt_sync_payload(blob: Vec<u8>, key_b64: String) -> Result<String, KotoJpError> {
    let key = sync::decode_sync_key(&key_b64)?;
    sync::decrypt_sync_payload(&blob, &key)
}

#[derive(uniffi::Object)]
pub struct KotoJpCore {
    db: Arc<Mutex<Database>>,
}

#[uniffi::export]
impl KotoJpCore {
    #[uniffi::constructor]
    pub fn open(db_path: String) -> Result<Self, KotoJpError> {
        let db = Database::open(&db_path)?;
        Ok(Self {
            db: Arc::new(Mutex::new(db)),
        })
    }

    pub fn import_vocab_json_gzip(&self, gz_bytes: Vec<u8>) -> Result<i32, KotoJpError> {
        self.db_lock()?.import_vocab_json_gzip(&gz_bytes)
    }

    pub fn import_vocab_json(&self, json_str: String) -> Result<i32, KotoJpError> {
        self.db_lock()?.import_vocab_json(&json_str)
    }

    pub fn import_legacy_progress_json(&self, json_str: String) -> Result<i32, KotoJpError> {
        self.db_lock()?.import_legacy_progress_json(&json_str)
    }

    pub fn vocab_count(&self) -> Result<i32, KotoJpError> {
        self.db_lock()?.vocab_count()
    }

    pub fn search_vocab(
        &self,
        query: String,
        lesson_filter: i32,
        status_filter: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?
            .search_vocab(&query, lesson_filter, status_filter, limit)
    }

    pub fn toggle_favorite(&self, vocab_id: String) -> Result<bool, KotoJpError> {
        self.db_lock()?.toggle_favorite(&vocab_id)
    }

    pub fn toggle_mastered(&self, vocab_id: String) -> Result<bool, KotoJpError> {
        self.db_lock()?.toggle_mastered(&vocab_id)
    }

    pub fn preview_card_schedule(&self, vocab_id: String) -> Result<SchedulePreview, KotoJpError> {
        self.db_lock()?.preview_card_schedule(&vocab_id, None)
    }

    pub fn submit_review(
        &self,
        vocab_id: String,
        rating: ReviewRating,
        duration_ms: i64,
    ) -> Result<SrsCardRecord, KotoJpError> {
        self.db_lock()?
            .submit_review(&vocab_id, rating, duration_ms, None)
    }

    pub fn submit_quiz_answer(
        &self,
        vocab_id: String,
        is_correct: bool,
        duration_ms: i64,
    ) -> Result<SrsCardRecord, KotoJpError> {
        self.db_lock()?
            .submit_quiz_answer(&vocab_id, is_correct, duration_ms, None)
    }

    pub fn can_undo_review(&self) -> bool {
        self.db_lock()
            .map(|db| db.can_undo_review())
            .unwrap_or(false)
    }

    pub fn clear_review_undo(&self) -> Result<(), KotoJpError> {
        self.db_lock()?.clear_review_undo();
        Ok(())
    }

    pub fn undo_last_review(&self) -> Result<Option<String>, KotoJpError> {
        self.db_lock()?.undo_last_review()
    }

    pub fn get_due_cards(
        &self,
        lesson_filter: i32,
        new_limit: i32,
        total_limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?
            .get_due_cards(lesson_filter, new_limit, total_limit, None)
    }

    pub fn get_due_cards_by_level(
        &self,
        jlpt_level: String,
        lesson_filter: i32,
        new_limit: i32,
        total_limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?.get_due_cards_by_level(
            &jlpt_level,
            lesson_filter,
            new_limit,
            total_limit,
            None,
        )
    }

    pub fn get_lesson_practice_cards(
        &self,
        lesson: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?
            .get_lesson_practice_cards(lesson, limit, None)
    }

    pub fn get_lesson_summaries(&self) -> Result<Vec<LessonSummary>, KotoJpError> {
        self.db_lock()?.get_lesson_summaries(None)
    }

    pub fn get_leech_words(&self, limit: i32) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?.get_leech_words(limit)
    }

    pub fn get_dashboard_stats(&self) -> Result<DashboardStats, KotoJpError> {
        self.db_lock()?.get_dashboard_stats(None)
    }

    pub fn generate_quiz(
        &self,
        lesson_filter: i32,
        mode: String,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.db_lock()?.generate_quiz(lesson_filter, &mode, count)
    }

    pub fn generate_quiz_by_level(
        &self,
        jlpt_level: String,
        lesson_filter: i32,
        mode: String,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.db_lock()?
            .generate_quiz_by_level(&jlpt_level, lesson_filter, &mode, count)
    }

    pub fn get_setting(&self, key: String) -> Result<Option<String>, KotoJpError> {
        self.db_lock()?.get_setting(&key)
    }

    pub fn set_setting(&self, key: String, value: String) -> Result<(), KotoJpError> {
        self.db_lock()?.set_setting(&key, &value)
    }

    pub fn export_backup_json(&self) -> Result<String, KotoJpError> {
        self.db_lock()?.export_backup_json()
    }

    pub fn import_backup_json(&self, json_str: String) -> Result<BackupImportResult, KotoJpError> {
        self.db_lock()?.import_backup_json(&json_str)
    }

    pub fn import_dictionary_pack_gzip(&self, gz_bytes: Vec<u8>) -> Result<i32, KotoJpError> {
        self.db_lock()?.import_dictionary_pack_gzip(&gz_bytes)
    }

    pub fn import_kanji_pack_gzip(&self, gz_bytes: Vec<u8>) -> Result<i32, KotoJpError> {
        self.db_lock()?.import_kanji_pack_gzip(&gz_bytes)
    }

    pub fn import_grammar_pack_gzip(&self, gz_bytes: Vec<u8>) -> Result<i32, KotoJpError> {
        self.db_lock()?.import_grammar_pack_gzip(&gz_bytes)
    }

    pub fn grammar_count(&self) -> Result<i32, KotoJpError> {
        self.db_lock()?.grammar_count()
    }

    pub fn search_grammar(
        &self,
        query: String,
        level_filter: String,
        limit: i32,
    ) -> Result<Vec<GrammarEntry>, KotoJpError> {
        self.db_lock()?.search_grammar(&query, &level_filter, limit)
    }

    pub fn toggle_grammar_mastered(&self, grammar_id: String) -> Result<bool, KotoJpError> {
        self.db_lock()?.toggle_grammar_mastered(&grammar_id)
    }

    pub fn list_mastered_grammar_ids(&self) -> Result<Vec<String>, KotoJpError> {
        self.db_lock()?.list_mastered_grammar_ids()
    }

    pub fn generate_grammar_quiz(
        &self,
        jlpt_level: String,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.db_lock()?.generate_grammar_quiz(&jlpt_level, count)
    }

    pub fn dict_count(&self) -> Result<i32, KotoJpError> {
        self.db_lock()?.dict_count()
    }

    pub fn kanji_count(&self) -> Result<i32, KotoJpError> {
        self.db_lock()?.kanji_count()
    }

    pub fn custom_vocab_count(&self) -> Result<i32, KotoJpError> {
        self.db_lock()?.custom_vocab_count()
    }

    pub fn get_vocab_by_id(&self, vocab_id: String) -> Result<Option<VocabEntry>, KotoJpError> {
        self.db_lock()?.get_vocab_by_id(&vocab_id)
    }

    pub fn quick_lookup(
        &self,
        query: String,
        source_filter: i32,
        limit: i32,
        offset: i32,
    ) -> Result<QuickLookupResult, KotoJpError> {
        self.db_lock()?
            .quick_lookup(&query, source_filter, limit, offset)
    }

    pub fn quick_lookup_filtered(
        &self,
        query: String,
        source_filter: i32,
        lesson_filter: i32,
        limit: i32,
        offset: i32,
    ) -> Result<QuickLookupResult, KotoJpError> {
        self.db_lock()?
            .quick_lookup_filtered(&query, source_filter, lesson_filter, limit, offset)
    }

    pub fn quick_lookup_with_level(
        &self,
        query: String,
        source_filter: i32,
        lesson_filter: i32,
        jlpt_level: String,
        limit: i32,
        offset: i32,
    ) -> Result<QuickLookupResult, KotoJpError> {
        self.db_lock()?.quick_lookup_with_level(
            &query,
            source_filter,
            lesson_filter,
            &jlpt_level,
            limit,
            offset,
        )
    }

    pub fn get_dict_entry_by_id(&self, id: String) -> Result<Option<DictEntry>, KotoJpError> {
        self.db_lock()?.get_dict_entry_by_id(&id)
    }

    pub fn lookup_kanji_breakdown(&self, text: String) -> Result<Vec<KanjiInfo>, KotoJpError> {
        self.db_lock()?.lookup_kanji_breakdown(&text)
    }

    pub fn find_kanji_compounds(
        &self,
        kanji_ch: String,
        limit: i32,
    ) -> Result<Vec<DictEntry>, KotoJpError> {
        self.db_lock()?.find_kanji_compounds(&kanji_ch, limit)
    }

    pub fn mine_dict_entry_to_srs(&self, dict_id: String) -> Result<VocabEntry, KotoJpError> {
        self.db_lock()?.mine_dict_entry_to_srs(&dict_id)
    }

    pub fn get_custom_vocab_cards(&self, limit: i32) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.db_lock()?.get_custom_vocab_cards(limit)
    }

    pub fn get_user_note(&self, vocab_id: String) -> Result<String, KotoJpError> {
        self.db_lock()?.get_user_note(&vocab_id)
    }

    pub fn set_user_note(&self, vocab_id: String, note: String) -> Result<(), KotoJpError> {
        self.db_lock()?.set_user_note(&vocab_id, &note)
    }

    pub fn record_search_history(&self, query: String) -> Result<(), KotoJpError> {
        self.db_lock()?.record_search_history(&query)
    }

    pub fn get_search_history(&self, limit: i32) -> Result<Vec<String>, KotoJpError> {
        self.db_lock()?.get_search_history(limit)
    }

    pub fn clear_search_history(&self) -> Result<(), KotoJpError> {
        self.db_lock()?.clear_search_history()
    }

    pub fn get_review_forecast(&self, days: i32) -> Result<Vec<DailyStat>, KotoJpError> {
        self.db_lock()?.get_review_forecast(days)
    }

    pub fn get_card_maturity_stats(&self) -> Result<MaturityStats, KotoJpError> {
        self.db_lock()?.get_card_maturity_stats()
    }

    pub fn export_anki_tsv(
        &self,
        jlpt_level: String,
        lesson_filter: i32,
    ) -> Result<String, KotoJpError> {
        self.db_lock()?.export_anki_tsv(&jlpt_level, lesson_filter)
    }
}

impl KotoJpCore {
    fn db_lock(&self) -> Result<std::sync::MutexGuard<'_, Database>, KotoJpError> {
        self.db.lock().map_err(|_| KotoJpError::Database {
            msg: "Không thể truy cập dữ liệu học tập lúc này.".into(),
        })
    }
}
