pub mod conjugate;
pub mod db;
pub mod deinflect;
pub mod error;
pub mod fsrs;
pub mod japanese;
pub mod kana;
pub mod kanji_draw;
pub mod models;
pub mod romaji;
pub mod sync;

use crate::db::Database;
use crate::error::KotoJpError;
use crate::models::{
    BackupImportResult, CloudSyncOutcome, ConjugationRow, DailyPlanStatus, DailyStat,
    DashboardStats, DictEntry, ExamHistoryRecord, ExamQuestion, ExamResult, ExamSession,
    GrammarCardEntry, GrammarEntry, KanaItem, KanjiCardEntry, KanjiInfo, LessonSummary,
    LevelProgressSummary, MaturityStats, PlacementResult, QuickLookupResult, QuizQuestion,
    ReadingPassageDetail, ReadingPassageSummary, ReviewRating, RubySegment, SchedulePreview,
    SrsCardRecord, StrokeEvaluation, StrokePoint, VocabEntry,
};
use std::sync::{Arc, Mutex};

uniffi::setup_scaffolding!();

/// Single canonical dataset version shared by Windows, macOS, Android, and iOS.
pub const VOCAB_DATASET_VERSION: &str = "2027-01-01-v4.4.0-n5-n1-parity-gz";
/// Offline extended Vietnamese dictionary + Jōyō KanjiVG pack version.
pub const DICT_PACK_VERSION: &str = "2027-01-01-cleanroom-vi-23k-kvg-v44";
/// Offline Vietnamese JLPT N5–N1 grammar pack version.
pub const GRAMMAR_PACK_VERSION: &str = "2027-01-01-grammar-vi-450-v44";
/// Offline Vietnamese JLPT N5–N1 reading comprehension (Dokkai) pack version.
pub const READING_PACK_VERSION: &str = "2027-01-02-reading-vi-120-v46";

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
pub fn reading_pack_version() -> String {
    READING_PACK_VERSION.to_string()
}

