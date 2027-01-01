package vn.kotojp.app

import android.app.Application
import androidx.lifecycle.SavedStateHandle
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.resetMain
import kotlinx.coroutines.test.runTest
import kotlinx.coroutines.test.setMain
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import uniffi.kotojp_core.BackupImportResult
import uniffi.kotojp_core.CardState
import uniffi.kotojp_core.CloudSyncOutcome
import uniffi.kotojp_core.DailyPlanStatus
import uniffi.kotojp_core.DailyStat
import uniffi.kotojp_core.DashboardStats
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.ExamHistoryRecord
import uniffi.kotojp_core.ExamQuestion
import uniffi.kotojp_core.ExamResult
import uniffi.kotojp_core.ExamSectionScore
import uniffi.kotojp_core.ExamSession
import uniffi.kotojp_core.GrammarCardEntry
import uniffi.kotojp_core.GrammarEntry
import uniffi.kotojp_core.KanaItem
import uniffi.kotojp_core.KanjiCardEntry
import uniffi.kotojp_core.KanjiInfo
import uniffi.kotojp_core.LessonSummary
import uniffi.kotojp_core.LevelProgressSummary
import uniffi.kotojp_core.MaturityStats
import uniffi.kotojp_core.PlacementResult
import uniffi.kotojp_core.QuickLookupResult
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReadingPassageSummary
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.SrsCardRecord
import uniffi.kotojp_core.VocabEntry
import vn.kotojp.app.data.AutoBackupManager
import vn.kotojp.app.data.DiagnosticLogger
import vn.kotojp.app.data.KotoRepository
import vn.kotojp.app.ui.screens.resolveHomeHeroCopy
import vn.kotojp.app.worker.SrsReminderWorker
import java.time.LocalDateTime

private class FakeKotoRepository : KotoRepository {
    var lastLookupSource = -99
    var lastLookupLesson = -99
    var lastLookupLevel = "UNSET"
    var lastDueLevel = "UNSET"
    var lastAnkiLevel = "UNSET"
    var lastAnkiLesson = -99
    var canUndo = false
    var shouldFailImport = false
    var shouldFailFavorite = false
    val settings = mutableMapOf<String, String>()
    val masteredGrammar = mutableSetOf<String>()
    var lastGrammarQuizMode = ""
    var grammarReviewsSubmitted = 0
    var readingResultsSubmitted = mutableListOf<Triple<String, Int, Int>>()
    var lastReadingLevelFilter = "UNSET"
    val grammarItems = listOf(
        GrammarEntry("gr_n5_001", "N5", "〜てから", "~te kara", "sau khi", "V-て + から", "desc", "ex1", "vi1", "", "", "（＿＿＿）食べます"),
        GrammarEntry("gr_n3_001", "N3", "〜おかげで", "~okage de", "nhờ có", "N + おかげで", "desc", "ex2", "vi2", "", "", "（＿＿＿）合格した")
    )
    val cards = listOf(
        VocabEntry(
            id = "v1", lesson = 1, lessonTitle = "L1", kanji = "水", hiragana = "みず",
            romaji = "mizu", hanviet = "THỦY", meaning = "nước", wordType = "Danh từ",
            level = "N5", exampleJp = "水を飲む", exampleRomaji = "mizu wo nomu",
            exampleVi = "uống nước", note = "tip", isFavorite = false, isMastered = false,
            srsState = CardState.NEW, dueAt = 0, reps = 0, lapses = 0, stability = 0.0, difficulty = 0.0
        ),
        VocabEntry(
            id = "v2", lesson = 1, lessonTitle = "L1", kanji = "火", hiragana = "ひ",
            romaji = "hi", hanviet = "HỎA", meaning = "lửa", wordType = "Danh từ",
            level = "N5", exampleJp = "火をつける", exampleRomaji = "hi wo tsukeru",
            exampleVi = "châm lửa", note = "tip", isFavorite = false, isMastered = false,
            srsState = CardState.NEW, dueAt = 0, reps = 0, lapses = 0, stability = 0.0, difficulty = 0.0
        )
    )

    override fun getVocabById(id: String): VocabEntry? = cards.find { it.id == id }

    override fun quickLookupFiltered(
        query: String,
        sourceFilter: Int,
        lessonFilter: Int,
        limit: Int,
        offset: Int
    ): QuickLookupResult {
        lastLookupSource = sourceFilter
        lastLookupLesson = lessonFilter
        return QuickLookupResult(query, emptyList(), emptyList())
    }

