package vn.kotojp.app

import android.app.Application
import android.speech.tts.TextToSpeech
import androidx.glance.appwidget.updateAll
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.SavedStateHandle
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import uniffi.kotojp_core.ConjugationRow
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.ExamQuestion
import uniffi.kotojp_core.ExamResult
import uniffi.kotojp_core.ExamSession
import uniffi.kotojp_core.GrammarCardEntry
import uniffi.kotojp_core.KanjiCardEntry
import uniffi.kotojp_core.KanjiInfo
import uniffi.kotojp_core.PlacementResult
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReadingPassageDetail
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.RubySegment
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.VocabEntry
import vn.kotojp.app.data.CoreKotoRepository
import vn.kotojp.app.data.DiagnosticLogger
import vn.kotojp.app.data.KotoCoreInitializer
import vn.kotojp.app.data.KotoRepository
import vn.kotojp.app.state.FlashcardSessionState
import vn.kotojp.app.state.UiState
import vn.kotojp.app.sync.SyncQrParams
import vn.kotojp.app.update.ApkInstaller
import vn.kotojp.app.widget.KotoJpWidget
import vn.kotojp.app.worker.SrsReminderWorker
import java.io.File
import java.util.Locale

class KotoJpViewModel : AndroidViewModel, TextToSpeech.OnInitListener {
    @Volatile
    private var repo: KotoRepository? = null
    private val ioDispatcher: CoroutineDispatcher
    private val savedStateHandle: SavedStateHandle
    private val skipPlatformInit: Boolean
    private var tts: TextToSpeech? = null
    @Volatile
    private var ttsReady = false
    private var initJob: Job? = null
    private val reviewMutex = Mutex()

    private val _ui = MutableStateFlow(UiState())
    val ui: StateFlow<UiState> = _ui.asStateFlow()

    private val updater: UpdaterController
    private val syncBackup: SyncBackupController
    private val practice: PracticeController
    private val content: StudyContentController

    constructor(app: Application, savedStateHandle: SavedStateHandle) : super(app) {
        this.ioDispatcher = Dispatchers.IO
        this.savedStateHandle = savedStateHandle
        this.skipPlatformInit = false
        this.updater = createUpdaterController()
        this.syncBackup = createSyncBackupController()
        this.practice = createPracticeController()
        this.content = createContentController()
        ApkInstaller.cleanupUpdateCache(app)
        tts = TextToSpeech(app, this)
        initCore()
    }

    internal constructor(
        app: Application,
        repository: KotoRepository,
        ioDispatcher: CoroutineDispatcher = Dispatchers.IO,
        savedStateHandle: SavedStateHandle = SavedStateHandle()
    ) : super(app) {
        this.repo = repository
        this.ioDispatcher = ioDispatcher
        this.savedStateHandle = savedStateHandle
        this.skipPlatformInit = true
        this.updater = createUpdaterController()
        this.syncBackup = createSyncBackupController()
        this.practice = createPracticeController()
        this.content = createContentController()
        hydrateFromRepository(repository)
    }

    private fun createUpdaterController() = UpdaterController(
        appProvider = { getApplication() },
        scope = viewModelScope,
        ioDispatcher = ioDispatcher,
        ui = _ui,
        repoProvider = { repo },
        reportError = ::reportError
    )

    private fun createSyncBackupController() = SyncBackupController(
        appProvider = { getApplication() },
        scope = viewModelScope,
        ioDispatcher = ioDispatcher,
        skipPlatformInit = skipPlatformInit,
        ui = _ui,
        repoProvider = { repo },
        reviewMutex = reviewMutex,
        activeGrammarLevelProvider = { content.activeGrammarLevelFilter },
        refreshStatsOnly = ::refreshStatsOnly,
        refreshStatsAndSearch = { r ->
            refreshStatsOnly(r)
            content.refreshSearch(r)
        },
        updateWidgetSafe = ::updateWidgetSafe,
        reportError = ::reportError
    )