#[uniffi::export]
pub fn third_party_licenses_text() -> String {
    format!(
        r#"KotoJP v{version} — Ghi nhận bản quyền & Giấy phép nguồn mở (Third-Party Licenses)

Phạm vi giấy phép:
- Mã nguồn KotoJP: Giấy phép MIT (`LICENSE`).
- Các gói dữ liệu ngoại tuyến (`data/*.json.gz`): Giấy phép CC-BY-SA 4.0 (`LICENSES/CC-BY-SA-4.0.txt`).
- Toàn văn các giấy phép bắt buộc được đính kèm trong thư mục `LICENSES/` (CC-BY-SA-4.0, OFL-1.1, Apache-2.0, MPL-2.0, BSD-3-Clause).

1. Thuật toán, Giao diện & Thư viện nền tảng
- FSRS v5 (Free Spaced Repetition Scheduler) — Giấy phép MIT.
- Be Vietnam Pro & Noto Sans JP — Giấy phép SIL Open Font License 1.1 (OFL-1.1).
- Lucide Icons — Giấy phép ISC.
- gpui & gpui-component — Giấy phép Apache-2.0.
- uniffi & dwrote — Giấy phép MPL-2.0.
- rodio — Giấy phép MIT OR Apache-2.0; hound (giải mã WAV) — Giấy phép Apache-2.0.
- rusqlite / SQLite3 FTS5 — Giấy phép MIT / Public Domain.
- ring — Giấy phép Apache-2.0 AND ISC; rustls & tokio — Giấy phép MIT OR Apache-2.0.
- ed25519-dalek — Giấy phép BSD-3-Clause.
- AndroidX CameraX & ZXing Core — Giấy phép Apache-2.0; net.i2p.crypto:eddsa — CC0.
- jna — Giấy phép LGPL-2.1 OR Apache-2.0.

2. Dữ liệu tiếng Nhật & Từ điển nguồn mở (CC-BY-SA 4.0 / 3.0 / CC BY 2.0 FR / MIT)
- JMdict & KANJIDIC2 (EDRDG — Electronic Dictionary Research and Development Group) — Giấy phép CC-BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/).
- KanjiVG (Ulrich Apel — Dữ liệu nét vẽ SVG chuẩn 109×109) — Giấy phép CC-BY-SA 3.0 (https://creativecommons.org/licenses/by-sa/3.0/).
- Kanjium (Dữ liệu trọng âm Pitch Accent) — Giấy phép CC-BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/).
- orme-jp — Giấy phép CC-BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/).
- Tatoeba (Kho câu ví dụ song ngữ) — Giấy phép CC BY 2.0 FR (https://creativecommons.org/licenses/by/2.0/fr/).
- elzup — Giấy phép MIT.
- meiiie/hoc-tieng-nhat (`neko_kanji`) — Giấy phép MIT.
- trungnt2910/KanjiDictVN (`kanjidic_vn`) — Giấy phép MIT.

3. Nội dung biên soạn gốc bởi KotoJP & Chỉnh sửa phái sinh (CC-BY-SA 4.0)
- Gói nghĩa & câu ví dụ tiếng Việt `kotojp-cleanroom` (`data/cleanroom_vi_overrides.json.gz`, 14.176 mục từ), 450 mẫu ngữ pháp và 120 bài đọc hiểu Dokkai (N5–N1) cùng toàn bộ gói tổng hợp `data/*.json.gz` được phát hành theo giấy phép CC-BY-SA 4.0 để tương thích ShareAlike với dữ liệu gốc.
- Các chỉnh sửa thực hiện (theo CC-BY-SA 4.0 §3(a)(1)(C)): lọc 23.000 mục từ phổ biến N5–N1, chuẩn hóa Unicode NFC, khử trùng lặp hoa/thường, ghép nghĩa tiếng Việt/ví dụ JP–VI/Hán Việt/Pitch Accent và nén gzip kèm sidecar SHA-256.
- Gói từ điển mặc định (23.000 mục từ) đạt độ phủ 100% nghĩa tiếng Việt và 100% câu ví dụ JP–VI hoàn toàn từ các nguồn giấy phép rõ ràng (chế độ `--strict-open-license` hiện là mặc định; không còn nguồn có điều khoản không rõ ràng)."#,
        version = env!("CARGO_PKG_VERSION")
    )
}