    override fun quickLookupWithLevel(
        query: String,
        sourceFilter: Int,
        lessonFilter: Int,
        jlptLevel: String,
        limit: Int,
        offset: Int
    ): QuickLookupResult {
        lastLookupSource = sourceFilter
        lastLookupLesson = lessonFilter
        lastLookupLevel = jlptLevel
        return QuickLookupResult(query, emptyList(), emptyList())
    }

    override fun getDashboardStats() = DashboardStats(
        totalVocab = 2, totalLessons = 1, dueCount = 2, newCount = 2,
        masteredCount = 0, favoriteCount = 0, leechCount = 0, reviewedToday = 0,
        streakDays = 0, retentionRate = 0.0, heatmap30d = emptyList()
    )

    override fun getLessonSummaries() = listOf(
        LessonSummary(lesson = 1, title = "L1", level = "N5", total = 2, mastered = 0, due = 2, favorites = 0)
    )

    override fun getDueCards(lessonFilter: Int, newLimit: Int, totalLimit: Int) = cards
    override fun getDueCardsByLevel(
        jlptLevel: String,
        lessonFilter: Int,
        newLimit: Int,
        totalLimit: Int
    ): List<VocabEntry> {
        lastDueLevel = jlptLevel
        return if (jlptLevel.isBlank()) cards else cards.filter { it.level == jlptLevel }
    }
    override fun getLessonPracticeCards(lesson: Int, limit: Int) = cards
    override fun getLeechWords(limit: Int) = emptyList<VocabEntry>()

    override fun submitReview(vocabId: String, rating: ReviewRating, durationMs: Long): SrsCardRecord {
        canUndo = true
        return SrsCardRecord(vocabId, 2, 1.0, 5.0, 0, 1, 1, 0, 0, 0, false, false, 0, 0)
    }

    override fun undoLastReview(): String? {
        if (!canUndo) return null
        canUndo = false
        return "v1"
    }

    override fun canUndoReview(): Boolean = canUndo
    override fun clearReviewUndo() { canUndo = false }

    override fun previewCardSchedule(vocabId: String) =
        SchedulePreview("1 phút", "10 phút", "1 ngày", "4 ngày", 0, 0, 1, 4)

    override fun submitQuizAnswer(vocabId: String, isCorrect: Boolean, durationMs: Long) =
        SrsCardRecord(vocabId, 2, 1.0, 5.0, 0, 1, 1, 0, 0, 0, false, false, 0, 0)