    private fun createPracticeController() = PracticeController(
        scope = viewModelScope,
        ioDispatcher = ioDispatcher,
        savedStateHandle = savedStateHandle,
        ui = _ui,
        repoProvider = { repo },
        reviewMutex = reviewMutex,
        speak = { text, slow -> speak(text, slow) },
        refreshStatsOnly = ::refreshStatsOnly,
        updateWidgetSafe = ::updateWidgetSafe,
        triggerAutoBackup = { r -> syncBackup.triggerAutoBackup(r) },
        reportError = ::reportError
    )

    private fun createContentController() = StudyContentController(
        scope = viewModelScope,
        ioDispatcher = ioDispatcher,
        savedStateHandle = savedStateHandle,
        ui = _ui,
        repoProvider = { repo },
        reviewMutex = reviewMutex,
        refreshStatsOnly = ::refreshStatsOnly,
        updateWidgetSafe = ::updateWidgetSafe,
        triggerAutoBackup = { r -> syncBackup.triggerAutoBackup(r) },
        reportError = ::reportError
    )

    private fun reportError(tag: String, userMessage: String?, e: Exception) {
        runCatching { android.util.Log.w("KotoJpViewModel", "$tag: ${e.message}", e) }
        if (userMessage != null) _ui.update { it.copy(snackbarMessage = userMessage) }
    }

    fun clearSnackbar() = _ui.update { it.copy(snackbarMessage = null) }

    companion object {
        private val VALID_TARGET_LEVELS = setOf("BEGINNER", "N5", "N4", "N3", "N2", "N1", "ALL")

        internal fun normalizeTargetLevel(raw: String?): String {
            val clean = raw?.trim()?.uppercase(Locale.ROOT).orEmpty()
            return if (clean in VALID_TARGET_LEVELS) clean else "ALL"
        }

        internal fun scopeLevelForQuery(targetJlptLevel: String): String = when (targetJlptLevel) {
            "N5", "N4", "N3", "N2", "N1" -> targetJlptLevel
            "BEGINNER" -> "N5"
            else -> ""
        }
    }

    fun retryInit() {
        if (skipPlatformInit) {
            repo?.let { hydrateFromRepository(it) }
            return
        }
        if (initJob?.isActive == true) return
        _ui.update { it.copy(ready = false, initError = null) }
        initCore()
    }

    private fun initCore() {
        val app = getApplication<Application>()
        if (initJob?.isActive == true) return
        initJob = viewModelScope.launch(ioDispatcher) {
            try {
                val coroutineCtx = currentCoroutineContext()
                val opened = KotoCoreInitializer.openAndSeed(app, isCancelled = { !coroutineCtx.isActive })
                if (!coroutineCtx.isActive) {
                    runCatching { opened.close() }
                    return@launch
                }
                val wrapped = CoreKotoRepository(opened)
                repo = wrapped
                loadInitialState(wrapped, scheduleWorkers = true)
            } catch (e: CancellationException) {
                throw e
            } catch (e: UnsatisfiedLinkError) {
                runCatching { android.util.Log.w("KotoJpViewModel", "native lib load failed", e) }
                _ui.update { it.copy(ready = false, initError = "Thiếu thư viện lõi KotoJP trên thiết bị này.") }
            } catch (e: Exception) {
                _ui.update { it.copy(ready = false, initError = e.message ?: "Không thể khởi tạo dữ liệu học tập.") }
            }
        }
    }

    private fun hydrateFromRepository(r: KotoRepository) {
        viewModelScope.launch(ioDispatcher) {
            try {
                loadInitialState(r, scheduleWorkers = false)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update { it.copy(ready = false, initError = e.message) }
            }
        }
    }

