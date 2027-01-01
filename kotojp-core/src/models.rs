use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Enum)]
pub enum ReviewRating {
    Again = 1,
    Hard = 2,
    Good = 3,
    Easy = 4,
}

impl ReviewRating {
    pub fn as_i32(self) -> i32 {
        self as i32
    }

    pub fn grade_f64(self) -> f64 {
        self as i32 as f64
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, uniffi::Enum)]
pub enum CardState {
    New = 0,
    Learning = 1,
    Review = 2,
    Relearning = 3,
}

impl CardState {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Learning,
            2 => Self::Review,
            3 => Self::Relearning,
            _ => Self::New,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct RubySegment {
    pub base: String,
    pub ruby: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct VocabEntry {
    pub id: String,
    pub lesson: i32,
    pub lesson_title: String,
    pub kanji: String,
    pub hiragana: String,
    pub romaji: String,
    pub hanviet: String,
    pub meaning: String,
    pub word_type: String,
    pub level: String,
    pub example_jp: String,
    pub example_romaji: String,
    pub example_vi: String,
    pub note: String,
    pub is_favorite: bool,
    pub is_mastered: bool,
    pub srs_state: CardState,
    pub due_at: i64,
    pub reps: i32,
    pub lapses: i32,
    pub stability: f64,
    pub difficulty: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct SchedulePreview {
    pub again_label: String,
    pub hard_label: String,
    pub good_label: String,
    pub easy_label: String,
    pub again_days: i32,
    pub hard_days: i32,
    pub good_days: i32,
    pub easy_days: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct SrsCardRecord {
    pub vocab_id: String,
    pub state: i32,
    pub stability: f64,
    pub difficulty: f64,
    pub elapsed_days: i32,
    pub scheduled_days: i32,
    pub reps: i32,
    pub lapses: i32,
    pub due_at: i64,
    pub last_review: i64,
    pub is_favorite: bool,
    pub is_mastered: bool,
    pub updated_at: i64,
    #[serde(default)]
    pub favorite_updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct DailyStat {
    pub date: String,
    pub count: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct LessonSummary {
    pub lesson: i32,
    pub title: String,
    pub level: String,
    pub total: i32,
    pub mastered: i32,
    pub due: i32,
    pub favorites: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct DashboardStats {
    pub total_vocab: i32,
    pub total_lessons: i32,
    pub due_count: i32,
    pub new_count: i32,
    pub mastered_count: i32,
    pub favorite_count: i32,
    pub leech_count: i32,
    pub reviewed_today: i32,
    pub streak_days: i32,
    pub retention_rate: f64,
    pub heatmap_30d: Vec<DailyStat>,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct QuizQuestion {
    pub vocab_id: String,
    pub mode: String,
    pub prompt: String,
    pub sub_prompt: String,
    pub correct_answer: String,
    pub options: Vec<String>,
    pub correct_index: i32,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct BackupImportResult {
    pub cards_merged: i32,
    pub cards_updated: i32,
    pub logs_added: i32,
    pub settings_updated: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct DictEntry {
    pub id: String,
    pub kanji: String,
    pub hiragana: String,
    pub romaji: String,
    pub hanviet: String,
    pub meaning_vi: String,
    pub meaning_en: String,
    pub word_type: String,
    pub pos_tags: String,
    pub level: String,
    pub pitch_accent: i32,
    pub gairaigo_origin: String,
    pub example_jp: String,
    pub example_vi: String,
    pub vocab_id: Option<String>,
    pub is_in_srs: bool,
    pub freq_rank: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct DeinflectionMatch {
    pub surface: String,
    pub base_form: String,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct QuickLookupResult {
    pub query: String,
    pub deinflections: Vec<DeinflectionMatch>,
    pub entries: Vec<DictEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct KanjiInfo {
    pub character: String,
    pub hanviet: String,
    pub on_readings: String,
    pub kun_readings: String,
    pub meaning_vi: String,
    pub meaning_en: String,
    pub radical: String,
    pub stroke_count: i32,
    pub jlpt: String,
    pub grade: i32,
    pub stroke_paths: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct KanjiCardEntry {
    pub info: KanjiInfo,
    pub srs_state: CardState,
    pub due_at: i64,
    pub reps: i32,
    pub lapses: i32,
    pub stability: f64,
    pub difficulty: f64,
    pub is_mastered: bool,
    pub best_stroke_score: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct GrammarEntry {
    pub id: String,
    pub level: String,
    pub pattern: String,
    pub romaji: String,
    pub meaning_vi: String,
    pub formation: String,
    pub explanation_vi: String,
    pub example_jp: String,
    pub example_vi: String,
    pub example2_jp: String,
    pub example2_vi: String,
    #[serde(default)]
    pub blank_prompt_jp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, uniffi::Record)]
pub struct GrammarCardEntry {
    pub entry: GrammarEntry,
    pub srs_state: CardState,
    pub due_at: i64,
    pub reps: i32,
    pub lapses: i32,
    pub stability: f64,
    pub difficulty: f64,
    pub is_mastered: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ConjugationRow {
    pub form_name: String,
    pub japanese: String,
    pub reading: String,
    pub romaji: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct MaturityStats {
    pub new_count: i32,
    pub learning_count: i32,
    pub young_count: i32,
    pub mature_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct CustomVocabRecord {
    pub id: String,
    pub kanji: String,
    pub hiragana: String,
    pub romaji: String,
    pub hanviet: String,
    pub meaning: String,
    pub word_type: String,
    pub level: String,
    pub example_jp: String,
    pub example_vi: String,
    pub note: String,
    pub updated_at: i64,
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct UserNoteRecord {
    pub vocab_id: String,
    pub note: String,
    pub updated_at: i64,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KanaItem {
    pub kana: String,
    pub romaji: String,
    pub script: String,
    pub group_name: String,
    pub mnemonic_vi: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ReadingQuestion {
    #[serde(alias = "questionJp")]
    pub question_jp: String,
    #[serde(alias = "questionVi", default)]
    pub question_vi: String,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(alias = "correctIndex", default)]
    pub correct_index: i32,
    #[serde(alias = "explanationVi", default)]
    pub explanation_vi: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ReadingPassageSummary {
    pub id: String,
    pub level: String,
    pub title_jp: String,
    pub title_vi: String,
    pub question_count: i32,
    pub best_score: i32,
    pub total_questions: i32,
    pub attempts: i32,
    pub completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ReadingPassageDetail {
    pub id: String,
    pub level: String,
    pub title_jp: String,
    pub title_vi: String,
    pub passage_jp: String,
    pub passage_furigana: String,
    pub translation_vi: String,
    pub key_vocab: Vec<String>,
    pub questions: Vec<ReadingQuestion>,
    pub best_score: i32,
    pub attempts: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ExamQuestion {
    pub id: String,
    pub section: String,
    pub source_id: String,
    pub prompt: String,
    pub passage_context: String,
    pub audio_text: String,
    pub options: Vec<String>,
    pub correct_index: i32,
    pub explanation_vi: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ExamSession {
    pub level: String,
    pub preset: String,
    pub duration_secs: i32,
    pub questions: Vec<ExamQuestion>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ExamSectionScore {
    pub section: String,
    pub label_vi: String,
    pub correct: i32,
    pub total: i32,
    pub score_pct: i32,
    pub passed_section: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ExamResult {
    pub level: String,
    pub total_correct: i32,
    pub total_questions: i32,
    pub score_100: i32,
    pub passed: bool,
    pub sections: Vec<ExamSectionScore>,
    pub wrong_vocab_ids: Vec<String>,
    pub wrong_grammar_ids: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct PlacementResult {
    pub recommended_level: String,
    pub score: i32,
    pub total: i32,
    pub summary_vi: String,
    pub first_lesson_hint: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, uniffi::Record)]
pub struct StrokePoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct StrokeEvaluation {
    pub accepted: bool,
    pub score: i32,
    pub direction_ok: bool,
    pub feedback_vi: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct CloudSyncOutcome {
    pub merged_content: String,
    pub cards_merged: i32,
    pub cards_updated: i32,
    pub logs_added: i32,
    pub grammar_merged: i32,
    pub reading_merged: i32,
    pub had_remote: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct ExamHistoryRecord {
    pub id: String,
    pub jlpt_level: String,
    pub preset: String,
    pub total_score: i32,
    pub passed: bool,
    pub section_scores: Vec<ExamSectionScore>,
    pub taken_at: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct LevelProgressSummary {
    pub level: String,
    pub vocab_total: i32,
    pub vocab_mastered: i32,
    pub vocab_due: i32,
    pub kanji_total: i32,
    pub kanji_mastered: i32,
    pub kanji_due: i32,
    pub grammar_total: i32,
    pub grammar_mastered: i32,
    pub grammar_due: i32,
    pub reading_total: i32,
    pub reading_completed: i32,
    pub best_mock_score: i32,
    pub mock_exam_passed_count: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, uniffi::Record)]
pub struct DailyPlanStatus {
    pub reviewed_today: i32,
    pub daily_goal: i32,
    pub grammar_due: i32,
    pub grammar_reviewed_today: i32,
    pub kanji_due: i32,
    pub kanji_reviewed_today: i32,
    pub reading_done_today: i32,
    pub streak_days: i32,
    pub streak_freezes: i32,
    pub freeze_used_recently: bool,
}