    override fun generateQuiz(lessonFilter: Int, mode: String, count: Int) = emptyList<QuizQuestion>()
    override fun toggleFavorite(vocabId: String): Boolean {
        if (shouldFailFavorite) throw RuntimeException("DB busy")
        return true
    }
    override fun toggleMastered(vocabId: String) = true
    override fun mineDictEntryToSrs(dictId: String) = cards.first()
    override fun getUserNote(vocabId: String) = ""
    override fun setUserNote(vocabId: String, note: String) {}
    override fun lookupKanjiBreakdown(text: String) = emptyList<KanjiInfo>()
    override fun findKanjiCompounds(kanjiCh: String, limit: Int) = emptyList<DictEntry>()
    override fun grammarCount() = 2
    override fun searchGrammar(query: String, levelFilter: String, limit: Int): List<GrammarEntry> {
        return grammarItems.filter { (levelFilter.isBlank() || it.level == levelFilter) && (query.isBlank() || it.pattern.contains(query) || it.meaningVi.contains(query, ignoreCase = true)) }
    }
    override fun getDailyPlanStatus() = DailyPlanStatus(
        reviewedToday = 5, dailyGoal = 20, grammarDue = 3,
        grammarReviewedToday = 1, kanjiDue = 4, kanjiReviewedToday = 1,
        readingDoneToday = 1, streakDays = 14,
        streakFreezes = 2, freezeUsedRecently = false
    )
    var lastDailyPlanLevel = "UNSET"
    val examHistoryList = mutableListOf<ExamHistoryRecord>()
    val kanjiReviewsSubmitted = mutableListOf<Triple<String, ReviewRating, Int>>()
    override fun getDailyPlanStatusForLevel(jlptLevel: String): DailyPlanStatus {
        lastDailyPlanLevel = jlptLevel
        return getDailyPlanStatus()
    }
    override fun getLevelProgressSummary(jlptLevel: String) = LevelProgressSummary(
        level = jlptLevel.ifBlank { "N5" },
        vocabTotal = 666, vocabMastered = 12, vocabDue = 5,
        kanjiTotal = 103, kanjiMastered = 3, kanjiDue = 4,
        grammarTotal = 80, grammarMastered = 2, grammarDue = 3,
        readingTotal = 10, readingCompleted = 1,
        bestMockScore = examHistoryList.maxOfOrNull { it.totalScore } ?: 0,
        mockExamPassedCount = examHistoryList.count { it.passed }
    )
    override fun getAllLevelProgress(): List<LevelProgressSummary> =
        listOf("N5", "N4", "N3", "N2", "N1").map { getLevelProgressSummary(it) }
    override fun listKanjiByLevel(jlptLevel: String, limit: Int): List<KanjiCardEntry> = listOf(
        KanjiCardEntry(
            info = KanjiInfo("日", "NHẬT", "ニチ", "ひ", "mặt trời, ngày", "sun, day", "日", 4, jlptLevel.ifBlank { "N5" }, 1, "M1,1"),
            srsState = CardState.NEW, dueAt = 0L, reps = 0, lapses = 0, stability = 0.0, difficulty = 0.0,
            isMastered = false, bestStrokeScore = 0
        )
    )
    override fun getDueKanjiCards(jlptLevel: String, newLimit: Int, totalLimit: Int): List<KanjiCardEntry> =
        listKanjiByLevel(jlptLevel, totalLimit)
    override fun submitKanjiReview(
        kanjiChar: String,
        rating: ReviewRating,
        strokeScore: Int,
        durationMs: Long
    ): KanjiCardEntry {
        kanjiReviewsSubmitted.add(Triple(kanjiChar, rating, strokeScore))
        return KanjiCardEntry(
            info = KanjiInfo(kanjiChar, "NHẬT", "ニチ", "ひ", "mặt trời, ngày", "sun, day", "日", 4, "N5", 1, "M1,1"),
            srsState = CardState.REVIEW, dueAt = 100L, reps = 1, lapses = 0, stability = 2.0, difficulty = 5.0,
            isMastered = rating != ReviewRating.AGAIN, bestStrokeScore = strokeScore
        )
    }
    override fun gradeJlptMockExam(
        level: String,
        preset: String,
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): ExamResult {
        val res = evaluateJlptMockExam(level, questions, selectedIndices)
        examHistoryList.add(
            0,
            ExamHistoryRecord("ex_${examHistoryList.size + 1}", level, preset, res.score100, res.passed, res.sections, 1_700_000_000L)
        )
        return res
    }
    override fun getExamHistory(jlptLevel: String, limit: Int): List<ExamHistoryRecord> =
        examHistoryList.filter { jlptLevel.isBlank() || it.jlptLevel == jlptLevel }.take(limit)
    override fun grammarDueCount(jlptLevel: String): Int =
        if (jlptLevel.isBlank()) grammarItems.size else grammarItems.count { it.level == jlptLevel }
    override fun getDueGrammarCards(jlptLevel: String, newLimit: Int, totalLimit: Int): List<GrammarCardEntry> =
        grammarItems.filter { jlptLevel.isBlank() || it.level == jlptLevel }.map {
            GrammarCardEntry(it, CardState.NEW, 0L, 0, 0, 0.0, 0.0, false)
        }
    override fun submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Long): SrsCardRecord {
        grammarReviewsSubmitted += 1
        return SrsCardRecord(grammarId, 2, 1.0, 5.0, 0, 1, 1, 0, 0, 0, false, false, 0, 0)
    }
    override fun generateGrammarQuizByMode(jlptLevel: String, mode: String, count: Int): List<QuizQuestion> {
        lastGrammarQuizMode = mode
        return generateGrammarQuiz(jlptLevel, count)
    }
    override fun listReadingPassages(jlptLevel: String, limit: Int): List<ReadingPassageSummary> {
        lastReadingLevelFilter = jlptLevel
        return listOf(
            ReadingPassageSummary("read_n5_01", "N5", "週末", "Cuối tuần", 2, 0, 2, 0, false)
        ).filter { jlptLevel.isBlank() || it.level == jlptLevel }
    }
    override fun submitReadingResult(readingId: String, score: Int, total: Int) {
        readingResultsSubmitted.add(Triple(readingId, score, total))
    }
    override fun generatePlacementTest(): List<ExamQuestion> = listOf(
        ExamQuestion("p1", "moji_goi", "v1", "水?", "", "", listOf("nước", "lửa", "đất", "gió"), 0, "")
    )
    override fun evaluatePlacementTest(questions: List<ExamQuestion>, selectedIndices: List<Int>) =
        PlacementResult("N4", 7, 10, "Phù hợp trình độ N4", 41)
    override fun generateJlptMockExam(jlptLevel: String, preset: String): ExamSession =
        ExamSession(jlptLevel, preset, if (preset == "quick") 900 else 2100, listOf(
            ExamQuestion("e1", "moji_goi", "v1", "水?", "", "", listOf("nước", "lửa", "đất", "gió"), 0, "")
        ))
    override fun evaluateJlptMockExam(level: String, questions: List<ExamQuestion>, selectedIndices: List<Int>) =
        ExamResult(
            level = level,
            totalCorrect = 1,
            totalQuestions = 1,
            score100 = 100,
            passed = true,
            sections = listOf(ExamSectionScore("moji_goi", "Từ vựng", 1, 1, 100, true)),
            wrongVocabIds = listOf("v2"),
            wrongGrammarIds = emptyList()
        )
    override fun toggleGrammarMastered(grammarId: String): Boolean {
        return if (grammarId in masteredGrammar) {
            masteredGrammar.remove(grammarId)
            false
        } else {
            masteredGrammar.add(grammarId)
            true
        }
    }
    override fun listMasteredGrammarIds(): List<String> = masteredGrammar.toList()
    override fun generateGrammarQuiz(jlptLevel: String, count: Int): List<QuizQuestion> = listOf(
        QuizQuestion(
            vocabId = "gr_n5_001",
            mode = "grammar",
            prompt = "〜てから",
            subPrompt = "N5",
            correctAnswer = "sau khi",
            options = listOf("sau khi", "trước khi", "vì", "dù"),
            correctIndex = 0,
            hint = "V-て + から"
        )
    )
    override fun listKanaChart(script: String): List<KanaItem> = listOf(
        KanaItem(if (script == "katakana") "ア" else "あ", "a", script, "Nguyên âm", "mẹo")
    )
    override fun exportAnkiTsv(jlptLevel: String, lessonFilter: Int): String {
        lastAnkiLevel = jlptLevel
        lastAnkiLesson = lessonFilter
        return "水\tみず\tnước"
    }
    override fun getSearchHistory(limit: Int) = emptyList<String>()
    override fun recordSearchHistory(query: String) {}
    override fun clearSearchHistory() {}
    override fun customVocabCount() = 0
    override fun getReviewForecast(days: Int) = emptyList<DailyStat>()
    override fun getCardMaturityStats() = MaturityStats(2, 0, 0, 0)
    override fun exportBackupJson() = """{"cards":[]}"""

    override fun importBackupJson(jsonStr: String): BackupImportResult {
        if (shouldFailImport) throw IllegalArgumentException("JSON hỏng")
        return BackupImportResult(cardsMerged = 2, cardsUpdated = 1, logsAdded = 3, settingsUpdated = 0)
    }

    override fun importLegacyProgressJson(jsonStr: String) = 1
    override fun getSetting(key: String): String? = settings[key]
    override fun setSetting(key: String, value: String) { settings[key] = value }
    override fun close() {}
}