    private fun loadInitialState(r: KotoRepository, scheduleWorkers: Boolean) {
        val dark = (r.getSetting("theme_mode")
            ?: r.getSetting("dark_mode")?.let { if (it == "true") "dark" else "light" }) == "dark"
        val dailyGoal = r.getSetting("daily_goal")?.toIntOrNull()?.takeIf { it > 0 } ?: 20
        val targetJlptLevel = normalizeTargetLevel(r.getSetting("target_jlpt_level"))
        val onboardingDone = r.getSetting("onboarding_done") == "true"
        val showRomaji = r.getSetting("show_romaji") != "false"
        val remindersEnabled = r.getSetting("reminders_enabled").let { it != "false" && it != "0" }
        val reminderHour = r.getSetting("reminder_hour")?.toIntOrNull()?.takeIf { it in 0..23 } ?: SrsReminderWorker.DEFAULT_HOUR
        val reminderMinute = r.getSetting("reminder_minute")?.toIntOrNull()?.takeIf { it in 0..59 } ?: SrsReminderWorker.DEFAULT_MINUTE
        val autoBackupTreeUri = r.getSetting("auto_backup_tree_uri").orEmpty()
        val cloudSyncEncrypted = r.getSetting("cloud_sync_encrypted").let { it == "true" || it == "1" }
        val advancedSrsExpanded = r.getSetting("advanced_srs_expanded").let { it == "true" || it == "1" }
        val fsrsRetention = r.getSetting("fsrs_retention")?.toDoubleOrNull()?.takeIf { it in 0.75..0.97 } ?: 0.90
        val newCardsPerDay = r.getSetting("new_cards_per_day")?.toIntOrNull()?.takeIf { it > 0 } ?: 20
        val autoSpeakOnFlip = r.getSetting("auto_speak_on_flip") != "false"

        val savedSourceFilter = savedStateHandle.get<Int>(StudyContentController.KEY_DICT_SOURCE_FILTER) ?: 0
        val savedLessonFilter = savedStateHandle.get<Int>(StudyContentController.KEY_DICT_LESSON_FILTER) ?: -1
        val savedDictLevelFilter = savedStateHandle.get<String>(StudyContentController.KEY_DICT_LEVEL_FILTER) ?: ""
        val scopedTarget = scopeLevelForQuery(targetJlptLevel)
        val savedPracticeLevel = savedStateHandle.get<String>(PracticeController.KEY_ACTIVE_PRACTICE_LEVEL_FILTER) ?: scopedTarget
        val pendingLesson = practice.pendingInitialLesson
        practice.pendingInitialLesson = null
        val savedActiveLesson = pendingLesson ?: (savedStateHandle.get<Int>(PracticeController.KEY_ACTIVE_LESSON_FILTER) ?: -1)
        if (pendingLesson != null) savedStateHandle[PracticeController.KEY_ACTIVE_LESSON_FILTER] = pendingLesson
        content.lastSourceFilter = savedSourceFilter
        content.lastLessonFilter = savedLessonFilter
        content.lastLevelFilter = savedDictLevelFilter

        val kanjiInitLevel = scopedTarget.ifBlank { "N5" }
        val stats = r.getDashboardStats()
        val dailyPlan = r.getDailyPlanStatusForLevel(scopedTarget) ?: r.getDailyPlanStatus()
        val levelProgress = r.getLevelProgressSummary(kanjiInitLevel)
        val allLevelProgress = r.getAllLevelProgress()
        val lessons = r.getLessonSummaries()
        val kanjiEntries = r.listKanjiByLevel(kanjiInitLevel, 500)
        val grammarEntries = r.searchGrammar("", "", 500)
        val masteredGrammarIds = r.listMasteredGrammarIds().toSet()
        val grammarDueCount = r.grammarDueCount("")
        val readingPassages = r.listReadingPassages("", 200)
        val examHistory = r.getExamHistory("", 20)
        val kanaHiragana = r.listKanaChart("hiragana")
        val kanaKatakana = r.listKanaChart("katakana")
        val customCount = r.customVocabCount()
        val forecast = r.getReviewForecast(14)
        val maturity = r.getCardMaturityStats()
        val dictRes = r.quickLookupWithLevel("", savedSourceFilter, savedLessonFilter, savedDictLevelFilter, 100, 0)
        val history = r.getSearchHistory(10)
        val due = if (savedActiveLesson > 0) {
            r.getDueCards(savedActiveLesson, 25, 45).ifEmpty { r.getLessonPracticeCards(savedActiveLesson, 40) }
        } else {
            r.getDueCardsByLevel(savedPracticeLevel, -1, newCardsPerDay, 40)
        }
        val restoredSession = if (pendingLesson != null) {
            FlashcardSessionState().also { practice.persistFlashcardSession(it) }
        } else {
            FlashcardSessionState(
                index = (savedStateHandle.get<Int>(PracticeController.KEY_FLASHCARD_INDEX) ?: 0).coerceIn(0, due.size),
                flipped = savedStateHandle.get<Boolean>(PracticeController.KEY_FLASHCARD_FLIPPED) ?: false,
                sessionTotal = (savedStateHandle.get<Int>(PracticeController.KEY_FLASHCARD_TOTAL) ?: 0).coerceAtLeast(0),
                sessionCorrect = (savedStateHandle.get<Int>(PracticeController.KEY_FLASHCARD_CORRECT) ?: 0).coerceAtLeast(0)
            )
        }
        val leeches = r.getLeechWords(30)

        _ui.update {
            it.copy(
                ready = true,
                initError = null,
                darkMode = dark,
                dailyGoal = dailyGoal,
                targetJlptLevel = targetJlptLevel,
                onboardingDone = onboardingDone,
                showRomaji = showRomaji,
                remindersEnabled = remindersEnabled,
                reminderHour = reminderHour,
                reminderMinute = reminderMinute,
                autoBackupTreeUri = autoBackupTreeUri,
                cloudSyncEncrypted = cloudSyncEncrypted,
                advancedSrsExpanded = advancedSrsExpanded,
                fsrsRetention = fsrsRetention,
                newCardsPerDay = newCardsPerDay,
                autoSpeakOnFlip = autoSpeakOnFlip,
                stats = stats,
                dailyPlan = dailyPlan,
                levelProgress = levelProgress,
                allLevelProgress = allLevelProgress,
                lessons = lessons,
                kanjiEntries = kanjiEntries,
                activeKanjiLevelFilter = kanjiInitLevel,
                grammarEntries = grammarEntries,
                masteredGrammarIds = masteredGrammarIds,
                grammarDueCount = grammarDueCount,
                readingPassages = readingPassages,
                examHistory = examHistory,
                kanaHiragana = kanaHiragana,
                kanaKatakana = kanaKatakana,
                customVocabCount = customCount,
                forecast14d = forecast,
                maturity = maturity,
                activeDictSourceFilter = savedSourceFilter,
                activeDictLessonFilter = savedLessonFilter,
                activeDictLevelFilter = savedDictLevelFilter,
                dictEntries = dictRes.entries,
                dictDeinflections = dictRes.deinflections,
                searchHistory = history,
                dueCards = due,
                activeLessonFilter = savedActiveLesson,
                activePracticeLevelFilter = savedPracticeLevel,
                flashcardSession = restoredSession,
                leechWords = leeches
            )
        }
        if (scheduleWorkers) {
            val app = getApplication<Application>()
            if (remindersEnabled) SrsReminderWorker.scheduleDaily(app, reminderHour, reminderMinute, replace = false)
            else SrsReminderWorker.cancelDaily(app)
            if (autoBackupTreeUri.isNotBlank() && (!cloudSyncEncrypted || !syncBackup.cloudSyncPassphrase.isNullOrBlank())) {
                syncBackup.triggerAutoBackup(r, force = true, silentIfEncrypted = true)
            }
            updater.maybeCheckPassively(r)
        }
    }