#[uniffi::export]
pub fn privacy_policy_vi_text() -> String {
    r#"Chính sách quyền riêng tư — KotoJP (100% Ngoại tuyến / Offline-First)

1. Không thu thập dữ liệu & Không theo dõi
- KotoJP KHÔNG thu thập dữ liệu phân tích (0 telemetry), KHÔNG chèn quảng cáo (0 ads) và KHÔNG yêu cầu đăng ký tài khoản hay lưu dữ liệu lên máy chủ trung gian.

2. Lưu trữ cục bộ trên thiết bị của bạn
- Toàn bộ từ vựng, tiến độ ôn tập FSRS (từ vựng & ngữ pháp), bài đọc hiểu, ghi chú cá nhân và lịch sử tra cứu chỉ được lưu trong cơ sở dữ liệu SQLite ngay trên thiết bị của bạn.

3. Phát âm giọng nói (TTS)
- KotoJP sử dụng bộ tổng hợp giọng nói (TTS) ngoại tuyến có sẵn trên hệ điều hành (Windows OneCore/SAPI, macOS `say`, Android/iOS TTS).
- Trên máy tính, tùy chọn giọng đọc neural VOICEVOX chỉ kết nối nội bộ tới máy chủ cục bộ `http://127.0.0.1:50021` chạy ngay trên máy của bạn — KHÔNG BAO GIỜ gửi văn bản học tập tới Google hay máy chủ bên ngoài.

4. Đồng bộ LAN QR nội bộ
- Khi bạn chủ động quét mã QR để đồng bộ giữa hai thiết bị trong cùng mạng Wi-Fi/LAN, dữ liệu được truyền trực tiếp qua kết nối mã hóa TLS kết hợp AES-256-GCM mà không đi qua máy chủ bên thứ ba.

5. Sao lưu & Đồng bộ 2 chiều qua thư mục Cloud (tùy chọn)
- Bạn có thể chọn lưu tệp sao lưu 2 chiều vào thư mục đồng bộ sẵn có của mình (Google Drive, OneDrive, iCloud Drive hoặc thư mục cục bộ).
- Tùy chọn mã hóa bằng mật khẩu (định dạng `.kotojp.enc`, AES-256-GCM) giúp bảo vệ hoàn toàn tệp sao lưu ngay cả khi lưu trên bộ nhớ đám mây."#
        .to_string()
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
pub fn check_typing_answer(
    user_input: String,
    expected_kanji: String,
    expected_hiragana: String,
) -> bool {
    japanese::check_typing_answer(&user_input, &expected_kanji, &expected_hiragana)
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
pub fn evaluate_kanji_stroke(
    expected_svg_path: String,
    user_points: Vec<StrokePoint>,
) -> StrokeEvaluation {
    kanji_draw::evaluate_kanji_stroke(&expected_svg_path, &user_points)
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
    read_db: Option<Arc<Mutex<Database>>>,
}

#[uniffi::export]
impl KotoJpCore {
    #[uniffi::constructor]
    pub fn open(db_path: String) -> Result<Self, KotoJpError> {
        let db = Database::open(&db_path)?;
        let read_db = if db_path == ":memory:" || db_path.trim().is_empty() {
            None
        } else {
            Some(Arc::new(Mutex::new(Database::open_read_only(&db_path)?)))
        };
        Ok(Self {
            db: Arc::new(Mutex::new(db)),
            read_db,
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
        self.read_lock()?.vocab_count()
    }

    pub fn search_vocab(
        &self,
        query: String,
        lesson_filter: i32,
        status_filter: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.read_lock()?
            .search_vocab(&query, lesson_filter, status_filter, limit)
    }

    pub fn toggle_favorite(&self, vocab_id: String) -> Result<bool, KotoJpError> {
        self.db_lock()?.toggle_favorite(&vocab_id)
    }

    pub fn toggle_mastered(&self, vocab_id: String) -> Result<bool, KotoJpError> {
        self.db_lock()?.toggle_mastered(&vocab_id)
    }

    pub fn preview_card_schedule(&self, vocab_id: String) -> Result<SchedulePreview, KotoJpError> {
        self.read_lock()?.preview_card_schedule(&vocab_id, None)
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
        self.read_lock()?
            .get_due_cards(lesson_filter, new_limit, total_limit, None)
    }

    pub fn get_due_cards_by_level(
        &self,
        jlpt_level: String,
        lesson_filter: i32,
        new_limit: i32,
        total_limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.read_lock()?.get_due_cards_by_level(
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
        self.read_lock()?
            .get_lesson_practice_cards(lesson, limit, None)
    }

    pub fn get_lesson_summaries(&self) -> Result<Vec<LessonSummary>, KotoJpError> {
        self.read_lock()?.get_lesson_summaries(None)
    }

    pub fn get_leech_words(&self, limit: i32) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.read_lock()?.get_leech_words(limit)
    }

    pub fn get_dashboard_stats(&self) -> Result<DashboardStats, KotoJpError> {
        self.read_lock()?.get_dashboard_stats(None)
    }

    pub fn get_daily_plan_status(&self) -> Result<DailyPlanStatus, KotoJpError> {
        self.read_lock()?.get_daily_plan_status_for_level("", None)
    }

    pub fn get_daily_plan_status_for_level(
        &self,
        jlpt_level: String,
    ) -> Result<DailyPlanStatus, KotoJpError> {
        self.read_lock()?
            .get_daily_plan_status_for_level(&jlpt_level, None)
    }

    pub fn get_level_progress_summary(
        &self,
        jlpt_level: String,
    ) -> Result<LevelProgressSummary, KotoJpError> {
        self.read_lock()?
            .get_level_progress_summary(&jlpt_level, None)
    }

    pub fn get_all_level_progress(&self) -> Result<Vec<LevelProgressSummary>, KotoJpError> {
        self.read_lock()?.get_all_level_progress(None)
    }

    pub fn generate_quiz(
        &self,
        lesson_filter: i32,
        mode: String,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.read_lock()?.generate_quiz(lesson_filter, &mode, count)
    }

    pub fn generate_quiz_by_level(
        &self,
        jlpt_level: String,
        lesson_filter: i32,
        mode: String,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.read_lock()?
            .generate_quiz_by_level(&jlpt_level, lesson_filter, &mode, count)
    }

    pub fn get_setting(&self, key: String) -> Result<Option<String>, KotoJpError> {
        self.read_lock()?.get_setting(&key)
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

    pub fn merge_cloud_backup_and_export(
        &self,
        existing_content: Option<String>,
        passphrase: Option<String>,
    ) -> Result<CloudSyncOutcome, KotoJpError> {
        self.db_lock()?
            .merge_cloud_backup_and_export(existing_content.as_deref(), passphrase.as_deref())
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
        self.read_lock()?.grammar_count()
    }

    pub fn search_grammar(
        &self,
        query: String,
        level_filter: String,
        limit: i32,
    ) -> Result<Vec<GrammarEntry>, KotoJpError> {
        self.read_lock()?
            .search_grammar(&query, &level_filter, limit)
    }

    pub fn toggle_grammar_mastered(&self, grammar_id: String) -> Result<bool, KotoJpError> {
        self.db_lock()?.toggle_grammar_mastered(&grammar_id)
    }

    pub fn list_mastered_grammar_ids(&self) -> Result<Vec<String>, KotoJpError> {
        self.read_lock()?.list_mastered_grammar_ids()
    }

    pub fn get_due_grammar_cards(
        &self,
        jlpt_level: String,
        new_limit: i32,
        total_limit: i32,
    ) -> Result<Vec<GrammarCardEntry>, KotoJpError> {
        self.read_lock()?
            .get_due_grammar_cards(&jlpt_level, new_limit, total_limit, None)
    }

    pub fn preview_grammar_schedule(
        &self,
        grammar_id: String,
    ) -> Result<SchedulePreview, KotoJpError> {
        self.read_lock()?
            .preview_grammar_schedule(&grammar_id, None)
    }

    pub fn submit_grammar_review(
        &self,
        grammar_id: String,
        rating: ReviewRating,
        duration_ms: i64,
    ) -> Result<SrsCardRecord, KotoJpError> {
        self.db_lock()?
            .submit_grammar_review(&grammar_id, rating, duration_ms, None)
    }

    pub fn grammar_due_count(&self, jlpt_level: String) -> Result<i32, KotoJpError> {
        self.read_lock()?.grammar_due_count(&jlpt_level, None)
    }

    pub fn generate_grammar_quiz(
        &self,
        jlpt_level: String,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.read_lock()?.generate_grammar_quiz(&jlpt_level, count)
    }

    pub fn generate_grammar_quiz_by_mode(
        &self,
        jlpt_level: String,
        mode: String,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.read_lock()?
            .generate_grammar_quiz_by_mode(&jlpt_level, &mode, count)
    }

    pub fn import_reading_pack_gzip(&self, gz_bytes: Vec<u8>) -> Result<i32, KotoJpError> {
        self.db_lock()?.import_reading_pack_gzip(&gz_bytes)
    }

    pub fn reading_count(&self) -> Result<i32, KotoJpError> {
        self.read_lock()?.reading_count()
    }

    pub fn list_reading_passages(
        &self,
        jlpt_level: String,
        limit: i32,
    ) -> Result<Vec<ReadingPassageSummary>, KotoJpError> {
        self.read_lock()?.list_reading_passages(&jlpt_level, limit)
    }

    pub fn get_reading_passage(
        &self,
        reading_id: String,
    ) -> Result<Option<ReadingPassageDetail>, KotoJpError> {
        self.read_lock()?.get_reading_passage(&reading_id)
    }

    pub fn submit_reading_result(
        &self,
        reading_id: String,
        score: i32,
        total: i32,
    ) -> Result<(), KotoJpError> {
        self.db_lock()?
            .submit_reading_result(&reading_id, score, total, None)
    }

    pub fn generate_jlpt_mock_exam(
        &self,
        jlpt_level: String,
        preset: String,
    ) -> Result<ExamSession, KotoJpError> {
        self.read_lock()?
            .generate_jlpt_mock_exam(&jlpt_level, &preset)
    }

    pub fn evaluate_jlpt_mock_exam(
        &self,
        level: String,
        questions: Vec<ExamQuestion>,
        selected_indices: Vec<i32>,
    ) -> ExamResult {
        let res = db::evaluate_jlpt_mock_exam(&level, &questions, &selected_indices);
        if !questions.is_empty() {
            let preset = if questions.len() >= 30 {
                "full"
            } else {
                "quick"
            };
            if let Ok(db) = self.db_lock() {
                let _ = db.record_exam_history(&res, preset, None);
            }
        }
        res
    }

    pub fn grade_jlpt_mock_exam(
        &self,
        level: String,
        preset: String,
        questions: Vec<ExamQuestion>,
        selected_indices: Vec<i32>,
    ) -> Result<ExamResult, KotoJpError> {
        self.db_lock()?
            .grade_jlpt_mock_exam(&level, &preset, &questions, &selected_indices, None)
    }

    pub fn get_exam_history(
        &self,
        jlpt_level: String,
        limit: i32,
    ) -> Result<Vec<ExamHistoryRecord>, KotoJpError> {
        self.read_lock()?.get_exam_history(&jlpt_level, limit)
    }

    pub fn get_due_kanji_cards(
        &self,
        jlpt_level: String,
        new_limit: i32,
        total_limit: i32,
    ) -> Result<Vec<KanjiCardEntry>, KotoJpError> {
        self.read_lock()?
            .get_due_kanji_cards(&jlpt_level, new_limit, total_limit, None)
    }

    pub fn submit_kanji_review(
        &self,
        kanji_char: String,
        rating: ReviewRating,
        stroke_score: i32,
        duration_ms: i64,
    ) -> Result<KanjiCardEntry, KotoJpError> {
        self.db_lock()?
            .submit_kanji_review(&kanji_char, rating, stroke_score, duration_ms, None)
    }

    pub fn list_kanji_by_level(
        &self,
        jlpt_level: String,
        limit: i32,
    ) -> Result<Vec<KanjiCardEntry>, KotoJpError> {
        self.read_lock()?.list_kanji_by_level(&jlpt_level, limit)
    }

    pub fn generate_placement_test(&self) -> Result<Vec<ExamQuestion>, KotoJpError> {
        self.read_lock()?.generate_placement_test()
    }

    pub fn evaluate_placement_test(
        &self,
        questions: Vec<ExamQuestion>,
        selected_indices: Vec<i32>,
    ) -> PlacementResult {
        db::evaluate_placement_test(&questions, &selected_indices)
    }

    pub fn dict_count(&self) -> Result<i32, KotoJpError> {
        self.read_lock()?.dict_count()
    }

    pub fn kanji_count(&self) -> Result<i32, KotoJpError> {
        self.read_lock()?.kanji_count()
    }

    pub fn custom_vocab_count(&self) -> Result<i32, KotoJpError> {
        self.read_lock()?.custom_vocab_count()
    }

    pub fn get_vocab_by_id(&self, vocab_id: String) -> Result<Option<VocabEntry>, KotoJpError> {
        self.read_lock()?.get_vocab_by_id(&vocab_id)
    }

    pub fn quick_lookup(
        &self,
        query: String,
        source_filter: i32,
        limit: i32,
        offset: i32,
    ) -> Result<QuickLookupResult, KotoJpError> {
        self.read_lock()?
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
        self.read_lock()?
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
        self.read_lock()?.quick_lookup_with_level(
            &query,
            source_filter,
            lesson_filter,
            &jlpt_level,
            limit,
            offset,
        )
    }

    pub fn get_dict_entry_by_id(&self, id: String) -> Result<Option<DictEntry>, KotoJpError> {
        self.read_lock()?.get_dict_entry_by_id(&id)
    }

    pub fn lookup_kanji_breakdown(&self, text: String) -> Result<Vec<KanjiInfo>, KotoJpError> {
        self.read_lock()?.lookup_kanji_breakdown(&text)
    }

    pub fn find_kanji_compounds(
        &self,
        kanji_ch: String,
        limit: i32,
    ) -> Result<Vec<DictEntry>, KotoJpError> {
        self.read_lock()?.find_kanji_compounds(&kanji_ch, limit)
    }

    pub fn mine_dict_entry_to_srs(&self, dict_id: String) -> Result<VocabEntry, KotoJpError> {
        self.db_lock()?.mine_dict_entry_to_srs(&dict_id)
    }

    pub fn get_custom_vocab_cards(&self, limit: i32) -> Result<Vec<VocabEntry>, KotoJpError> {
        self.read_lock()?.get_custom_vocab_cards(limit)
    }

    pub fn get_user_note(&self, vocab_id: String) -> Result<String, KotoJpError> {
        self.read_lock()?.get_user_note(&vocab_id)
    }

    pub fn set_user_note(&self, vocab_id: String, note: String) -> Result<(), KotoJpError> {
        self.db_lock()?.set_user_note(&vocab_id, &note)
    }

    pub fn record_search_history(&self, query: String) -> Result<(), KotoJpError> {
        self.db_lock()?.record_search_history(&query)
    }

    pub fn get_search_history(&self, limit: i32) -> Result<Vec<String>, KotoJpError> {
        self.read_lock()?.get_search_history(limit)
    }

    pub fn clear_search_history(&self) -> Result<(), KotoJpError> {
        self.db_lock()?.clear_search_history()
    }

    pub fn get_review_forecast(&self, days: i32) -> Result<Vec<DailyStat>, KotoJpError> {
        self.read_lock()?.get_review_forecast(days)
    }

    pub fn get_card_maturity_stats(&self) -> Result<MaturityStats, KotoJpError> {
        self.read_lock()?.get_card_maturity_stats()
    }

    pub fn export_anki_tsv(
        &self,
        jlpt_level: String,
        lesson_filter: i32,
    ) -> Result<String, KotoJpError> {
        self.read_lock()?
            .export_anki_tsv(&jlpt_level, lesson_filter)
    }

    pub fn import_anki_tsv(&self, tsv_content: String) -> Result<BackupImportResult, KotoJpError> {
        self.db_lock()?.import_anki_tsv(&tsv_content)
    }
}

impl KotoJpCore {
    fn db_lock(&self) -> Result<std::sync::MutexGuard<'_, Database>, KotoJpError> {
        self.db.lock().map_err(|_| KotoJpError::Database {
            msg: "Không thể truy cập dữ liệu học tập lúc này.".into(),
        })
    }

    fn read_lock(&self) -> Result<std::sync::MutexGuard<'_, Database>, KotoJpError> {
        self.read_db
            .as_ref()
            .unwrap_or(&self.db)
            .lock()
            .map_err(|_| KotoJpError::Database {
                msg: "Không thể truy cập dữ liệu học tập lúc này.".into(),
            })
    }
}
