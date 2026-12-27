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
import uniffi.kotojp_core.DailyStat
import uniffi.kotojp_core.DashboardStats
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.GrammarEntry
import uniffi.kotojp_core.KanaItem
import uniffi.kotojp_core.KanjiInfo
import uniffi.kotojp_core.LessonSummary
import uniffi.kotojp_core.MaturityStats
import uniffi.kotojp_core.QuickLookupResult
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.SrsCardRecord
import uniffi.kotojp_core.VocabEntry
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
        val all = listOf(
            GrammarEntry("gr_n5_001", "N5", "〜てから", "~te kara", "sau khi", "V-て + から", "desc", "ex1", "vi1", "", ""),
            GrammarEntry("gr_n3_001", "N3", "〜おかげで", "~okage de", "nhờ có", "N + おかげで", "desc", "ex2", "vi2", "", "")
        )
        return all.filter { (levelFilter.isBlank() || it.level == levelFilter) && (query.isBlank() || it.pattern.contains(query) || it.meaningVi.contains(query, ignoreCase = true)) }
    }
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
}