    private fun refreshStatsOnly(r: KotoRepository) {
        val scoped = scopeLevelForQuery(_ui.value.targetJlptLevel)
        val progressLevel = scoped.ifBlank { "N5" }
        _ui.update {
            it.copy(
                stats = r.getDashboardStats(),
                dailyPlan = r.getDailyPlanStatusForLevel(scoped) ?: r.getDailyPlanStatus(),
                levelProgress = r.getLevelProgressSummary(progressLevel),
                allLevelProgress = r.getAllLevelProgress(),
                lessons = r.getLessonSummaries(),
                customVocabCount = r.customVocabCount(),
                forecast14d = r.getReviewForecast(14),
                maturity = r.getCardMaturityStats(),
                leechWords = r.getLeechWords(30),
                grammarDueCount = r.grammarDueCount(content.activeGrammarLevelFilter),
                readingPassages = r.listReadingPassages("", 200),
                examHistory = r.getExamHistory("", 20)
            )
        }
    }

    override fun onInit(status: Int) {
        if (status == TextToSpeech.SUCCESS) {
            val res = tts?.setLanguage(Locale.JAPANESE)
            val ok = res != TextToSpeech.LANG_MISSING_DATA && res != TextToSpeech.LANG_NOT_SUPPORTED
            ttsReady = ok
            _ui.update { it.copy(ttsMissingVoice = !ok) }
        } else {
            ttsReady = false
            _ui.update { it.copy(ttsMissingVoice = true) }
        }
    }