@OptIn(ExperimentalCoroutinesApi::class)
class KotoJpViewModelTest {
    private val testDispatcher = StandardTestDispatcher()

    @Before
    fun setup() {
        Dispatchers.setMain(testDispatcher)
    }

    @After
    fun tearDown() {
        Dispatchers.resetMain()
    }

    @Test
    fun flashcardSession_hoistedInViewModel_flipRateUndo() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        assertTrue(vm.ui.value.ready)
        assertEquals(0, vm.ui.value.flashcardSession.index)
        assertFalse(vm.ui.value.flashcardSession.flipped)

        vm.flipFlashcard(100L)
        assertTrue(vm.ui.value.flashcardSession.flipped)

        vm.rateCurrentFlashcard(ReviewRating.GOOD, 500L, 600L)
        advanceUntilIdle()
        assertEquals(1, vm.ui.value.flashcardSession.index)
        assertEquals(1, vm.ui.value.flashcardSession.sessionTotal)
        assertEquals(1, vm.ui.value.flashcardSession.sessionCorrect)
        assertTrue(vm.ui.value.canUndoReview)

        vm.undoFlashcardReview(700L)
        advanceUntilIdle()
        assertEquals(0, vm.ui.value.flashcardSession.index)
        assertEquals(0, vm.ui.value.flashcardSession.sessionTotal)
        assertEquals(0, vm.ui.value.flashcardSession.sessionCorrect)
        assertTrue(vm.ui.value.flashcardSession.flipped)
        assertFalse(vm.ui.value.canUndoReview)
    }

    @Test
    fun toggleFavorite_preservesActiveDictSourceAndLessonFilters() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        vm.quickLookupDict("mizu", sourceFilter = 1, lessonFilter = 12, limit = 100, immediate = true)
        advanceUntilIdle()
        assertEquals(1, repo.lastLookupSource)
        assertEquals(12, repo.lastLookupLesson)

        vm.toggleFavorite("v1")
        advanceUntilIdle()
        assertEquals(1, repo.lastLookupSource)
        assertEquals(12, repo.lastLookupLesson)
        assertEquals(1, vm.ui.value.activeDictSourceFilter)
        assertEquals(12, vm.ui.value.activeDictLessonFilter)
    }

    @Test
    fun importBackupJson_reportsSuccessAndErrorStates() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        vm.importBackupJson("""{"cards":[]}""")
        advanceUntilIdle()
        assertFalse(vm.ui.value.backupIsError)
        assertTrue(vm.ui.value.backupStatus.contains("1 thẻ"))

        repo.shouldFailImport = true
        vm.importBackupJson("""{"cards":[]}""")
        advanceUntilIdle()
        assertTrue(vm.ui.value.backupIsError)
        assertTrue(vm.ui.value.backupStatus.contains("JSON hỏng"))
    }

    @Test
    fun savedStateHandle_restoresFlashcardSessionAndDictFilters() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val handle = SavedStateHandle()
        val vm1 = KotoJpViewModel(Application(), repo, testDispatcher, handle)
        advanceUntilIdle()

        vm1.quickLookupDict("", sourceFilter = 1, lessonFilter = 1, limit = 100, immediate = true)
        vm1.flipFlashcard(10L)
        vm1.rateCurrentFlashcard(ReviewRating.GOOD, 300L, 400L)
        advanceUntilIdle()

        // Simulate process recreation with the same SavedStateHandle
        val vm2 = KotoJpViewModel(Application(), repo, testDispatcher, handle)
        advanceUntilIdle()
        assertEquals(1, vm2.ui.value.flashcardSession.index)
        assertEquals(1, vm2.ui.value.flashcardSession.sessionTotal)
        assertEquals(1, vm2.ui.value.flashcardSession.sessionCorrect)
        assertEquals(1, vm2.ui.value.activeDictSourceFilter)
        assertEquals(1, vm2.ui.value.activeDictLessonFilter)
    }

    @Test
    fun errorSurfacing_populatesAndClearsSnackbarMessage() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        repo.shouldFailFavorite = true
        vm.toggleFavorite("v1")
        advanceUntilIdle()
        assertTrue(!vm.ui.value.snackbarMessage.isNullOrBlank())

        vm.clearSnackbar()
        assertEquals(null, vm.ui.value.snackbarMessage)
    }

    @Test
    fun searchGrammar_updatesUiStateByLevelAndQuery() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        assertEquals(2, vm.ui.value.grammarEntries.size)
        vm.searchGrammar("", "N5")
        advanceUntilIdle()
        assertEquals(1, vm.ui.value.grammarEntries.size)
        assertEquals("〜てから", vm.ui.value.grammarEntries[0].pattern)
    }

    @Test
    fun rateCurrentFlashcard_ignoresDoubleTapOnUnflippedCard() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        // Rating before flipping is ignored
        vm.rateCurrentFlashcard(ReviewRating.GOOD, 100L, 200L)
        advanceUntilIdle()
        assertEquals(0, vm.ui.value.flashcardSession.index)
        assertEquals(0, vm.ui.value.flashcardSession.sessionTotal)

        // Flip then double-rate: only the first rating advances
        vm.flipFlashcard(200L)
        vm.rateCurrentFlashcard(ReviewRating.GOOD, 300L, 400L)
        vm.rateCurrentFlashcard(ReviewRating.EASY, 10L, 410L)
        advanceUntilIdle()
        assertEquals(1, vm.ui.value.flashcardSession.index)
        assertEquals(1, vm.ui.value.flashcardSession.sessionTotal)
    }

    @Test
    fun importBackupJson_routesLegacyContainingCardsSubstringProperly() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        // Top-level object has no "cards" key, only a string value mentioning "cards"
        vm.importBackupJson("""{"note":"my \"cards\" progress","v1":true}""")
        advanceUntilIdle()
        assertFalse(vm.ui.value.backupIsError)
        assertTrue(vm.ui.value.backupStatus.contains("tiến độ cũ"))
    }

    @Test
    fun importBackupJson_reloadsSyncedSettingsAndUndoState() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        vm.flipFlashcard(100L)
        vm.rateCurrentFlashcard(ReviewRating.GOOD, 200L, 300L)
        advanceUntilIdle()
        assertTrue(vm.ui.value.canUndoReview)

        // Simulate synced settings written into DB by importBackupJson and undo cleared
        repo.settings["daily_goal"] = "30"
        repo.settings["onboarding_done"] = "true"
        repo.settings["show_romaji"] = "false"
        repo.settings["fsrs_retention"] = "0.95"
        repo.settings["new_cards_per_day"] = "15"
        repo.settings["auto_speak_on_flip"] = "false"
        repo.canUndo = false

        vm.importBackupJson("""{"cards":[]}""")
        advanceUntilIdle()
        assertEquals(30, vm.ui.value.dailyGoal)
        assertTrue(vm.ui.value.onboardingDone)
        assertFalse(vm.ui.value.showRomaji)
        assertEquals(0.95, vm.ui.value.fsrsRetention, 0.0001)
        assertEquals(15, vm.ui.value.newCardsPerDay)
        assertFalse(vm.ui.value.autoSpeakOnFlip)
        assertFalse(vm.ui.value.canUndoReview)
    }

    @Test
    fun v5TargetJlptLevel_andLevelFilters_workEndToEnd() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        vm.setTargetJlptLevel("n4", markOnboardingDone = true)
        advanceUntilIdle()
        assertEquals("N4", vm.ui.value.targetJlptLevel)
        assertEquals("N4", vm.ui.value.activePracticeLevelFilter)
        assertEquals("N4", repo.settings["target_jlpt_level"])
        assertTrue(vm.ui.value.onboardingDone)

        vm.setPracticeLevelFilter("N5")
        advanceUntilIdle()
        assertEquals("N5", repo.lastDueLevel)
        assertEquals(2, vm.ui.value.dueCards.size)

        vm.quickLookupDict("mizu", sourceFilter = 1, lessonFilter = -1, limit = 100, immediate = true, jlptLevel = "N3")
        advanceUntilIdle()
        assertEquals("N3", repo.lastLookupLevel)
        vm.toggleFavorite("v1")
        advanceUntilIdle()
        assertEquals("N3", repo.lastLookupLevel)
    }

    @Test
    fun v5GrammarMastery_kana_reminderTime_andAnkiExport() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        assertEquals(1, vm.ui.value.kanaHiragana.size)
        assertEquals(1, vm.ui.value.kanaKatakana.size)

        vm.toggleGrammarMastered("gr_n5_001")
        advanceUntilIdle()
        assertTrue("gr_n5_001" in vm.ui.value.masteredGrammarIds)

        vm.toggleGrammarMastered("gr_n5_001")
        advanceUntilIdle()
        assertFalse("gr_n5_001" in vm.ui.value.masteredGrammarIds)

        vm.setReminderTime(21, 30)
        advanceUntilIdle()
        assertEquals(21, vm.ui.value.reminderHour)
        assertEquals(30, vm.ui.value.reminderMinute)
        assertEquals("21", repo.settings["reminder_hour"])
        assertEquals("30", repo.settings["reminder_minute"])

        val tsv = vm.exportAnkiTsv("N5", -1)
        assertEquals("N5", repo.lastAnkiLevel)
        assertTrue(tsv.orEmpty().contains("水"))
    }

    @Test
    fun v5Day0HeroCopy_andReminderDelayCalculation() {
        val day0 = resolveHomeHeroCopy(dueCount = 0, reviewedToday = 0, dailyGoal = 20)
        assertEquals("Sẵn sàng bắt đầu buổi học hôm nay!", day0.title)
        assertEquals("Bắt đầu học", day0.ctaLabel)

        val clearedDue = resolveHomeHeroCopy(dueCount = 0, reviewedToday = 5, dailyGoal = 20)
        assertEquals("Đã ôn hết thẻ đến hạn!", clearedDue.title)

        val goalDone = resolveHomeHeroCopy(dueCount = 0, reviewedToday = 20, dailyGoal = 20)
        assertEquals("Hoàn thành mục tiêu hôm nay!", goalDone.title)

        val hasDue = resolveHomeHeroCopy(dueCount = 8, reviewedToday = 2, dailyGoal = 20)
        assertEquals("Còn 8 thẻ đến giờ ôn", hasDue.title)
        assertEquals("Ôn ngay", hasDue.ctaLabel)

        val morning = LocalDateTime.of(2026, 12, 26, 18, 0, 0)
        val sameDayMs = SrsReminderWorker.computeInitialDelayMs(20, 0, morning)
        assertEquals(2L * 60L * 60L * 1000L, sameDayMs)

        val late = LocalDateTime.of(2026, 12, 26, 20, 0, 0)
        val nextDayMs = SrsReminderWorker.computeInitialDelayMs(20, 0, late)
        assertEquals(24L * 60L * 60L * 1000L, nextDayMs)
    }

    @Test
    fun v43SingleGithubApk_selfUpdaterAlwaysEnabled() {
        assertTrue(BuildConfig.ENABLE_SELF_UPDATER)
    }

    @Test
    fun phase3KanjiSrs_levelProgress_andExamHistoryPersistence() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        assertEquals(5, vm.ui.value.allLevelProgress.size)
        assertEquals(666, vm.ui.value.levelProgress?.vocabTotal)
        assertEquals(4, vm.ui.value.dailyPlan?.kanjiDue)
        assertEquals(1, vm.ui.value.dailyPlan?.kanjiReviewedToday)

        vm.loadKanjiByLevel("N4")
        advanceUntilIdle()
        assertEquals("N4", vm.ui.value.activeKanjiLevelFilter)
        assertEquals("N4", vm.ui.value.kanjiEntries.firstOrNull()?.info?.jlpt)

        vm.submitKanjiReview("日", ReviewRating.GOOD, 88, 1_500L)
        advanceUntilIdle()
        assertEquals(Triple("日", ReviewRating.GOOD, 88), repo.kanjiReviewsSubmitted.first())

        val qs = listOf(ExamQuestion("e1", "moji_goi", "v1", "水?", "", "", listOf("nước", "lửa", "đất", "gió"), 0, ""))
        val graded = vm.gradeJlptMockExam("N5", "quick", qs, listOf(0))
        advanceUntilIdle()
        assertEquals(true, graded?.passed)
        assertEquals(1, vm.ui.value.examHistory.size)
        assertEquals(100, vm.ui.value.examHistory.first().totalScore)

        vm.setTargetJlptLevel("N3")
        advanceUntilIdle()
        assertEquals("N3", repo.lastDailyPlanLevel)
        assertEquals("N3", vm.ui.value.levelProgress?.level)
    }

    @Test
    fun v42TwoWayCloudSyncHelper_mergesWithoutOverwritingAndHandlesEncryption() {
        var writtenName = ""
        var writtenBody = ""
        var receivedExisting: String? = null

        val plainRes = AutoBackupManager.performTwoWaySync(
            readExisting = { AutoBackupManager.RemoteBackupFile(AutoBackupManager.AUTO_BACKUP_FILENAME, """{"cards":[{"id":"remote"}]}""") },
            mergeAndExport = { existing, pass ->
                receivedExisting = existing
                assertEquals(null, pass)
                CloudSyncOutcome("""{"cards":[{"id":"remote"},{"id":"local"}]}""", 2, 1, 1, 0, 0, true)
            },
            writeMerged = { name, body ->
                writtenName = name
                writtenBody = body
            },
            passphrase = ""
        )
        assertTrue(plainRes.isSuccess)
        assertTrue(receivedExisting.orEmpty().contains("remote"))
        assertEquals(AutoBackupManager.AUTO_BACKUP_FILENAME, writtenName)
        assertTrue(writtenBody.contains("local") && writtenBody.contains("remote"))

        val missingPass = AutoBackupManager.performTwoWaySync(
            readExisting = { AutoBackupManager.RemoteBackupFile(AutoBackupManager.AUTO_BACKUP_ENC_FILENAME, "KOTOENC1:deadbeef") },
            mergeAndExport = { _, _ -> throw AssertionError("Must not merge without passphrase") },
            writeMerged = { _, _ -> throw AssertionError("Must not overwrite encrypted backup") },
            passphrase = ""
        )
        assertTrue(missingPass.isFailure)

        val encRes = AutoBackupManager.performTwoWaySync(
            readExisting = { AutoBackupManager.RemoteBackupFile(AutoBackupManager.AUTO_BACKUP_ENC_FILENAME, "KOTOENC1:deadbeef") },
            mergeAndExport = { _, pass ->
                assertEquals("secret123", pass)
                CloudSyncOutcome("KOTOENC1:merged", 1, 1, 0, 1, 1, true)
            },
            writeMerged = { name, body ->
                writtenName = name
                writtenBody = body
            },
            passphrase = "secret123"
        )
        assertTrue(encRes.isSuccess)
        assertEquals(AutoBackupManager.AUTO_BACKUP_ENC_FILENAME, writtenName)
        assertEquals("KOTOENC1:merged", writtenBody)
    }

    @Test
    fun v42GrammarSrs_reading_placement_mockExam_andAdvancedSrsToggle() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        assertEquals(2, vm.ui.value.dailyPlan?.streakFreezes)
        assertEquals(2, vm.ui.value.grammarDueCount)
        assertEquals(1, vm.ui.value.readingPassages.size)

        vm.generateGrammarQuiz("N5", 10, mode = "fill_blank")
        assertEquals("fill_blank", repo.lastGrammarQuizMode)

        vm.submitGrammarReview("gr_n5_001", ReviewRating.GOOD, 2_000L)
        advanceUntilIdle()
        assertEquals(1, repo.grammarReviewsSubmitted)

        vm.submitReadingResult("read_n5_01", 2, 2)
        advanceUntilIdle()
        assertEquals(Triple("read_n5_01", 2, 2), repo.readingResultsSubmitted.first())

        val placementQs = vm.generatePlacementTest()
        val placement = vm.evaluatePlacementTest(placementQs, listOf(0))
        assertEquals("N4", placement?.recommendedLevel)

        val exam = vm.generateJlptMockExam("N5", "quick")
        val examResult = vm.evaluateJlptMockExam("N5", exam?.questions.orEmpty(), listOf(0))
        assertEquals(true, examResult?.passed)

        vm.addWrongVocabToSrs(listOf("v2"))
        advanceUntilIdle()
        assertTrue(vm.ui.value.snackbarMessage.orEmpty().contains("1 từ sai"))

        assertFalse(vm.ui.value.advancedSrsExpanded)
        vm.toggleAdvancedSrsExpanded()
        advanceUntilIdle()
        assertTrue(vm.ui.value.advancedSrsExpanded)
        assertEquals("1", repo.settings["advanced_srs_expanded"])

        DiagnosticLogger.clearForTest()
        DiagnosticLogger.log("Test", "sample diagnostic content://com.android.provider/file key=secret123 /data/user/0/app/db")
        val diag = vm.buildDiagnosticLogExport()
        assertTrue(diag.contains("sample diagnostic"))
        assertTrue(diag.contains("dist=github-apk"))
        assertFalse(diag.contains("secret123"))
        assertFalse(diag.contains("/data/user/0/app/db"))
        assertTrue(diag.contains("content://<redacted>"))
    }

    @Test
    fun undoFlashcardReview_ignoresStaleSessionAfterReload() = runTest(testDispatcher) {
        val repo = FakeKotoRepository()
        val vm = KotoJpViewModel(Application(), repo, testDispatcher)
        advanceUntilIdle()

        vm.flipFlashcard()
        vm.rateCurrentFlashcard(ReviewRating.GOOD, 1_000L)
        advanceUntilIdle()
        assertTrue(vm.ui.value.canUndoReview)
        assertEquals(1, vm.ui.value.flashcardSession.index)

        // Queue undo, then reload a fresh session before undo runs on ioDispatcher
        vm.undoFlashcardReview()
        vm.loadDueCards(-1, "N5")
        advanceUntilIdle()

        // New session must stay at index 0 with undo cleared
        assertEquals(0, vm.ui.value.flashcardSession.index)
        assertFalse(vm.ui.value.canUndoReview)
    }

    @Test
    fun autoBackupManager_detectsKotoEnc1AndKotoEnc2() {
        assertTrue(AutoBackupManager.isEncryptedContent("KOTOENC1:abc"))
        assertTrue(AutoBackupManager.isEncryptedContent("  KOTOENC2:xyz"))
        assertFalse(AutoBackupManager.isEncryptedContent("""{"cards":[]}"""))
    }
}
