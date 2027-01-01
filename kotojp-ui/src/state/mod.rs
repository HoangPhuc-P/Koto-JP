mod dictionary;
mod kanji;
mod practice;
mod sync_backup;
pub use sync_backup::{has_encrypted_backup_prefix, is_backup_json_payload};

use crate::platform::{LanSyncSessionInfo, PlatformBridge};
use crate::theme::ThemeMode;
use kotojp_core::KotoJpCore;
use kotojp_core::models::{
    ConjugationRow, DailyPlanStatus, DailyStat, DashboardStats, DeinflectionMatch, DictEntry,
    ExamHistoryRecord, ExamQuestion, ExamResult, ExamSession, GrammarCardEntry, GrammarEntry,
    KanaItem, KanjiCardEntry, KanjiInfo, LessonSummary, LevelProgressSummary, MaturityStats,
    PlacementResult, QuizQuestion, ReadingPassageDetail, ReadingPassageSummary, ReviewRating,
    RubySegment, SchedulePreview, StrokeEvaluation, StrokePoint, VocabEntry,
};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AppTab {
    Home,
    Dictionary,
    Practice,
    Courses,
    Stats,
}

impl AppTab {
    pub const ALL: [AppTab; 5] = [
        AppTab::Home,
        AppTab::Dictionary,
        AppTab::Practice,
        AppTab::Courses,
        AppTab::Stats,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AppTab::Home => "Hôm nay",
            AppTab::Dictionary => "Tra cứu",
            AppTab::Practice => "Luyện tập",
            AppTab::Courses => "Khóa học",
            AppTab::Stats => "Thống kê",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoursesSubTab {
    Vocab,
    Kanji,
    Grammar,
    Reading,
    Kana,
}

pub const GRAMMAR_LIST_LIMIT: i32 = 500;

pub const TARGET_JLPT_OPTIONS: [(&str, &str); 7] = [
    ("BEGINNER", "Chưa biết chữ"),
    ("N5", "N5"),
    ("N4", "N4"),
    ("N3", "N3"),
    ("N2", "N2"),
    ("N1", "N1"),
    ("ALL", "Tất cả"),
];

pub const JLPT_FILTER_OPTIONS: [(&str, &str); 6] = [
    ("", "Tất cả"),
    ("N5", "N5"),
    ("N4", "N4"),
    ("N3", "N3"),
    ("N2", "N2"),
    ("N1", "N1"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PracticeSubMode {
    Flashcard,
    Quiz,
    Typing,
    MockExam,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdatePhase {
    Idle,
    Checking,
    UpToDate,
    Available,
    Downloading,
    Verifying,
    Testing,
    Installing,
    Error,
}

#[derive(Clone, Debug)]
pub struct UpdateUiState {
    pub current_version: String,
    pub phase: UpdatePhase,
    pub latest_version: String,
    pub size_bytes: u64,
    pub release_notes: String,
    pub verified: bool,
    pub percent: u8,
    pub downloaded: u64,
    pub total: u64,
    pub message: String,
}

impl Default for UpdateUiState {
    fn default() -> Self {
        Self {
            current_version: env!("CARGO_PKG_VERSION").into(),
            phase: UpdatePhase::Idle,
            latest_version: String::new(),
            size_bytes: 0,
            release_notes: String::new(),
            verified: false,
            percent: 0,
            downloaded: 0,
            total: 0,
            message: String::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct VocabDetailCache {
    pub vocab_id: String,
    pub rubies: Vec<RubySegment>,
}

pub struct KotoUiState {
    pub core: Arc<KotoJpCore>,
    pub active_tab: AppTab,
    pub theme_mode: ThemeMode,
    pub daily_goal: i32,
    pub onboarding_done: bool,
    pub target_jlpt_level: String,
    pub show_romaji: bool,
    pub fsrs_retention: f64,
    pub new_cards_per_day: i32,
    pub auto_speak_on_flip: bool,
    pub audio_online_fallback: bool,
    pub auto_backup_dir: String,
    pub global_hotkey_enabled: bool,
    pub advanced_srs_expanded: bool,

    pub stats: DashboardStats,
    pub daily_plan: DailyPlanStatus,
    pub level_progress: Vec<LevelProgressSummary>,
    pub exam_history: Vec<ExamHistoryRecord>,
    pub lessons: Vec<LessonSummary>,
    pub courses_sub_tab: CoursesSubTab,
    pub courses_level_filter: Option<&'static str>,
    pub kanji_entries: Vec<KanjiCardEntry>,
    pub kanji_due_count: i32,
    pub active_course_kanji: Option<KanjiCardEntry>,
    pub kanji_srs_active: bool,
    pub kanji_srs_queue: Vec<KanjiCardEntry>,
    pub kanji_srs_index: usize,
    pub kanji_srs_flipped: bool,
    pub kanji_srs_shown_at: Instant,
    pub kanji_srs_reviewed: usize,
    pub kanji_srs_good: usize,
    pub kanji_course_show_diagram: bool,
    pub kanji_course_stroke_step: Option<usize>,
    pub kanji_course_draw_stroke_idx: usize,
    pub kanji_course_draw_active: bool,
    pub kanji_course_draw_current_points: Vec<StrokePoint>,
    pub kanji_course_draw_completed_strokes: Vec<Vec<StrokePoint>>,
    pub kanji_course_draw_feedback: Option<StrokeEvaluation>,
    pub kanji_course_draw_show_hint: bool,
    pub kanji_course_stroke_scores: Vec<i32>,
    pub grammar_entries: Vec<GrammarEntry>,
    pub grammar_search_query: String,
    pub grammar_search_seq: u64,
    pub mastered_grammar_ids: HashSet<String>,
    pub grammar_due_count: i32,
    pub grammar_quiz_mode: String, // "meaning" | "fill_blank"
    pub grammar_quiz_active: bool,
    pub grammar_quiz_questions: Vec<QuizQuestion>,
    pub grammar_quiz_index: usize,
    pub grammar_quiz_score: usize,
    pub grammar_quiz_chosen_idx: Option<usize>,
    pub grammar_srs_active: bool,
    pub grammar_srs_queue: Vec<GrammarCardEntry>,
    pub grammar_srs_index: usize,
    pub grammar_srs_flipped: bool,
    pub grammar_srs_preview: Option<SchedulePreview>,
    pub grammar_srs_shown_at: Instant,
    pub grammar_srs_correct: usize,
    pub grammar_srs_total: usize,
    pub reading_summaries: Vec<ReadingPassageSummary>,
    pub active_reading: Option<ReadingPassageDetail>,
    pub reading_show_furigana: bool,
    pub reading_show_translation: bool,
    pub reading_answers: Vec<Option<usize>>,
    pub reading_submitted: bool,
    pub reading_last_score: Option<(i32, i32)>,
    pub kana_script: String,
    pub kana_items: Vec<KanaItem>,
    pub kana_quiz_active: bool,
    pub kana_quiz_item: Option<KanaItem>,
    pub kana_quiz_options: Vec<String>,
    pub kana_quiz_chosen: Option<usize>,
    pub kana_quiz_score: usize,
    pub kana_quiz_total: usize,
    pub custom_vocab_count: i32,
    pub forecast_14d: Vec<DailyStat>,
    pub maturity: MaturityStats,

    // Dictionary tab (unified 23k Vietnamese N5–N1 + curriculum + Mined)
    pub search_query: String,
    pub dict_search_seq: u64,
    pub dict_source_filter: i32, // 0=All, 1=Curriculum N5-N1, 2=Extended N5-N1, 3=Mined
    pub dict_level_filter: String, // ""=All, "N5".."N1"
    pub dict_limit: i32,
    pub dict_deinflections: Vec<DeinflectionMatch>,
    pub dict_entries: Vec<DictEntry>,
    pub selected_dict_entry: Option<DictEntry>,
    pub selected_kanji_breakdown: Vec<KanjiInfo>,
    pub active_kanji_detail: Option<KanjiInfo>,
    pub active_kanji_stroke_step: Option<usize>,
    pub active_kanji_compounds: Vec<DictEntry>,
    pub kanji_draw_mode: bool,
    pub kanji_draw_stroke_idx: usize,
    pub kanji_draw_active: bool,
    pub kanji_draw_current_points: Vec<StrokePoint>,
    pub kanji_draw_completed_strokes: Vec<Vec<StrokePoint>>,
    pub kanji_draw_feedback: Option<StrokeEvaluation>,
    pub kanji_draw_show_hint: bool,
    pub selected_conjugations: Vec<ConjugationRow>,
    pub show_conjugations: bool,
    pub selected_user_note: String,
    pub search_history: Vec<String>,
    pub lesson_filter: i32,
    pub lesson_picker_open: bool,
    pub status_filter: i32, // 0=All, 1=Fav, 2=Due, 3=Mastered
    pub vocab_results: Vec<VocabEntry>,
    pub selected_vocab: Option<VocabEntry>,
    pub detail_cache: Option<VocabDetailCache>,

    // Practice tab
    pub practice_mode: PracticeSubMode,
    pub practice_level_filter: String, // ""=All, "N5".."N1"
    pub fc_lesson_filter: i32,         // -1=All, 0=Mined, 1..238=Lesson
    pub fc_lesson_picker_open: bool,
    pub fc_queue: Vec<VocabEntry>,
    pub fc_index: usize,
    pub fc_flipped: bool,
    pub fc_card_shown_at: Instant,
    pub fc_preview: Option<SchedulePreview>,
    pub fc_session_correct: usize,
    pub fc_session_total: usize,
    pub fc_rating_history: Vec<bool>,
    pub fc_current_note: String,
    pub can_undo_fc: bool,

    // Typing (Active Recall) state
    pub typing_input_raw: String,
    pub typing_input_kana: String,
    pub typing_submitted: bool,
    pub typing_is_correct: bool,

    pub quiz_mode: String, // "meaning" | "reading" | "listening" | "fill_blank"
    pub quiz_audio_rate: f32,
    pub quiz_audio_loop: bool,
    pub quiz_hide_text: bool,
    pub quiz_lesson_filter: i32,
    pub quiz_lesson_picker_open: bool,
    pub quiz_questions: Vec<QuizQuestion>,
    pub quiz_index: usize,
    pub quiz_score: usize,
    pub quiz_chosen_idx: Option<usize>,
    pub quiz_question_shown_at: Instant,

    // JLPT Mock Exam state
    pub exam_level: String,
    pub exam_preset: String, // "quick" | "standard"
    pub exam_session: Option<ExamSession>,
    pub exam_index: usize,
    pub exam_answers: Vec<i32>,
    pub exam_started_at: Option<Instant>,
    pub exam_result: Option<ExamResult>,
    pub exam_mined_count: usize,

    // Placement Test modal
    pub placement_open: bool,
    pub placement_questions: Vec<ExamQuestion>,
    pub placement_index: usize,
    pub placement_answers: Vec<i32>,
    pub placement_result: Option<PlacementResult>,

    // Legal / Licenses / Privacy modal
    pub legal_modal_open: bool,
    pub diagnostic_export_status: String,

    // Stats, Backup, LAN QR Sync & Update
    pub leeches: Vec<VocabEntry>,
    pub tts_notice: Option<String>,
    pub backup_status: String,
    pub backup_is_error: bool,
    pub cloud_sync_encrypt: bool,
    pub cloud_sync_passphrase: String,
    pub cloud_sync_summary: String,
    pub audio_prefetch_active: bool,
    pub audio_prefetch_done: usize,
    pub audio_prefetch_total: usize,
    pub audio_prefetch_message: String,
    pub audio_cache_bytes: u64,
    pub audio_cache_files: usize,
    pub lan_sync_session: Option<LanSyncSessionInfo>,
    pub lan_sync_status: String,
    pub lan_sync_is_error: bool,
    pub update: UpdateUiState,
    pub silent_update_check: bool,

    // Quick Dictionary 2.0 (Spotlight) overlay
    pub spotlight_open: bool,
    pub spotlight_just_opened: bool,
    pub spotlight_query: String,
    pub spotlight_search_seq: u64,
    pub spotlight_deinflections: Vec<DeinflectionMatch>,
    pub spotlight_results: Vec<DictEntry>,
    pub spotlight_selected_idx: usize,
    pub spotlight_selected_kanji: Vec<KanjiInfo>,
    pub spotlight_note_saved_toast: String,
}

impl KotoUiState {
    pub fn new(core: Arc<KotoJpCore>, app_version: String) -> Self {
        let theme_str = core
            .get_setting("theme_mode".into())
            .ok()
            .flatten()
            .unwrap_or_else(|| "light".into());
        let theme_mode = if theme_str == "dark" {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };

        let daily_goal = core
            .get_setting("daily_goal".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i32>().ok())
            .filter(|&g| g > 0)
            .unwrap_or(20);

        let onboarding_done = core
            .get_setting("onboarding_done".into())
            .ok()
            .flatten()
            .map(|v| v == "true")
            .unwrap_or(false);

        let target_jlpt_level = core
            .get_setting("target_jlpt_level".into())
            .ok()
            .flatten()
            .filter(|v| {
                matches!(
                    v.as_str(),
                    "BEGINNER" | "N5" | "N4" | "N3" | "N2" | "N1" | "ALL"
                )
            })
            .unwrap_or_else(|| "ALL".into());

        let show_romaji = core
            .get_setting("show_romaji".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);

        let fsrs_retention = core
            .get_setting("fsrs_retention".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|&r| (0.75..=0.97).contains(&r))
            .unwrap_or(0.90);

        let new_cards_per_day = core
            .get_setting("new_cards_per_day".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i32>().ok())
            .filter(|&n| n > 0)
            .unwrap_or(20);

        let auto_speak_on_flip = core
            .get_setting("auto_speak_on_flip".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);

        let audio_online_fallback = core
            .get_setting("audio_online_fallback".into())
            .ok()
            .flatten()
            .map(|v| matches!(v.as_str(), "true" | "1"))
            .unwrap_or(false);

        let auto_backup_dir = core
            .get_setting("auto_backup_dir".into())
            .ok()
            .flatten()
            .unwrap_or_default();

        let cloud_sync_encrypt = core
            .get_setting("cloud_sync_encrypted".into())
            .ok()
            .flatten()
            .map(|v| matches!(v.as_str(), "true" | "1"))
            .unwrap_or(false);

        let global_hotkey_enabled = core
            .get_setting("global_hotkey_enabled".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);

        let advanced_srs_expanded = core
            .get_setting("advanced_srs_expanded".into())
            .ok()
            .flatten()
            .map(|v| matches!(v.as_str(), "true" | "1"))
            .unwrap_or(false);

        let stats = core.get_dashboard_stats().unwrap_or(DashboardStats {
            total_vocab: 0,
            total_lessons: 0,
            due_count: 0,
            new_count: 0,
            mastered_count: 0,
            favorite_count: 0,
            leech_count: 0,
            reviewed_today: 0,
            streak_days: 0,
            retention_rate: 0.0,
            heatmap_30d: vec![],
        });

        let scoped_lvl = if matches!(target_jlpt_level.as_str(), "N5" | "N4" | "N3" | "N2" | "N1") {
            target_jlpt_level.clone()
        } else {
            String::new()
        };
        let daily_plan =
            core.get_daily_plan_status_for_level(scoped_lvl)
                .unwrap_or(DailyPlanStatus {
                    reviewed_today: stats.reviewed_today,
                    daily_goal,
                    grammar_due: 0,
                    grammar_reviewed_today: 0,
                    kanji_due: 0,
                    kanji_reviewed_today: 0,
                    reading_done_today: 0,
                    streak_days: stats.streak_days,
                    streak_freezes: 0,
                    freeze_used_recently: false,
                });
        let level_progress = core.get_all_level_progress().unwrap_or_default();
        let exam_history = core.get_exam_history(String::new(), 8).unwrap_or_default();
        let initial_kanji_lvl =
            if matches!(target_jlpt_level.as_str(), "N5" | "N4" | "N3" | "N2" | "N1") {
                target_jlpt_level.clone()
            } else {
                "N5".to_string()
            };
        let kanji_entries = core
            .list_kanji_by_level(initial_kanji_lvl.clone(), 300)
            .unwrap_or_default();
        let kanji_due_count = core
            .get_level_progress_summary(initial_kanji_lvl)
            .map(|s| s.kanji_due)
            .unwrap_or(0);

        let lessons = core.get_lesson_summaries().unwrap_or_default();
        let grammar_entries = core
            .search_grammar(String::new(), String::new(), GRAMMAR_LIST_LIMIT)
            .unwrap_or_default();
        let grammar_due_count = core.grammar_due_count(String::new()).unwrap_or(0);
        let reading_summaries = core
            .list_reading_passages(String::new(), 100)
            .unwrap_or_default();
        let mastered_grammar_ids: HashSet<String> = core
            .list_mastered_grammar_ids()
            .unwrap_or_default()
            .into_iter()
            .collect();
        let kana_script = "hiragana".to_string();
        let kana_items = kotojp_core::list_kana_chart(kana_script.clone());
        let custom_vocab_count = core.custom_vocab_count().unwrap_or(0);
        let forecast_14d = core.get_review_forecast(14).unwrap_or_default();
        let maturity = core.get_card_maturity_stats().unwrap_or(MaturityStats {
            new_count: 0,
            learning_count: 0,
            young_count: 0,
            mature_count: 0,
        });
        let dict_entries = core
            .quick_lookup_with_level(String::new(), 0, -1, String::new(), 100, 0)
            .map(|r| r.entries)
            .unwrap_or_default();
        let selected_dict_entry = dict_entries.first().cloned();
        let selected_vocab = selected_dict_entry
            .as_ref()
            .and_then(|e| e.vocab_id.as_ref())
            .and_then(|vid| core.get_vocab_by_id(vid.clone()).ok().flatten());
        let search_history = core.get_search_history(10).unwrap_or_default();
        let leeches = core.get_leech_words(30).unwrap_or_default();

        let initial_practice_level =
            if matches!(target_jlpt_level.as_str(), "N5" | "N4" | "N3" | "N2" | "N1") {
                target_jlpt_level.clone()
            } else {
                String::new()
            };
        let initial_exam_level =
            if matches!(target_jlpt_level.as_str(), "N5" | "N4" | "N3" | "N2" | "N1") {
                target_jlpt_level.clone()
            } else {
                "N5".into()
            };

        let mut st = Self {
            core,
            active_tab: AppTab::Home,
            theme_mode,
            daily_goal,
            onboarding_done,
            target_jlpt_level,
            show_romaji,
            fsrs_retention,
            new_cards_per_day,
            auto_speak_on_flip,
            audio_online_fallback,
            auto_backup_dir,
            global_hotkey_enabled,
            advanced_srs_expanded,
            stats,
            daily_plan,
            level_progress,
            exam_history,
            lessons,
            courses_sub_tab: CoursesSubTab::Vocab,
            courses_level_filter: None,
            kanji_entries,
            kanji_due_count,
            active_course_kanji: None,
            kanji_srs_active: false,
            kanji_srs_queue: vec![],
            kanji_srs_index: 0,
            kanji_srs_flipped: false,
            kanji_srs_shown_at: Instant::now(),
            kanji_srs_reviewed: 0,
            kanji_srs_good: 0,
            kanji_course_show_diagram: false,
            kanji_course_stroke_step: None,
            kanji_course_draw_stroke_idx: 0,
            kanji_course_draw_active: false,
            kanji_course_draw_current_points: vec![],
            kanji_course_draw_completed_strokes: vec![],
            kanji_course_draw_feedback: None,
            kanji_course_draw_show_hint: false,
            kanji_course_stroke_scores: vec![],
            grammar_entries,
            grammar_search_query: String::new(),
            grammar_search_seq: 0,
            mastered_grammar_ids,
            grammar_due_count,
            grammar_quiz_mode: "meaning".into(),
            grammar_quiz_active: false,
            grammar_quiz_questions: vec![],
            grammar_quiz_index: 0,
            grammar_quiz_score: 0,
            grammar_quiz_chosen_idx: None,
            grammar_srs_active: false,
            grammar_srs_queue: vec![],
            grammar_srs_index: 0,
            grammar_srs_flipped: false,
            grammar_srs_preview: None,
            grammar_srs_shown_at: Instant::now(),
            grammar_srs_correct: 0,
            grammar_srs_total: 0,
            reading_summaries,
            active_reading: None,
            reading_show_furigana: true,
            reading_show_translation: false,
            reading_answers: vec![],
            reading_submitted: false,
            reading_last_score: None,
            kana_script,
            kana_items,
            kana_quiz_active: false,
            kana_quiz_item: None,
            kana_quiz_options: vec![],
            kana_quiz_chosen: None,
            kana_quiz_score: 0,
            kana_quiz_total: 0,
            custom_vocab_count,
            forecast_14d,
            maturity,
            search_query: String::new(),
            dict_search_seq: 0,
            dict_source_filter: 0,
            dict_level_filter: String::new(),
            dict_limit: 100,
            dict_deinflections: vec![],
            dict_entries,
            selected_dict_entry,
            selected_kanji_breakdown: vec![],
            active_kanji_detail: None,
            active_kanji_stroke_step: None,
            active_kanji_compounds: vec![],
            kanji_draw_mode: false,
            kanji_draw_stroke_idx: 0,
            kanji_draw_active: false,
            kanji_draw_current_points: vec![],
            kanji_draw_completed_strokes: vec![],
            kanji_draw_feedback: None,
            kanji_draw_show_hint: false,
            selected_conjugations: vec![],
            show_conjugations: false,
            selected_user_note: String::new(),
            search_history,
            lesson_filter: -1,
            lesson_picker_open: false,
            status_filter: 0,
            vocab_results: vec![],
            selected_vocab,
            detail_cache: None,
            practice_mode: PracticeSubMode::Flashcard,
            practice_level_filter: initial_practice_level,
            fc_lesson_filter: -1,
            fc_lesson_picker_open: false,
            fc_queue: vec![],
            fc_index: 0,
            fc_flipped: false,
            fc_card_shown_at: Instant::now(),
            fc_preview: None,
            fc_session_correct: 0,
            fc_session_total: 0,
            fc_rating_history: vec![],
            fc_current_note: String::new(),
            can_undo_fc: false,
            typing_input_raw: String::new(),
            typing_input_kana: String::new(),
            typing_submitted: false,
            typing_is_correct: false,
            quiz_mode: "meaning".into(),
            quiz_audio_rate: 1.0,
            quiz_audio_loop: false,
            quiz_hide_text: false,
            quiz_lesson_filter: -1,
            quiz_lesson_picker_open: false,
            quiz_questions: vec![],
            quiz_index: 0,
            quiz_score: 0,
            quiz_chosen_idx: None,
            quiz_question_shown_at: Instant::now(),
            exam_level: initial_exam_level,
            exam_preset: "quick".into(),
            exam_session: None,
            exam_index: 0,
            exam_answers: vec![],
            exam_started_at: None,
            exam_result: None,
            exam_mined_count: 0,
            placement_open: false,
            placement_questions: vec![],
            placement_index: 0,
            placement_answers: vec![],
            placement_result: None,
            legal_modal_open: false,
            diagnostic_export_status: String::new(),
            leeches,
            tts_notice: None,
            backup_status: String::new(),
            backup_is_error: false,
            cloud_sync_encrypt,
            cloud_sync_passphrase: String::new(),
            cloud_sync_summary: String::new(),
            audio_prefetch_active: false,
            audio_prefetch_done: 0,
            audio_prefetch_total: 0,
            audio_prefetch_message: String::new(),
            audio_cache_bytes: 0,
            audio_cache_files: 0,
            lan_sync_session: None,
            lan_sync_status: String::new(),
            lan_sync_is_error: false,
            update: UpdateUiState {
                current_version: app_version,
                ..Default::default()
            },
            silent_update_check: false,
            spotlight_open: false,
            spotlight_just_opened: false,
            spotlight_query: String::new(),
            spotlight_search_seq: 0,
            spotlight_deinflections: vec![],
            spotlight_results: vec![],
            spotlight_selected_idx: 0,
            spotlight_selected_kanji: vec![],
            spotlight_note_saved_toast: String::new(),
        };

        st.rebuild_detail_cache();
        st.rebuild_dict_detail();
        st.start_flashcard_session(-1);
        st.start_quiz_session("meaning", None);
        st
    }

    pub fn toggle_theme(&mut self) {
        self.theme_mode = match self.theme_mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        let val = if self.theme_mode == ThemeMode::Dark {
            "dark"
        } else {
            "light"
        };
        let _ = self.core.set_setting("theme_mode".into(), val.into());
    }

    pub fn set_daily_goal(&mut self, goal: i32) {
        self.daily_goal = goal.max(5);
        self.onboarding_done = true;
        let _ = self
            .core
            .set_setting("daily_goal".into(), self.daily_goal.to_string());
        let _ = self
            .core
            .set_setting("onboarding_done".into(), "true".into());
    }

    pub fn active_level_code(&self) -> &str {
        match self.target_jlpt_level.as_str() {
            "N5" | "N4" | "N3" | "N2" | "N1" => self.target_jlpt_level.as_str(),
            _ => "",
        }
    }

    pub fn active_level_progress(&self) -> Option<&LevelProgressSummary> {
        let code = self.active_level_code();
        if code.is_empty() {
            None
        } else {
            self.level_progress.iter().find(|s| s.level == code)
        }
    }

    pub fn set_target_jlpt_level(&mut self, level: &str) {
        let normalized = match level.trim().to_ascii_uppercase().as_str() {
            "BEGINNER" | "N5" | "N4" | "N3" | "N2" | "N1" | "ALL" => {
                level.trim().to_ascii_uppercase()
            }
            _ => "ALL".to_string(),
        };
        self.target_jlpt_level = normalized.clone();
        let _ = self
            .core
            .set_setting("target_jlpt_level".into(), normalized.clone());
        let is_jlpt = matches!(normalized.as_str(), "N5" | "N4" | "N3" | "N2" | "N1");
        self.practice_level_filter = if is_jlpt {
            normalized.clone()
        } else {
            String::new()
        };
        if is_jlpt {
            self.exam_level = normalized.clone();
            self.courses_level_filter = match normalized.as_str() {
                "N5" => Some("N5"),
                "N4" => Some("N4"),
                "N3" => Some("N3"),
                "N2" => Some("N2"),
                "N1" => Some("N1"),
                _ => None,
            };
        }
        self.refresh_daily_plan();
        self.reload_kanji_courses();
    }

    pub fn set_audio_online_fallback(&mut self, enabled: bool, platform: &dyn PlatformBridge) {
        self.audio_online_fallback = enabled;
        let _ = self.core.set_setting(
            "audio_online_fallback".into(),
            if enabled { "1" } else { "0" }.into(),
        );
        platform.set_online_tts_fallback(enabled);
    }

    pub fn open_kana_starter(&mut self) {
        self.courses_sub_tab = CoursesSubTab::Kana;
        self.active_tab = AppTab::Courses;
    }

    pub fn set_kana_script(&mut self, script: &str) {
        let next = if script == "katakana" {
            "katakana"
        } else {
            "hiragana"
        };
        self.kana_script = next.to_string();
        self.kana_items = kotojp_core::list_kana_chart(self.kana_script.clone());
        if self.kana_quiz_active {
            self.next_kana_quiz();
        }
    }

    pub fn start_kana_quiz(&mut self) {
        self.kana_quiz_active = true;
        self.kana_quiz_score = 0;
        self.kana_quiz_total = 0;
        self.next_kana_quiz();
    }

    pub fn next_kana_quiz(&mut self) {
        use rand::seq::SliceRandom;
        let items = if self.kana_items.is_empty() {
            kotojp_core::list_kana_chart(self.kana_script.clone())
        } else {
            self.kana_items.clone()
        };
        if items.len() < 4 {
            self.kana_quiz_item = None;
            self.kana_quiz_options.clear();
            self.kana_quiz_chosen = None;
            return;
        }
        let mut rng = rand::thread_rng();
        let target = items.choose(&mut rng).cloned().unwrap();
        let mut opts = vec![target.romaji.clone()];
        let mut pool: Vec<String> = items
            .iter()
            .filter(|i| i.romaji != target.romaji)
            .map(|i| i.romaji.clone())
            .collect();
        pool.sort();
        pool.dedup();
        pool.shuffle(&mut rng);
        for r in pool.into_iter().take(3) {
            opts.push(r);
        }
        opts.shuffle(&mut rng);
        self.kana_quiz_item = Some(target);
        self.kana_quiz_options = opts;
        self.kana_quiz_chosen = None;
    }

    pub fn answer_kana_quiz(&mut self, idx: usize) {
        if self.kana_quiz_chosen.is_some() {
            return;
        }
        if let Some(target) = &self.kana_quiz_item
            && let Some(chosen) = self.kana_quiz_options.get(idx)
        {
            self.kana_quiz_chosen = Some(idx);
            self.kana_quiz_total += 1;
            if chosen == &target.romaji {
                self.kana_quiz_score += 1;
            }
        }
    }

    pub fn close_kana_quiz(&mut self) {
        self.kana_quiz_active = false;
        self.kana_quiz_item = None;
        self.kana_quiz_options.clear();
        self.kana_quiz_chosen = None;
    }

    pub fn reload_mastered_grammar(&mut self) {
        self.mastered_grammar_ids = self
            .core
            .list_mastered_grammar_ids()
            .unwrap_or_default()
            .into_iter()
            .collect();
    }

    pub fn toggle_grammar_mastered(&mut self, grammar_id: &str) {
        if let Ok(mastered) = self.core.toggle_grammar_mastered(grammar_id.to_string()) {
            if mastered {
                self.mastered_grammar_ids.insert(grammar_id.to_string());
            } else {
                self.mastered_grammar_ids.remove(grammar_id);
            }
        }
    }

    pub fn start_grammar_quiz(&mut self) {
        let mode = self.grammar_quiz_mode.clone();
        self.start_grammar_quiz_by_mode(&mode);
    }

    pub fn start_grammar_quiz_by_mode(&mut self, mode: &str) {
        let lvl = self.courses_level_filter.unwrap_or("ALL");
        self.grammar_quiz_mode = if mode == "fill_blank" {
            "fill_blank".into()
        } else {
            "meaning".into()
        };
        self.grammar_quiz_questions = self
            .core
            .generate_grammar_quiz_by_mode(lvl.to_string(), self.grammar_quiz_mode.clone(), 10)
            .unwrap_or_default();
        self.grammar_quiz_index = 0;
        self.grammar_quiz_score = 0;
        self.grammar_quiz_chosen_idx = None;
        self.grammar_srs_active = false;
        self.grammar_quiz_active = true;
    }

    pub fn start_grammar_srs(&mut self) {
        let lvl = self.courses_level_filter.unwrap_or("");
        self.grammar_srs_queue = self
            .core
            .get_due_grammar_cards(lvl.to_string(), 15, 30)
            .unwrap_or_default();
        self.grammar_srs_index = 0;
        self.grammar_srs_flipped = false;
        self.grammar_srs_correct = 0;
        self.grammar_srs_total = 0;
        self.grammar_srs_shown_at = Instant::now();
        self.grammar_quiz_active = false;
        self.grammar_srs_active = true;
        self.refresh_grammar_srs_preview();
    }

    pub fn refresh_grammar_srs_preview(&mut self) {
        self.grammar_srs_preview = self
            .grammar_srs_queue
            .get(self.grammar_srs_index)
            .and_then(|c| self.core.preview_grammar_schedule(c.entry.id.clone()).ok());
    }

    pub fn submit_grammar_srs_rating(&mut self, rating: ReviewRating) {
        let Some(card) = self.grammar_srs_queue.get(self.grammar_srs_index).cloned() else {
            return;
        };
        let duration_ms = self.grammar_srs_shown_at.elapsed().as_millis().min(120_000) as i64;
        if self
            .core
            .submit_grammar_review(card.entry.id, rating, duration_ms)
            .is_ok()
        {
            self.grammar_srs_total += 1;
            if rating != ReviewRating::Again {
                self.grammar_srs_correct += 1;
            }
            self.grammar_srs_index += 1;
            self.grammar_srs_flipped = false;
            self.grammar_srs_shown_at = Instant::now();
            self.refresh_grammar_srs_preview();
            self.refresh_stats();
        }
    }

    pub fn close_grammar_srs(&mut self) {
        self.grammar_srs_active = false;
        self.grammar_srs_flipped = false;
        self.reload_grammar();
    }

    pub fn start_placement_test(&mut self) {
        let qs = self.core.generate_placement_test().unwrap_or_default();
        let len = qs.len();
        self.placement_questions = qs;
        self.placement_index = 0;
        self.placement_answers = vec![-1; len];
        self.placement_result = None;
        self.placement_open = true;
    }

    pub fn answer_placement_question(&mut self, option_idx: usize) {
        if self.placement_result.is_some() {
            return;
        }
        if let Some(slot) = self.placement_answers.get_mut(self.placement_index) {
            *slot = option_idx as i32;
        }
    }

    pub fn finish_placement_test(&mut self) {
        if self.placement_questions.is_empty() {
            return;
        }
        let res = self.core.evaluate_placement_test(
            self.placement_questions.clone(),
            self.placement_answers.clone(),
        );
        self.set_target_jlpt_level(&res.recommended_level);
        self.onboarding_done = true;
        let _ = self
            .core
            .set_setting("onboarding_done".into(), "true".into());
        self.placement_result = Some(res);
        self.refresh_stats();
    }

    pub fn close_placement_test(&mut self) {
        self.placement_open = false;
    }

    pub fn toggle_advanced_srs_expanded(&mut self) {
        self.advanced_srs_expanded = !self.advanced_srs_expanded;
        let _ = self.core.set_setting(
            "advanced_srs_expanded".into(),
            if self.advanced_srs_expanded { "1" } else { "0" }.into(),
        );
    }

    pub fn answer_grammar_quiz(&mut self, idx: usize) {
        if self.grammar_quiz_chosen_idx.is_some() {
            return;
        }
        if let Some(q) = self.grammar_quiz_questions.get(self.grammar_quiz_index)
            && idx < q.options.len()
        {
            self.grammar_quiz_chosen_idx = Some(idx);
            if idx as i32 == q.correct_index {
                self.grammar_quiz_score += 1;
            }
        }
    }

    pub fn next_grammar_quiz(&mut self) {
        if self.grammar_quiz_index < self.grammar_quiz_questions.len() {
            self.grammar_quiz_index += 1;
            self.grammar_quiz_chosen_idx = None;
        }
    }

    pub fn close_grammar_quiz(&mut self) {
        self.grammar_quiz_active = false;
        self.grammar_quiz_chosen_idx = None;
    }

    pub fn toggle_show_romaji(&mut self) {
        self.show_romaji = !self.show_romaji;
        let _ = self.core.set_setting(
            "show_romaji".into(),
            if self.show_romaji { "true" } else { "false" }.into(),
        );
    }

    pub fn reload_synced_settings(&mut self) {
        self.daily_goal = self
            .core
            .get_setting("daily_goal".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i32>().ok())
            .filter(|&g| g > 0)
            .unwrap_or(20);
        self.onboarding_done = self
            .core
            .get_setting("onboarding_done".into())
            .ok()
            .flatten()
            .map(|v| v == "true")
            .unwrap_or(false);
        self.show_romaji = self
            .core
            .get_setting("show_romaji".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);
        self.fsrs_retention = self
            .core
            .get_setting("fsrs_retention".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|&r| (0.75..=0.97).contains(&r))
            .unwrap_or(0.90);
        self.new_cards_per_day = self
            .core
            .get_setting("new_cards_per_day".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i32>().ok())
            .filter(|&n| n > 0)
            .unwrap_or(20);
        self.auto_speak_on_flip = self
            .core
            .get_setting("auto_speak_on_flip".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);
        self.target_jlpt_level = self
            .core
            .get_setting("target_jlpt_level".into())
            .ok()
            .flatten()
            .filter(|v| {
                matches!(
                    v.as_str(),
                    "BEGINNER" | "N5" | "N4" | "N3" | "N2" | "N1" | "ALL"
                )
            })
            .unwrap_or_else(|| "ALL".into());
        self.audio_online_fallback = self
            .core
            .get_setting("audio_online_fallback".into())
            .ok()
            .flatten()
            .map(|v| matches!(v.as_str(), "true" | "1"))
            .unwrap_or(false);
        self.cloud_sync_encrypt = self
            .core
            .get_setting("cloud_sync_encrypted".into())
            .ok()
            .flatten()
            .map(|v| matches!(v.as_str(), "true" | "1"))
            .unwrap_or(false);
        self.advanced_srs_expanded = self
            .core
            .get_setting("advanced_srs_expanded".into())
            .ok()
            .flatten()
            .map(|v| matches!(v.as_str(), "true" | "1"))
            .unwrap_or(false);
        self.reload_mastered_grammar();
        self.refresh_daily_plan();
    }

    pub fn refresh_daily_plan(&mut self) {
        let lvl = self.active_level_code().to_string();
        if let Ok(dp) = self.core.get_daily_plan_status_for_level(lvl) {
            self.daily_plan = dp;
        }
        if let Ok(gd) = self
            .core
            .grammar_due_count(self.courses_level_filter.unwrap_or("").to_string())
        {
            self.grammar_due_count = gd;
        }
    }

    pub fn refresh_stats(&mut self) {
        if let Ok(s) = self.core.get_dashboard_stats() {
            self.stats = s;
        }
        if let Ok(l) = self.core.get_lesson_summaries() {
            self.lessons = l;
        }
        if let Ok(lw) = self.core.get_leech_words(30) {
            self.leeches = lw;
        }
        if let Ok(c) = self.core.custom_vocab_count() {
            self.custom_vocab_count = c;
        }
        if let Ok(f) = self.core.get_review_forecast(14) {
            self.forecast_14d = f;
        }
        if let Ok(m) = self.core.get_card_maturity_stats() {
            self.maturity = m;
        }
        if let Ok(lp) = self.core.get_all_level_progress() {
            self.level_progress = lp;
        }
        if let Ok(hist) = self.core.get_exam_history(String::new(), 8) {
            self.exam_history = hist;
        }
        self.refresh_daily_plan();
    }

    pub fn set_fsrs_retention(&mut self, retention: f64) {
        self.fsrs_retention = retention.clamp(0.75, 0.97);
        let _ = self.core.set_setting(
            "fsrs_retention".into(),
            format!("{:.2}", self.fsrs_retention),
        );
        self.refresh_fc_preview();
    }

    pub fn set_new_cards_per_day(&mut self, n: i32) {
        self.new_cards_per_day = n.clamp(5, 100);
        let _ = self.core.set_setting(
            "new_cards_per_day".into(),
            self.new_cards_per_day.to_string(),
        );
    }

    pub fn toggle_auto_speak_on_flip(&mut self) {
        self.auto_speak_on_flip = !self.auto_speak_on_flip;
        let _ = self.core.set_setting(
            "auto_speak_on_flip".into(),
            if self.auto_speak_on_flip {
                "true"
            } else {
                "false"
            }
            .into(),
        );
    }

    pub fn toggle_global_hotkey(&mut self, platform: &dyn PlatformBridge) {
        self.global_hotkey_enabled = !self.global_hotkey_enabled;
        let _ = self.core.set_setting(
            "global_hotkey_enabled".into(),
            if self.global_hotkey_enabled {
                "true"
            } else {
                "false"
            }
            .into(),
        );
        platform.set_global_hotkey_enabled(self.global_hotkey_enabled);
    }

    /// Smart lesson suggestions scoped to target_jlpt_level (prioritizes due, then in-progress, then order).
    pub fn suggested_lessons(&self, count: usize) -> Vec<LessonSummary> {
        let mut sorted: Vec<LessonSummary> = match self.target_jlpt_level.as_str() {
            "N5" | "N4" | "N3" | "N2" | "N1" => self
                .lessons
                .iter()
                .filter(|l| l.level == self.target_jlpt_level)
                .cloned()
                .collect(),
            "BEGINNER" => self
                .lessons
                .iter()
                .filter(|l| l.level == "N5")
                .cloned()
                .collect(),
            _ => self.lessons.clone(),
        };
        if sorted.is_empty() {
            sorted = self.lessons.clone();
        }
        sorted.sort_by(|a, b| {
            let a_incomplete = a.mastered < a.total;
            let b_incomplete = b.mastered < b.total;
            b.due
                .cmp(&a.due)
                .then_with(|| b_incomplete.cmp(&a_incomplete))
                .then_with(|| b.mastered.cmp(&a.mastered))
                .then_with(|| a.lesson.cmp(&b.lesson))
        });
        sorted.truncate(count);
        sorted
    }
}