    fun dismissTtsNotice() = _ui.update { it.copy(ttsNoticeDismissed = true) }
    fun speak(text: String, slow: Boolean = false) = speakWithRate(text, if (slow) 0.7f else 0.95f)

    fun speakWithRate(text: String, rate: Float) {
        if (text.isBlank()) return
        if (!ttsReady) {
            _ui.update { it.copy(ttsMissingVoice = true, ttsNoticeDismissed = false) }
            return
        }
        tts?.setSpeechRate(rate.coerceIn(0.6f, 1.3f))
        tts?.speak(text, TextToSpeech.QUEUE_FLUSH, null, "koto_${System.currentTimeMillis()}")
    }

    private fun updateSetting(key: String, value: String, errMsg: String? = null) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try { r.setSetting(key, value) }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setSetting:$key", errMsg, e) }
        }
    }

    fun toggleDarkMode() {
        val next = !_ui.value.darkMode
        _ui.update { it.copy(darkMode = next) }
        updateSetting("theme_mode", if (next) "dark" else "light", "Không thể lưu giao diện.")
    }

    fun setDailyGoal(goal: Int) {
        val cleanGoal = goal.coerceAtLeast(5)
        _ui.update { it.copy(dailyGoal = cleanGoal, onboardingDone = true) }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                r.setSetting("daily_goal", cleanGoal.toString())
                r.setSetting("onboarding_done", "true")
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setDailyGoal", "Không thể lưu mục tiêu ngày.", e) }
        }
    }

    fun toggleShowRomaji() {
        val next = !_ui.value.showRomaji
        _ui.update { it.copy(showRomaji = next) }
        updateSetting("show_romaji", if (next) "true" else "false", "Không thể lưu tùy chọn Romaji.")
    }

    fun setRemindersEnabled(enabled: Boolean) {
        _ui.update { it.copy(remindersEnabled = enabled) }
        if (!skipPlatformInit) {
            val app = getApplication<Application>()
            val cur = _ui.value
            if (enabled) SrsReminderWorker.scheduleDaily(app, cur.reminderHour, cur.reminderMinute, replace = true)
            else SrsReminderWorker.cancelDaily(app)
        }
        updateSetting("reminders_enabled", if (enabled) "true" else "false", "Không thể lưu cài đặt nhắc nhở.")
    }

    fun setReminderTime(hour: Int, minute: Int) {
        val cleanH = hour.coerceIn(0, 23)
        val cleanM = minute.coerceIn(0, 59)
        _ui.update { it.copy(reminderHour = cleanH, reminderMinute = cleanM) }
        if (!skipPlatformInit && _ui.value.remindersEnabled) {
            SrsReminderWorker.scheduleDaily(getApplication(), cleanH, cleanM, replace = true)
        }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                r.setSetting("reminder_hour", cleanH.toString())
                r.setSetting("reminder_minute", cleanM.toString())
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setReminderTime", "Không thể lưu giờ nhắc ôn.", e) }
        }
    }

    fun setTargetJlptLevel(level: String, markOnboardingDone: Boolean = false) {
        val normalized = normalizeTargetLevel(level)
        val scoped = scopeLevelForQuery(normalized)
        savedStateHandle[PracticeController.KEY_ACTIVE_PRACTICE_LEVEL_FILTER] = scoped
        _ui.update {
            it.copy(
                targetJlptLevel = normalized,
                activePracticeLevelFilter = scoped,
                onboardingDone = if (markOnboardingDone) true else it.onboardingDone
            )
        }
        val r = repo ?: return
        if (_ui.value.activeLessonFilter <= 0) practice.loadDueCards(-1, scoped)
        viewModelScope.launch(ioDispatcher) {
            try {
                r.setSetting("target_jlpt_level", normalized)
                if (markOnboardingDone) r.setSetting("onboarding_done", "true")
                val dailyPlan = r.getDailyPlanStatusForLevel(scoped) ?: r.getDailyPlanStatus()
                val levelProgress = r.getLevelProgressSummary(scoped.ifBlank { "N5" })
                _ui.update { it.copy(dailyPlan = dailyPlan, levelProgress = levelProgress) }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setTargetJlptLevel", "Không thể lưu cấp độ mục tiêu.", e) }
        }
    }

    fun toggleAdvancedSrsExpanded() {
        val next = !_ui.value.advancedSrsExpanded
        _ui.update { it.copy(advancedSrsExpanded = next) }
        updateSetting("advanced_srs_expanded", if (next) "1" else "0")
    }

    fun setFsrsRetention(retention: Double) {
        val clean = retention.coerceIn(0.75, 0.97)
        _ui.update { it.copy(fsrsRetention = clean) }
        updateSetting("fsrs_retention", String.format(Locale.US, "%.2f", clean), "Không thể lưu độ ghi nhớ mục tiêu.")
    }

    fun setNewCardsPerDay(count: Int) {
        val clean = count.coerceIn(5, 100)
        _ui.update { it.copy(newCardsPerDay = clean) }
        updateSetting("new_cards_per_day", clean.toString(), "Không thể lưu số thẻ mới/ngày.")
    }

    fun toggleAutoSpeakOnFlip() {
        val next = !_ui.value.autoSpeakOnFlip
        _ui.update { it.copy(autoSpeakOnFlip = next) }
        updateSetting("auto_speak_on_flip", if (next) "true" else "false", "Không thể lưu tùy chọn tự đọc.")
    }

    fun buildDiagnosticLogExport(): String {
        val st = _ui.value
        val summary = buildString {
            appendLine("App: KotoJP Android v${BuildConfig.VERSION_NAME} (${BuildConfig.VERSION_CODE}) dist=github-apk")
            appendLine("SelfUpdater: ${BuildConfig.ENABLE_SELF_UPDATER}")
            appendLine("TargetLevel: ${st.targetJlptLevel} | DailyGoal: ${st.dailyGoal}")
            appendLine("Vocab: ${st.stats?.totalVocab ?: 0} | GrammarDue: ${st.grammarDueCount} | Reading: ${st.readingPassages.size}")
            appendLine("ExamHistory: ${st.examHistory.size} | CloudSyncConfigured: ${st.autoBackupTreeUri.isNotBlank()} | EncryptedFlag: ${st.cloudSyncEncrypted}")
        }
        return DiagnosticLogger.exportText(summary)
    }

    // --- Delegated Study Content methods ---
    fun quickLookupDict(query: String, sourceFilter: Int = 0, lessonFilter: Int = -1, limit: Int = 100, immediate: Boolean = false, jlptLevel: String = content.lastLevelFilter) = content.quickLookupDict(query, sourceFilter, lessonFilter, limit, immediate, jlptLevel)
    suspend fun getVocabById(id: String): VocabEntry? = content.getVocabById(id)
    fun recordSearchQuery(query: String) = content.recordSearchQuery(query)
    fun clearSearchHistory() = content.clearSearchHistory()
    fun loadKanjiByLevel(jlptLevel: String, limit: Int = 500) = content.loadKanjiByLevel(jlptLevel, limit)
    suspend fun getDueKanjiCards(jlptLevel: String, newLimit: Int = 15, totalLimit: Int = 30): List<KanjiCardEntry> = content.getDueKanjiCards(jlptLevel, newLimit, totalLimit)
    fun submitKanjiReview(kanjiChar: String, rating: ReviewRating, strokeScore: Int, durationMs: Long) = content.submitKanjiReview(kanjiChar, rating, strokeScore, durationMs)
    fun searchGrammar(query: String, levelFilter: String = "") = content.searchGrammar(query, levelFilter)
    fun toggleGrammarMastered(grammarId: String) = content.toggleGrammarMastered(grammarId)
    suspend fun generateGrammarQuiz(levelFilter: String, count: Int = 10, mode: String = "meaning"): List<QuizQuestion> = content.generateGrammarQuiz(levelFilter, count, mode)
    suspend fun getDueGrammarCards(jlptLevel: String, newLimit: Int = 15, totalLimit: Int = 30): List<GrammarCardEntry> = content.getDueGrammarCards(jlptLevel, newLimit, totalLimit)
    suspend fun previewGrammarSchedule(grammarId: String): SchedulePreview? = content.previewGrammarSchedule(grammarId)
    fun submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Long) = content.submitGrammarReview(grammarId, rating, durationMs)
    fun loadReadingPassages(jlptLevel: String = "") = content.loadReadingPassages(jlptLevel)
    suspend fun getReadingPassage(readingId: String): ReadingPassageDetail? = content.getReadingPassage(readingId)
    fun submitReadingResult(readingId: String, score: Int, total: Int) = content.submitReadingResult(readingId, score, total)
    suspend fun exportAnkiTsv(jlptLevel: String = "", lessonFilter: Int = -1): String? = content.exportAnkiTsv(jlptLevel, lessonFilter)
    suspend fun lookupKanji(text: String): List<KanjiInfo> = content.lookupKanji(text)
    suspend fun findKanjiCompounds(ch: String): List<DictEntry> = content.findKanjiCompounds(ch)
    fun getConjugations(surface: String, reading: String, posTags: String): List<ConjugationRow> = content.getConjugations(surface, reading, posTags)
    fun convertRomajiToKana(raw: String): String = content.convertRomajiToKana(raw)
    suspend fun getUserNote(vocabId: String): String = content.getUserNote(vocabId)
    fun setUserNote(vocabId: String, note: String) = content.setUserNote(vocabId, note)
    fun mineDictEntryToSrs(dictId: String, onDone: (VocabEntry?) -> Unit = {}) = content.mineDictEntryToSrs(dictId, onDone)
    fun toggleFavorite(vocabId: String) = content.toggleFavorite(vocabId)
    fun toggleMastered(vocabId: String) = content.toggleMastered(vocabId)
    suspend fun getFurigana(v: VocabEntry): List<RubySegment> = content.getFurigana(v)

    // --- Delegated Practice / Exam methods ---
    fun loadDueCards(lessonFilter: Int = -1, jlptLevel: String = _ui.value.activePracticeLevelFilter) = practice.loadDueCards(lessonFilter, jlptLevel)
    fun setPracticeLevelFilter(jlptLevel: String) = practice.setPracticeLevelFilter(jlptLevel)
    fun loadLessonPracticeCards(lesson: Int) = practice.loadLessonPracticeCards(lesson)
    fun loadLeechCards() = practice.loadLeechCards()
    fun flipFlashcard(nowMs: Long = 0L) = practice.flipFlashcard(nowMs)
    fun rateCurrentFlashcard(rating: ReviewRating, durationMs: Long, nextShownAtMs: Long = 0L) = practice.rateCurrentFlashcard(rating, durationMs, nextShownAtMs)
    fun undoFlashcardReview(nowMs: Long = 0L) = practice.undoFlashcardReview(nowMs)
    fun restartFlashcardSession() = practice.restartFlashcardSession()
    fun shuffleRemainingDueCards(fromIndex: Int = _ui.value.flashcardSession.index) = practice.shuffleRemainingDueCards(fromIndex)
    suspend fun previewSchedule(vocabId: String): SchedulePreview? = practice.previewSchedule(vocabId)
    fun submitReview(vocabId: String, rating: ReviewRating, durationMs: Long, expectedSessionId: Int? = null) = practice.submitReview(vocabId, rating, durationMs, expectedSessionId)
    fun submitQuizAnswer(vocabId: String, isCorrect: Boolean, durationMs: Long) = practice.submitQuizAnswer(vocabId, isCorrect, durationMs)
    suspend fun generateQuiz(lesson: Int, mode: String, count: Int, jlptLevel: String = _ui.value.activePracticeLevelFilter): List<QuizQuestion> = practice.generateQuiz(lesson, mode, count, jlptLevel)
    fun addWrongVocabToSrs(vocabIds: List<String>) = practice.addWrongVocabToSrs(vocabIds)
    suspend fun generatePlacementTest(): List<ExamQuestion> = practice.generatePlacementTest()
    suspend fun evaluatePlacementTest(questions: List<ExamQuestion>, selectedIndices: List<Int>): PlacementResult? = practice.evaluatePlacementTest(questions, selectedIndices)
    suspend fun generateJlptMockExam(jlptLevel: String, preset: String): ExamSession? = practice.generateJlptMockExam(jlptLevel, preset)
    fun selectMockExamLevel(level: String) = practice.selectMockExamLevel(level)
    fun selectMockExamPreset(preset: String) = practice.selectMockExamPreset(preset)
    fun startMockExam(level: String, preset: String, nowElapsedMs: Long = android.os.SystemClock.elapsedRealtime()) = practice.startMockExam(level, preset, nowElapsedMs)
    fun answerMockExamQuestion(questionIdx: Int, optionIdx: Int) = practice.answerMockExamQuestion(questionIdx, optionIdx)
    fun setMockExamQuestionIndex(index: Int) = practice.setMockExamQuestionIndex(index)
    fun updateMockExamRemainingSecs(remainingSecs: Int) = practice.updateMockExamRemainingSecs(remainingSecs)
    fun submitMockExam() = practice.submitMockExam()
    fun markMockExamWrongAdded() = practice.markMockExamWrongAdded()
    fun resetMockExam() = practice.resetMockExam()
    suspend fun evaluateJlptMockExam(level: String, questions: List<ExamQuestion>, selectedIndices: List<Int>): ExamResult? = practice.evaluateJlptMockExam(level, questions, selectedIndices)
    suspend fun gradeJlptMockExam(level: String, preset: String, questions: List<ExamQuestion>, selectedIndices: List<Int>): ExamResult? = practice.gradeJlptMockExam(level, preset, questions, selectedIndices)

    // --- Delegated Sync & Backup methods ---
    fun setAutoBackupTreeUri(treeUriStr: String) = syncBackup.setAutoBackupTreeUri(treeUriStr)
    fun setCloudSyncPassphrase(passphrase: String) = syncBackup.setCloudSyncPassphrase(passphrase)
    fun syncCloudBackupNow(passphraseOverride: String? = null) = syncBackup.syncCloudBackupNow(passphraseOverride)
    fun syncWithPcLan(params: SyncQrParams) = syncBackup.syncWithPcLan(params)
    suspend fun exportBackupJson(): String? = syncBackup.exportBackupJson()
    fun setBackupStatus(message: String, isError: Boolean = false) = syncBackup.setBackupStatus(message, isError)
    fun importBackupJson(json: String) = syncBackup.importBackupJson(json)
    fun importAnkiTsv(tsvContent: String) = syncBackup.importAnkiTsv(tsvContent)

    // --- Delegated Updater methods ---
    fun checkForUpdate() = updater.checkForUpdate()
    fun downloadAndVerifyUpdate(onReadyToInstall: (File) -> Unit) = updater.downloadAndVerifyUpdate(onReadyToInstall)

    private suspend fun updateWidgetSafe() {
        if (skipPlatformInit) return
        try { KotoJpWidget().updateAll(getApplication()) }
        catch (e: CancellationException) { throw e }
        catch (e: Exception) { reportError("updateWidgetSafe", null, e) }
    }

    override fun onCleared() {
        initJob?.cancel()
        content.cancel()
        practice.cancel()
        syncBackup.cancel()
        updater.cancel()
        tts?.stop()
        tts?.shutdown()
        try { repo?.close() }
        catch (e: Exception) { reportError("onCleared", null, e) }
        repo = null
        super.onCleared()
    }
}
