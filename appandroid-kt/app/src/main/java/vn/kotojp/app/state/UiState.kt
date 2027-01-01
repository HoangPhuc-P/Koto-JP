package vn.kotojp.app.state

import uniffi.kotojp_core.DailyPlanStatus
import uniffi.kotojp_core.DailyStat
import uniffi.kotojp_core.DashboardStats
import uniffi.kotojp_core.DeinflectionMatch
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.ExamHistoryRecord
import uniffi.kotojp_core.ExamResult
import uniffi.kotojp_core.ExamSession
import uniffi.kotojp_core.GrammarEntry
import uniffi.kotojp_core.KanaItem
import uniffi.kotojp_core.KanjiCardEntry
import uniffi.kotojp_core.LessonSummary
import uniffi.kotojp_core.LevelProgressSummary
import uniffi.kotojp_core.MaturityStats
import uniffi.kotojp_core.ReadingPassageSummary
import uniffi.kotojp_core.VocabEntry
import vn.kotojp.app.BuildConfig
import vn.kotojp.app.update.UpdateUiState

data class FlashcardSessionState(
    val index: Int = 0,
    val flipped: Boolean = false,
    val sessionTotal: Int = 0,
    val sessionCorrect: Int = 0,
    val ratingHistory: List<Boolean> = emptyList(),
    val cardShownAtMs: Long = 0L
)

data class MockExamUiState(
    val selectedLevel: String = "",
    val selectedPreset: String = "quick",
    val loading: Boolean = false,
    val session: ExamSession? = null,
    val answers: List<Int> = emptyList(),
    val currentIdx: Int = 0,
    val endAtElapsedMs: Long = 0L,
    val remainingSecs: Int = 0,
    val result: ExamResult? = null,
    val submitting: Boolean = false,
    val addedWrongToSrs: Boolean = false
)

data class UiState(
    val ready: Boolean = false,
    val initError: String? = null,
    val darkMode: Boolean = false,
    val dailyGoal: Int = 20,
    val targetJlptLevel: String = "ALL",
    val onboardingDone: Boolean = false,
    val showRomaji: Boolean = true,
    val remindersEnabled: Boolean = true,
    val reminderHour: Int = 20,
    val reminderMinute: Int = 0,
    val autoBackupTreeUri: String = "",
    val autoBackupStatus: String = "",
    val cloudSyncEncrypted: Boolean = false,
    val cloudSyncRunning: Boolean = false,
    val advancedSrsExpanded: Boolean = false,
    val fsrsRetention: Double = 0.90,
    val newCardsPerDay: Int = 20,
    val autoSpeakOnFlip: Boolean = true,
    val stats: DashboardStats? = null,
    val dailyPlan: DailyPlanStatus? = null,
    val levelProgress: LevelProgressSummary? = null,
    val allLevelProgress: List<LevelProgressSummary> = emptyList(),
    val lessons: List<LessonSummary> = emptyList(),
    val kanjiEntries: List<KanjiCardEntry> = emptyList(),
    val activeKanjiLevelFilter: String = "N5",
    val grammarEntries: List<GrammarEntry> = emptyList(),
    val masteredGrammarIds: Set<String> = emptySet(),
    val grammarDueCount: Int = 0,
    val readingPassages: List<ReadingPassageSummary> = emptyList(),
    val examHistory: List<ExamHistoryRecord> = emptyList(),
    val kanaHiragana: List<KanaItem> = emptyList(),
    val kanaKatakana: List<KanaItem> = emptyList(),
    val customVocabCount: Int = 0,
    val forecast14d: List<DailyStat> = emptyList(),
    val maturity: MaturityStats? = null,
    val activeDictSourceFilter: Int = 0,
    val activeDictLessonFilter: Int = -1,
    val activeDictLevelFilter: String = "",
    val dictEntries: List<DictEntry> = emptyList(),
    val dictDeinflections: List<DeinflectionMatch> = emptyList(),
    val searchHistory: List<String> = emptyList(),
    val dueCards: List<VocabEntry> = emptyList(),
    val dueSessionId: Int = 0,
    val activeLessonFilter: Int = -1,
    val activePracticeLevelFilter: String = "",
    val flashcardSession: FlashcardSessionState = FlashcardSessionState(),
    val leechWords: List<VocabEntry> = emptyList(),
    val canUndoReview: Boolean = false,
    val ttsMissingVoice: Boolean = false,
    val ttsNoticeDismissed: Boolean = false,
    val backupStatus: String = "",
    val backupIsError: Boolean = false,
    val lanSyncRunning: Boolean = false,
    val snackbarMessage: String? = null,
    val mockExam: MockExamUiState = MockExamUiState(),
    val selfUpdaterEnabled: Boolean = BuildConfig.ENABLE_SELF_UPDATER,
    val updateState: UpdateUiState = UpdateUiState.Idle
)
