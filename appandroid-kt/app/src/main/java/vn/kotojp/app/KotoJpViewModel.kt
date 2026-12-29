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
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import org.json.JSONObject
import uniffi.kotojp_core.ConjugationRow
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.ExamQuestion
import uniffi.kotojp_core.ExamResult
import uniffi.kotojp_core.ExamSession
import uniffi.kotojp_core.GrammarCardEntry
import uniffi.kotojp_core.GrammarEntry
import uniffi.kotojp_core.KanjiInfo
import uniffi.kotojp_core.PlacementResult
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReadingPassageDetail
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.RubySegment
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.VocabEntry
import uniffi.kotojp_core.conjugateWord
import uniffi.kotojp_core.parseFurigana
import uniffi.kotojp_core.romajiToKana
import vn.kotojp.app.data.AutoBackupManager
import vn.kotojp.app.data.CoreKotoRepository
import vn.kotojp.app.data.DiagnosticLogger
import vn.kotojp.app.data.KotoCoreInitializer
import vn.kotojp.app.data.KotoRepository
import vn.kotojp.app.state.FlashcardSessionState
import vn.kotojp.app.state.UiState
import vn.kotojp.app.sync.LanSyncClient
import vn.kotojp.app.sync.SyncQrParams
import vn.kotojp.app.update.ApkInstaller
import vn.kotojp.app.update.GithubAppUpdater
import vn.kotojp.app.update.UpdateCheckResult
import vn.kotojp.app.update.UpdateUiState
import vn.kotojp.app.widget.KotoJpWidget
import vn.kotojp.app.worker.SrsReminderWorker
import java.io.File
import java.util.Locale
import java.util.concurrent.atomic.AtomicBoolean

class KotoJpViewModel : AndroidViewModel, TextToSpeech.OnInitListener {
    @Volatile
    private var repo: KotoRepository? = null
    private val ioDispatcher: CoroutineDispatcher
    private val savedStateHandle: SavedStateHandle
    private val skipPlatformInit: Boolean
    private var tts: TextToSpeech? = null
    @Volatile
    private var ttsReady = false
    private var searchJob: Job? = null
    private var grammarSearchJob: Job? = null
    private var queueLoadJob: Job? = null
    private var initJob: Job? = null
    private var updateJob: Job? = null
    private val reviewMutex = Mutex()
    private val cloudSyncMutex = Mutex()
    private val cloudSyncStateLock = Any()
    private var pendingForceCloudSync = false
    private val lanSyncBusy = AtomicBoolean(false)
    @Volatile
    private var currentDueSessionId = 0
    @Volatile
    private var activeGrammarLevelFilter = ""

    @Volatile
    private var pendingInitialLesson: Int? = null

    // Track active dictionary filters so refreshes/favorites never wipe them.
    @Volatile
    private var lastQuery = ""
    @Volatile
    private var lastSourceFilter = 0
    @Volatile
    private var lastLessonFilter = -1
    @Volatile
    private var lastLevelFilter = ""
    @Volatile
    private var lastAutoBackupAtMs = 0L
    @Volatile
    private var cloudSyncPassphrase: String? = null
    private var autoBackupJob: Job? = null

    private val _ui = MutableStateFlow(UiState())
    val ui: StateFlow<UiState> = _ui.asStateFlow()

    constructor(app: Application, savedStateHandle: SavedStateHandle) : super(app) {
        this.ioDispatcher = Dispatchers.IO
        this.savedStateHandle = savedStateHandle
        this.skipPlatformInit = false
        if (BuildConfig.ENABLE_SELF_UPDATER) {
            ApkInstaller.cleanupUpdateCache(app)
        }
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
        hydrateFromRepository(repository)
    }

    private fun reportError(tag: String, userMessage: String?, e: Exception) {
        runCatching { android.util.Log.w("KotoJpViewModel", "$tag: ${e.message}", e) }
        if (userMessage != null) {
            _ui.update { it.copy(snackbarMessage = userMessage) }
        }
    }

    fun clearSnackbar() {
        _ui.update { it.copy(snackbarMessage = null) }
    }

    private fun persistFlashcardSession(session: FlashcardSessionState) {
        savedStateHandle[KEY_FLASHCARD_INDEX] = session.index
        savedStateHandle[KEY_FLASHCARD_FLIPPED] = session.flipped
        savedStateHandle[KEY_FLASHCARD_TOTAL] = session.sessionTotal
        savedStateHandle[KEY_FLASHCARD_CORRECT] = session.sessionCorrect
    }

    private fun persistDictFilters() {
        savedStateHandle[KEY_DICT_SOURCE_FILTER] = lastSourceFilter
        savedStateHandle[KEY_DICT_LESSON_FILTER] = lastLessonFilter
        savedStateHandle[KEY_DICT_LEVEL_FILTER] = lastLevelFilter
    }

    companion object {
        private const val KEY_ACTIVE_LESSON_FILTER = "active_lesson_filter"
        private const val KEY_ACTIVE_PRACTICE_LEVEL_FILTER = "active_practice_level_filter"
        private const val KEY_FLASHCARD_INDEX = "flashcard_index"
        private const val KEY_FLASHCARD_FLIPPED = "flashcard_flipped"
        private const val KEY_FLASHCARD_TOTAL = "flashcard_total"
        private const val KEY_FLASHCARD_CORRECT = "flashcard_correct"
        private const val KEY_DICT_SOURCE_FILTER = "dict_source_filter"
        private const val KEY_DICT_LESSON_FILTER = "dict_lesson_filter"
        private const val KEY_DICT_LEVEL_FILTER = "dict_level_filter"
        private const val DAILY_UPDATE_CHECK_INTERVAL_MS = 24L * 60L * 60L * 1000L
        private const val AUTO_BACKUP_DEBOUNCE_MS = 30_000L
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
                val opened = KotoCoreInitializer.openAndSeed(
                    context = app,
                    isCancelled = { !coroutineCtx.isActive }
                )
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
                _ui.update {
                    it.copy(
                        ready = false,
                        initError = "Thiếu thư viện lõi KotoJP trên thiết bị này."
                    )
                }
            } catch (e: Exception) {
                _ui.update {
                    it.copy(
                        ready = false,
                        initError = e.message ?: "Không thể khởi tạo dữ liệu học tập."
                    )
                }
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

        val savedSourceFilter = savedStateHandle.get<Int>(KEY_DICT_SOURCE_FILTER) ?: 0
        val savedLessonFilter = savedStateHandle.get<Int>(KEY_DICT_LESSON_FILTER) ?: -1
        val savedDictLevelFilter = savedStateHandle.get<String>(KEY_DICT_LEVEL_FILTER) ?: ""
        val savedPracticeLevel = savedStateHandle.get<String>(KEY_ACTIVE_PRACTICE_LEVEL_FILTER)
            ?: scopeLevelForQuery(targetJlptLevel)
        val pendingLesson = pendingInitialLesson
        pendingInitialLesson = null
        val savedActiveLesson = pendingLesson ?: (savedStateHandle.get<Int>(KEY_ACTIVE_LESSON_FILTER) ?: -1)
        if (pendingLesson != null) {
            savedStateHandle[KEY_ACTIVE_LESSON_FILTER] = pendingLesson
        }
        lastSourceFilter = savedSourceFilter
        lastLessonFilter = savedLessonFilter
        lastLevelFilter = savedDictLevelFilter

        val stats = r.getDashboardStats()
        val dailyPlan = r.getDailyPlanStatus()
        val lessons = r.getLessonSummaries()
        val grammarEntries = r.searchGrammar("", "", 500)
        val masteredGrammarIds = r.listMasteredGrammarIds().toSet()
        val grammarDueCount = r.grammarDueCount("")
        val readingPassages = r.listReadingPassages("", 100)
        val kanaHiragana = r.listKanaChart("hiragana")
        val kanaKatakana = r.listKanaChart("katakana")
        val customCount = r.customVocabCount()
        val forecast = r.getReviewForecast(14)
        val maturity = r.getCardMaturityStats()
        val dictRes = r.quickLookupWithLevel("", savedSourceFilter, savedLessonFilter, savedDictLevelFilter, 100, 0)
        val history = r.getSearchHistory(10)
        val due = if (savedActiveLesson > 0) {
            r.getDueCards(savedActiveLesson, 25, 45).ifEmpty {
                r.getLessonPracticeCards(savedActiveLesson, 40)
            }
        } else {
            r.getDueCardsByLevel(savedPracticeLevel, -1, newCardsPerDay, 40)
        }
        val restoredIndex = if (pendingLesson != null) 0 else (savedStateHandle.get<Int>(KEY_FLASHCARD_INDEX) ?: 0).coerceIn(0, due.size)
        val restoredSession = if (pendingLesson != null) {
            FlashcardSessionState().also { persistFlashcardSession(it) }
        } else {
            FlashcardSessionState(
                index = restoredIndex,
                flipped = savedStateHandle.get<Boolean>(KEY_FLASHCARD_FLIPPED) ?: false,
                sessionTotal = (savedStateHandle.get<Int>(KEY_FLASHCARD_TOTAL) ?: 0).coerceAtLeast(0),
                sessionCorrect = (savedStateHandle.get<Int>(KEY_FLASHCARD_CORRECT) ?: 0).coerceAtLeast(0)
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
                lessons = lessons,
                grammarEntries = grammarEntries,
                masteredGrammarIds = masteredGrammarIds,
                grammarDueCount = grammarDueCount,
                readingPassages = readingPassages,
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
            if (autoBackupTreeUri.isNotBlank() && (!cloudSyncEncrypted || !cloudSyncPassphrase.isNullOrBlank())) {
                triggerAutoBackup(r, force = true, silentIfEncrypted = true)
            }
            if (BuildConfig.ENABLE_SELF_UPDATER) {
                maybeCheckForUpdatePassively(r)
            }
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

    fun dismissTtsNotice() {
        _ui.update { it.copy(ttsNoticeDismissed = true) }
    }

    fun speak(text: String, slow: Boolean = false) {
        speakWithRate(text, if (slow) 0.7f else 0.95f)
    }

    fun speakWithRate(text: String, rate: Float) {
        if (text.isBlank()) return
        if (!ttsReady) {
            _ui.update { it.copy(ttsMissingVoice = true, ttsNoticeDismissed = false) }
            return
        }
        tts?.setSpeechRate(rate.coerceIn(0.6f, 1.3f))
        tts?.speak(text, TextToSpeech.QUEUE_FLUSH, null, "koto_${System.currentTimeMillis()}")
    }

    fun toggleDarkMode() {
        val next = !_ui.value.darkMode
        _ui.update { it.copy(darkMode = next) }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try { r.setSetting("theme_mode", if (next) "dark" else "light") }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("toggleDarkMode", "Không thể lưu giao diện.", e) }
        }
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
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try { r.setSetting("show_romaji", if (next) "true" else "false") }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("toggleShowRomaji", "Không thể lưu tùy chọn Romaji.", e) }
        }
    }

    fun setRemindersEnabled(enabled: Boolean) {
        _ui.update { it.copy(remindersEnabled = enabled) }
        if (!skipPlatformInit) {
            val app = getApplication<Application>()
            val cur = _ui.value
            if (enabled) SrsReminderWorker.scheduleDaily(app, cur.reminderHour, cur.reminderMinute, replace = true)
            else SrsReminderWorker.cancelDaily(app)
        }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try { r.setSetting("reminders_enabled", if (enabled) "true" else "false") }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setRemindersEnabled", "Không thể lưu cài đặt nhắc nhở.", e) }
        }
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
        savedStateHandle[KEY_ACTIVE_PRACTICE_LEVEL_FILTER] = scoped
        _ui.update {
            it.copy(
                targetJlptLevel = normalized,
                activePracticeLevelFilter = scoped,
                onboardingDone = if (markOnboardingDone) true else it.onboardingDone
            )
        }
        val r = repo ?: return
        val shouldReloadDue = _ui.value.activeLessonFilter <= 0
        if (shouldReloadDue) loadDueCards(-1, scoped)
        viewModelScope.launch(ioDispatcher) {
            try {
                r.setSetting("target_jlpt_level", normalized)
                if (markOnboardingDone) r.setSetting("onboarding_done", "true")
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setTargetJlptLevel", "Không thể lưu cấp độ mục tiêu.", e) }
        }
    }

    fun setAutoBackupTreeUri(treeUriStr: String) {
        _ui.update {
            it.copy(
                autoBackupTreeUri = treeUriStr,
                autoBackupStatus = if (treeUriStr.isBlank()) "" else "Đang đồng bộ 2 chiều lần đầu..."
            )
        }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                r.setSetting("auto_backup_tree_uri", treeUriStr)
                if (treeUriStr.isNotBlank()) {
                    triggerAutoBackup(r, force = true)
                }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setAutoBackupTreeUri", "Không thể lưu thư mục tự động sao lưu.", e) }
        }
    }

    fun setCloudSyncPassphrase(passphrase: String) {
        val clean = passphrase.trim().takeIf { it.isNotEmpty() }
        cloudSyncPassphrase = clean
        val encrypted = clean != null
        _ui.update { it.copy(cloudSyncEncrypted = encrypted) }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                r.setSetting("cloud_sync_encrypted", if (encrypted) "1" else "0")
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setCloudSyncPassphrase", null, e) }
        }
    }

    fun syncCloudBackupNow(passphraseOverride: String? = null) {
        if (passphraseOverride != null) {
            cloudSyncPassphrase = passphraseOverride.trim().takeIf { it.isNotEmpty() }
            val enc = cloudSyncPassphrase != null
            _ui.update { it.copy(cloudSyncEncrypted = enc) }
            repo?.let { r ->
                viewModelScope.launch(ioDispatcher) {
                    runCatching { r.setSetting("cloud_sync_encrypted", if (enc) "1" else "0") }
                }
            }
        }
        val r = repo ?: return
        if (_ui.value.autoBackupTreeUri.isBlank()) {
            _ui.update { it.copy(autoBackupStatus = "Hãy chọn thư mục đồng bộ trước.") }
            return
        }
        triggerAutoBackup(r, force = true, silentIfEncrypted = false)
    }

    private fun triggerAutoBackup(
        r: KotoRepository,
        force: Boolean = false,
        silentIfEncrypted: Boolean = false
    ) {
        if (skipPlatformInit) return
        val treeUri = _ui.value.autoBackupTreeUri
        if (treeUri.isBlank()) return
        val now = System.currentTimeMillis()
        if (!force && now - lastAutoBackupAtMs < AUTO_BACKUP_DEBOUNCE_MS) return
        synchronized(cloudSyncStateLock) {
            if (autoBackupJob?.isActive == true) {
                if (force) pendingForceCloudSync = true
                return
            }
            pendingForceCloudSync = false
            autoBackupJob = viewModelScope.launch(ioDispatcher) {
                cloudSyncMutex.withLock {
                    _ui.update { it.copy(cloudSyncRunning = true) }
                    try {
                        while (true) {
                            val activeUri = _ui.value.autoBackupTreeUri
                            if (activeUri.isBlank()) break
                            val res = AutoBackupManager.syncBackupWithTree(
                                context = getApplication(),
                                treeUriStr = activeUri,
                                repository = r,
                                passphrase = cloudSyncPassphrase
                            )
                            if (res.isSuccess) {
                                val outcome = res.getOrNull()
                                lastAutoBackupAtMs = System.currentTimeMillis()
                                val folder = AutoBackupManager.friendlyFolderName(activeUri)
                                val modeTag = if (!cloudSyncPassphrase.isNullOrBlank()) "mã hóa .enc" else "2 chiều"
                                val detail = if (outcome != null && outcome.hadRemote) {
                                    "Đã đồng bộ ($modeTag) với $folder · gộp ${outcome.cardsUpdated} thẻ, ${outcome.grammarMerged} ngữ pháp, ${outcome.readingMerged} bài đọc"
                                } else {
                                    "Đã sao lưu ($modeTag) vào $folder"
                                }
                                DiagnosticLogger.log("CloudSync", "ok hadRemote=${outcome?.hadRemote} cards=${outcome?.cardsUpdated}")
                                reloadSyncedSettingsAndUndo(r)
                                refreshStatsOnly(r)
                                _ui.update { it.copy(autoBackupStatus = detail) }
                            } else {
                                val msg = res.exceptionOrNull()?.message ?: "Không thể đồng bộ thư mục sao lưu."
                                DiagnosticLogger.log("CloudSync", "failed: $msg")
                                _ui.update {
                                    it.copy(
                                        autoBackupStatus = if (silentIfEncrypted && msg.contains("mã hóa")) {
                                            "Thư mục có bản sao lưu mã hóa — mở Thống kê để nhập mật khẩu đồng bộ."
                                        } else {
                                            msg
                                        }
                                    )
                                }
                                synchronized(cloudSyncStateLock) { pendingForceCloudSync = false }
                                break
                            }
                            val runAgain = synchronized(cloudSyncStateLock) {
                                val pending = pendingForceCloudSync
                                pendingForceCloudSync = false
                                pending
                            }
                            if (!runAgain) break
                        }
                    } catch (e: CancellationException) {
                        throw e
                    } catch (e: Exception) {
                        reportError("triggerAutoBackup", null, e)
                    } finally {
                        synchronized(cloudSyncStateLock) {
                            pendingForceCloudSync = false
                            autoBackupJob = null
                        }
                        _ui.update { it.copy(cloudSyncRunning = false) }
                    }
                }
            }
        }
    }

    private fun reloadSyncedSettingsAndUndo(r: KotoRepository) {
        val dailyGoal = r.getSetting("daily_goal")?.toIntOrNull()?.takeIf { it > 0 } ?: 20
        val targetJlptLevel = normalizeTargetLevel(r.getSetting("target_jlpt_level"))
        val onboardingDone = r.getSetting("onboarding_done") == "true"
        val showRomaji = r.getSetting("show_romaji") != "false"
        val prevUi = _ui.value
        val remindersEnabled = r.getSetting("reminders_enabled").let { it != "false" && it != "0" }
        val reminderHour = r.getSetting("reminder_hour")?.toIntOrNull()?.takeIf { it in 0..23 } ?: SrsReminderWorker.DEFAULT_HOUR
        val reminderMinute = r.getSetting("reminder_minute")?.toIntOrNull()?.takeIf { it in 0..59 } ?: SrsReminderWorker.DEFAULT_MINUTE
        val fsrsRetention = r.getSetting("fsrs_retention")?.toDoubleOrNull()?.takeIf { it in 0.75..0.97 } ?: 0.90
        val newCardsPerDay = r.getSetting("new_cards_per_day")?.toIntOrNull()?.takeIf { it > 0 } ?: 20
        val autoSpeakOnFlip = r.getSetting("auto_speak_on_flip") != "false"
        val advancedSrsExpanded = r.getSetting("advanced_srs_expanded").let { it == "true" || it == "1" }
        val cloudSyncEncrypted = r.getSetting("cloud_sync_encrypted").let { it == "true" || it == "1" }
        val masteredGrammar = r.listMasteredGrammarIds().toSet()
        val grammarDue = r.grammarDueCount(activeGrammarLevelFilter)
        val readingPassages = r.listReadingPassages("", 100)
        val canUndo = r.canUndoReview()
        _ui.update {
            it.copy(
                dailyGoal = dailyGoal,
                targetJlptLevel = targetJlptLevel,
                onboardingDone = onboardingDone,
                showRomaji = showRomaji,
                remindersEnabled = remindersEnabled,
                reminderHour = reminderHour,
                reminderMinute = reminderMinute,
                fsrsRetention = fsrsRetention,
                newCardsPerDay = newCardsPerDay,
                autoSpeakOnFlip = autoSpeakOnFlip,
                advancedSrsExpanded = advancedSrsExpanded,
                cloudSyncEncrypted = cloudSyncEncrypted,
                masteredGrammarIds = masteredGrammar,
                grammarDueCount = grammarDue,
                readingPassages = readingPassages,
                canUndoReview = canUndo
            )
        }
        if (!skipPlatformInit && (
                remindersEnabled != prevUi.remindersEnabled ||
                reminderHour != prevUi.reminderHour ||
                reminderMinute != prevUi.reminderMinute
            )
        ) {
            val app = getApplication<Application>()
            if (remindersEnabled) SrsReminderWorker.scheduleDaily(app, reminderHour, reminderMinute, replace = true)
            else SrsReminderWorker.cancelDaily(app)
        }
    }

    private fun refreshStatsAndSearch(r: KotoRepository) {
        val stats = r.getDashboardStats()
        val dailyPlan = r.getDailyPlanStatus()
        val lessons = r.getLessonSummaries()
        val leeches = r.getLeechWords(30)
        val customCount = r.customVocabCount()
        val forecast = r.getReviewForecast(14)
        val maturity = r.getCardMaturityStats()
        val grammarDue = r.grammarDueCount("")
        val readingPassages = r.listReadingPassages("", 100)
        val dictRes = r.quickLookupWithLevel(lastQuery, lastSourceFilter, lastLessonFilter, lastLevelFilter, 100, 0)
        val history = r.getSearchHistory(10)
        _ui.update {
            it.copy(
                stats = stats,
                dailyPlan = dailyPlan,
                lessons = lessons,
                customVocabCount = customCount,
                forecast14d = forecast,
                maturity = maturity,
                leechWords = leeches,
                grammarDueCount = grammarDue,
                readingPassages = readingPassages,
                activeDictSourceFilter = lastSourceFilter,
                activeDictLessonFilter = lastLessonFilter,
                activeDictLevelFilter = lastLevelFilter,
                dictEntries = dictRes.entries,
                dictDeinflections = dictRes.deinflections,
                searchHistory = history
            )
        }
    }

    private fun refreshStatsOnly(r: KotoRepository) {
        val stats = r.getDashboardStats()
        val dailyPlan = r.getDailyPlanStatus()
        val lessons = r.getLessonSummaries()
        val leeches = r.getLeechWords(30)
        val customCount = r.customVocabCount()
        val forecast = r.getReviewForecast(14)
        val maturity = r.getCardMaturityStats()
        val grammarDue = r.grammarDueCount(activeGrammarLevelFilter)
        val readingPassages = r.listReadingPassages("", 100)
        _ui.update {
            it.copy(
                stats = stats,
                dailyPlan = dailyPlan,
                lessons = lessons,
                customVocabCount = customCount,
                forecast14d = forecast,
                maturity = maturity,
                leechWords = leeches,
                grammarDueCount = grammarDue,
                readingPassages = readingPassages
            )
        }
    }

    fun toggleAdvancedSrsExpanded() {
        val next = !_ui.value.advancedSrsExpanded
        _ui.update { it.copy(advancedSrsExpanded = next) }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try { r.setSetting("advanced_srs_expanded", if (next) "1" else "0") }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("toggleAdvancedSrsExpanded", null, e) }
        }
    }

    fun setFsrsRetention(retention: Double) {
        val clean = retention.coerceIn(0.75, 0.97)
        _ui.update { it.copy(fsrsRetention = clean) }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try { r.setSetting("fsrs_retention", String.format(Locale.US, "%.2f", clean)) }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setFsrsRetention", "Không thể lưu độ ghi nhớ mục tiêu.", e) }
        }
    }

    fun setNewCardsPerDay(count: Int) {
        val clean = count.coerceIn(5, 100)
        _ui.update { it.copy(newCardsPerDay = clean) }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try { r.setSetting("new_cards_per_day", clean.toString()) }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setNewCardsPerDay", "Không thể lưu số thẻ mới/ngày.", e) }
        }
    }

    fun toggleAutoSpeakOnFlip() {
        val next = !_ui.value.autoSpeakOnFlip
        _ui.update { it.copy(autoSpeakOnFlip = next) }
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try { r.setSetting("auto_speak_on_flip", if (next) "true" else "false") }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("toggleAutoSpeakOnFlip", "Không thể lưu tùy chọn tự đọc.", e) }
        }
    }

    fun quickLookupDict(
        query: String,
        sourceFilter: Int = 0,
        lessonFilter: Int = -1,
        limit: Int = 100,
        immediate: Boolean = false,
        jlptLevel: String = lastLevelFilter
    ) {
        lastQuery = query
        lastSourceFilter = sourceFilter
        lastLessonFilter = lessonFilter
        lastLevelFilter = jlptLevel
        persistDictFilters()
        _ui.update {
            it.copy(
                activeDictSourceFilter = sourceFilter,
                activeDictLessonFilter = lessonFilter,
                activeDictLevelFilter = jlptLevel
            )
        }
        val r = repo ?: return
        searchJob?.cancel()
        searchJob = viewModelScope.launch(ioDispatcher) {
            if (!immediate) delay(120)
            try {
                val res = r.quickLookupWithLevel(query, sourceFilter, lessonFilter, jlptLevel, limit, 0)
                _ui.update {
                    it.copy(
                        dictEntries = res.entries,
                        dictDeinflections = res.deinflections,
                        activeDictSourceFilter = sourceFilter,
                        activeDictLessonFilter = lessonFilter,
                        activeDictLevelFilter = jlptLevel
                    )
                }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("quickLookupDict", "Tra từ thất bại.", e) }
        }
    }

    suspend fun getVocabById(id: String): VocabEntry? = withContext(ioDispatcher) {
        repo?.getVocabById(id)
    }

    fun recordSearchQuery(query: String) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                r.recordSearchHistory(query)
                _ui.update { it.copy(searchHistory = r.getSearchHistory(10)) }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("recordSearchQuery", null, e) }
        }
    }

    fun clearSearchHistory() {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                r.clearSearchHistory()
                _ui.update { it.copy(searchHistory = emptyList()) }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("clearSearchHistory", "Không thể xóa lịch sử tìm kiếm.", e) }
        }
    }

    fun searchGrammar(query: String, levelFilter: String = "") {
        activeGrammarLevelFilter = levelFilter
        val r = repo ?: return
        grammarSearchJob?.cancel()
        grammarSearchJob = viewModelScope.launch(ioDispatcher) {
            if (query.isNotEmpty()) delay(100)
            try {
                val items = r.searchGrammar(query, levelFilter, 500)
                val due = r.grammarDueCount(levelFilter)
                _ui.update { it.copy(grammarEntries = items, grammarDueCount = due) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("searchGrammar", "Không thể tìm mẫu ngữ pháp.", e)
            }
        }
    }

    fun toggleGrammarMastered(grammarId: String) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                val mastered = r.toggleGrammarMastered(grammarId)
                _ui.update { st ->
                    val next = if (mastered) st.masteredGrammarIds + grammarId else st.masteredGrammarIds - grammarId
                    st.copy(masteredGrammarIds = next)
                }
                triggerAutoBackup(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("toggleGrammarMastered", "Không thể cập nhật trạng thái ngữ pháp.", e)
            }
        }
    }

    suspend fun generateGrammarQuiz(
        levelFilter: String,
        count: Int = 10,
        mode: String = "meaning"
    ): List<QuizQuestion> = withContext(ioDispatcher) {
        repo?.generateGrammarQuizByMode(levelFilter, mode, count) ?: emptyList()
    }

    suspend fun getDueGrammarCards(
        jlptLevel: String,
        newLimit: Int = 15,
        totalLimit: Int = 30
    ): List<GrammarCardEntry> = withContext(ioDispatcher) {
        repo?.getDueGrammarCards(jlptLevel, newLimit, totalLimit) ?: emptyList()
    }

    suspend fun previewGrammarSchedule(grammarId: String): SchedulePreview? =
        withContext(ioDispatcher) {
            repo?.previewGrammarSchedule(grammarId)
        }

    fun submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Long) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                val (mastered, due) = reviewMutex.withLock {
                    r.submitGrammarReview(grammarId, rating, durationMs.coerceIn(0L, 120_000L))
                    r.listMasteredGrammarIds().toSet() to r.grammarDueCount(activeGrammarLevelFilter)
                }
                _ui.update { it.copy(masteredGrammarIds = mastered, grammarDueCount = due) }
                refreshStatsOnly(r)
                updateWidgetSafe()
                triggerAutoBackup(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("submitGrammarReview", "Không thể lưu kết quả ôn ngữ pháp.", e)
            }
        }
    }

    fun loadReadingPassages(jlptLevel: String = "") {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                val list = r.listReadingPassages(jlptLevel, 100)
                _ui.update { it.copy(readingPassages = list) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("loadReadingPassages", "Không thể tải danh sách bài đọc.", e)
            }
        }
    }

    suspend fun getReadingPassage(readingId: String): ReadingPassageDetail? =
        withContext(ioDispatcher) {
            repo?.getReadingPassage(readingId)
        }

    fun submitReadingResult(readingId: String, score: Int, total: Int) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                r.submitReadingResult(readingId, score, total)
                val updated = r.listReadingPassages("", 100)
                _ui.update { it.copy(readingPassages = updated) }
                refreshStatsOnly(r)
                triggerAutoBackup(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("submitReadingResult", "Không thể lưu kết quả đọc hiểu.", e)
            }
        }
    }

    suspend fun generatePlacementTest(): List<ExamQuestion> = withContext(ioDispatcher) {
        repo?.generatePlacementTest() ?: emptyList()
    }

    suspend fun evaluatePlacementTest(
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): PlacementResult? = withContext(ioDispatcher) {
        repo?.evaluatePlacementTest(questions, selectedIndices)
    }

    suspend fun generateJlptMockExam(jlptLevel: String, preset: String): ExamSession? =
        withContext(ioDispatcher) {
            repo?.generateJlptMockExam(jlptLevel, preset)
        }

    fun selectMockExamLevel(level: String) {
        _ui.update { it.copy(mockExam = it.mockExam.copy(selectedLevel = level)) }
    }

    fun selectMockExamPreset(preset: String) {
        _ui.update { it.copy(mockExam = it.mockExam.copy(selectedPreset = preset)) }
    }

    fun startMockExam(level: String, preset: String, nowElapsedMs: Long = android.os.SystemClock.elapsedRealtime()) {
        _ui.update {
            it.copy(
                mockExam = it.mockExam.copy(
                    selectedLevel = level,
                    selectedPreset = preset,
                    loading = true,
                    result = null,
                    addedWrongToSrs = false
                )
            )
        }
        viewModelScope.launch(ioDispatcher) {
            try {
                val generated = repo?.generateJlptMockExam(level, preset)
                val durationSecs = generated?.durationSecs ?: 0
                _ui.update {
                    it.copy(
                        mockExam = it.mockExam.copy(
                            loading = false,
                            session = generated,
                            answers = List(generated?.questions?.size ?: 0) { -1 },
                            currentIdx = 0,
                            endAtElapsedMs = if (durationSecs > 0) nowElapsedMs + durationSecs * 1_000L else 0L,
                            remainingSecs = durationSecs,
                            result = null,
                            submitting = false,
                            addedWrongToSrs = false
                        )
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update { it.copy(mockExam = it.mockExam.copy(loading = false)) }
                reportError("startMockExam", "Không thể tạo đề thi thử.", e)
            }
        }
    }

    fun answerMockExamQuestion(questionIdx: Int, optionIdx: Int) {
        _ui.update { st ->
            val cur = st.mockExam
            if (questionIdx !in cur.answers.indices) return@update st
            val nextAnswers = cur.answers.toMutableList().apply { this[questionIdx] = optionIdx }
            st.copy(mockExam = cur.copy(answers = nextAnswers))
        }
    }

    fun setMockExamQuestionIndex(index: Int) {
        _ui.update { st ->
            val size = st.mockExam.session?.questions?.size ?: 0
            val bounded = if (size > 0) index.coerceIn(0, size - 1) else 0
            st.copy(mockExam = st.mockExam.copy(currentIdx = bounded))
        }
    }

    fun updateMockExamRemainingSecs(remainingSecs: Int) {
        _ui.update { st ->
            st.copy(mockExam = st.mockExam.copy(remainingSecs = remainingSecs.coerceAtLeast(0)))
        }
    }

    fun submitMockExam() {
        var snapshot: vn.kotojp.app.state.MockExamUiState? = null
        _ui.update { st ->
            val cur = st.mockExam
            if (cur.session == null || cur.result != null || cur.submitting) return@update st
            snapshot = cur
            st.copy(mockExam = cur.copy(submitting = true))
        }
        val active = snapshot ?: return
        val session = active.session ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                val evaluated = repo?.evaluateJlptMockExam(session.level, session.questions, active.answers)
                _ui.update { st ->
                    st.copy(mockExam = st.mockExam.copy(result = evaluated, submitting = false))
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update { st -> st.copy(mockExam = st.mockExam.copy(submitting = false)) }
                reportError("submitMockExam", "Không thể chấm bài thi thử.", e)
            }
        }
    }

    fun markMockExamWrongAdded() {
        _ui.update { st ->
            st.copy(mockExam = st.mockExam.copy(addedWrongToSrs = true))
        }
    }

    fun resetMockExam() {
        _ui.update { st ->
            st.copy(
                mockExam = vn.kotojp.app.state.MockExamUiState(
                    selectedLevel = st.mockExam.selectedLevel,
                    selectedPreset = st.mockExam.selectedPreset
                )
            )
        }
    }

    suspend fun evaluateJlptMockExam(
        level: String,
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): ExamResult? = withContext(ioDispatcher) {
        repo?.evaluateJlptMockExam(level, questions, selectedIndices)
    }

    fun addWrongVocabToSrs(vocabIds: List<String>) {
        val r = repo ?: return
        if (vocabIds.isEmpty()) return
        viewModelScope.launch(ioDispatcher) {
            try {
                var added = 0
                reviewMutex.withLock {
                    vocabIds.distinct().forEach { vid ->
                        val exists = r.getVocabById(vid)
                        if (exists != null) {
                            r.submitQuizAnswer(vid, isCorrect = false, durationMs = 1_500L)
                            added += 1
                        }
                    }
                }
                refreshStatsOnly(r)
                updateWidgetSafe()
                if (added > 0) {
                    _ui.update { it.copy(snackbarMessage = "Đã thêm $added từ sai vào hàng đợi ôn SRS!") }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("addWrongVocabToSrs", "Không thể thêm từ vào SRS.", e)
            }
        }
    }

    fun buildDiagnosticLogExport(): String {
        val st = _ui.value
        val summary = buildString {
            appendLine("App: KotoJP Android v${BuildConfig.VERSION_NAME} (${BuildConfig.VERSION_CODE}) flavor=${BuildConfig.FLAVOR}")
            appendLine("SelfUpdater: ${BuildConfig.ENABLE_SELF_UPDATER}")
            appendLine("TargetLevel: ${st.targetJlptLevel} | DailyGoal: ${st.dailyGoal}")
            appendLine("Vocab: ${st.stats?.totalVocab ?: 0} | GrammarDue: ${st.grammarDueCount} | Reading: ${st.readingPassages.size}")
            appendLine("CloudSyncConfigured: ${st.autoBackupTreeUri.isNotBlank()} | EncryptedFlag: ${st.cloudSyncEncrypted}")
        }
        return DiagnosticLogger.exportText(summary)
    }

    suspend fun exportAnkiTsv(jlptLevel: String = "", lessonFilter: Int = -1): String? =
        withContext(ioDispatcher) {
            repo?.exportAnkiTsv(jlptLevel, lessonFilter)
        }

    suspend fun lookupKanji(text: String): List<KanjiInfo> = withContext(ioDispatcher) {
        repo?.lookupKanjiBreakdown(text) ?: emptyList()
    }

    suspend fun findKanjiCompounds(ch: String): List<DictEntry> = withContext(ioDispatcher) {
        repo?.findKanjiCompounds(ch, 10) ?: emptyList()
    }

    fun getConjugations(surface: String, reading: String, posTags: String): List<ConjugationRow> =
        runCatching { conjugateWord(surface, reading, posTags) }.getOrDefault(emptyList())

    fun convertRomajiToKana(raw: String): String =
        runCatching { romajiToKana(raw) }.getOrDefault(raw)

    suspend fun getUserNote(vocabId: String): String = withContext(ioDispatcher) {
        repo?.getUserNote(vocabId).orEmpty()
    }

    fun setUserNote(vocabId: String, note: String) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try { r.setUserNote(vocabId, note) }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setUserNote", "Không thể lưu ghi chú.", e) }
        }
    }

    fun mineDictEntryToSrs(dictId: String, onDone: (VocabEntry?) -> Unit = {}) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            var mined: VocabEntry? = null
            try {
                mined = r.mineDictEntryToSrs(dictId)
                refreshStatsAndSearch(r)
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("mineDictEntryToSrs", "Không thể thêm từ vào SRS.", e) }
            withContext(Dispatchers.Main) { onDone(mined) }
        }
    }

    fun syncWithPcLan(params: SyncQrParams) {
        val r = repo ?: return
        if (!lanSyncBusy.compareAndSet(false, true)) return
        _ui.update {
            it.copy(
                lanSyncRunning = true,
                backupStatus = "Đang đồng bộ bảo mật (TLS + AES-256-GCM) với PC...",
                backupIsError = false
            )
        }
        viewModelScope.launch(ioDispatcher) {
            try {
                val localJson = r.exportBackupJson()
                val mergedJson = LanSyncClient.syncWithHost(params, localJson)
                val res = cloudSyncMutex.withLock {
                    reviewMutex.withLock {
                        r.importBackupJson(mergedJson)
                    }
                }
                reloadSyncedSettingsAndUndo(r)
                refreshStatsAndSearch(r)
                updateWidgetSafe()
                triggerAutoBackup(r, force = true)
                _ui.update {
                    it.copy(
                        backupStatus = "Đồng bộ QR thành công! Gộp ${res.cardsUpdated} mục, thêm ${res.logsAdded} lượt ôn.",
                        backupIsError = false
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update {
                    it.copy(
                        backupStatus = e.message ?: "Đồng bộ QR thất bại.",
                        backupIsError = true
                    )
                }
            } finally {
                lanSyncBusy.set(false)
                _ui.update { it.copy(lanSyncRunning = false) }
            }
        }
    }

    fun toggleFavorite(vocabId: String) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                val fav = r.toggleFavorite(vocabId)
                _ui.update { st ->
                    st.copy(
                        dueCards = st.dueCards.map { card ->
                            if (card.id == vocabId) card.copy(isFavorite = fav) else card
                        }
                    )
                }
                refreshStatsAndSearch(r)
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("toggleFavorite", "Không thể cập nhật yêu thích.", e) }
        }
    }

    fun toggleMastered(vocabId: String) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                r.toggleMastered(vocabId)
                refreshStatsAndSearch(r)
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("toggleMastered", "Không thể cập nhật trạng thái thuộc.", e) }
        }
    }

    fun loadDueCards(lessonFilter: Int = -1, jlptLevel: String = _ui.value.activePracticeLevelFilter) {
        val r = repo
        if (r == null) {
            pendingInitialLesson = lessonFilter
            return
        }
        queueLoadJob?.cancel()
        queueLoadJob = viewModelScope.launch(ioDispatcher) {
            try {
                val effectiveLevel = if (lessonFilter > 0) "" else jlptLevel
                val (due, sessionId) = reviewMutex.withLock {
                    r.clearReviewUndo()
                    val newLimit = _ui.value.newCardsPerDay
                    val nextId = currentDueSessionId + 1
                    currentDueSessionId = nextId
                    r.getDueCardsByLevel(effectiveLevel, lessonFilter, newLimit, 45) to nextId
                }
                val fresh = FlashcardSessionState()
                savedStateHandle[KEY_ACTIVE_LESSON_FILTER] = lessonFilter
                savedStateHandle[KEY_ACTIVE_PRACTICE_LEVEL_FILTER] = jlptLevel
                persistFlashcardSession(fresh)
                _ui.update {
                    it.copy(
                        dueCards = due,
                        activeLessonFilter = lessonFilter,
                        activePracticeLevelFilter = jlptLevel,
                        dueSessionId = sessionId,
                        flashcardSession = fresh,
                        canUndoReview = false
                    )
                }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("loadDueCards", "Không thể tải thẻ ôn tập.", e) }
        }
    }

    fun setPracticeLevelFilter(jlptLevel: String) {
        val clean = jlptLevel.trim().uppercase(Locale.ROOT).takeIf { it in setOf("N5", "N4", "N3", "N2", "N1") } ?: ""
        savedStateHandle[KEY_ACTIVE_PRACTICE_LEVEL_FILTER] = clean
        _ui.update { it.copy(activePracticeLevelFilter = clean) }
        loadDueCards(lessonFilter = -1, jlptLevel = clean)
    }

    fun loadLessonPracticeCards(lesson: Int) {
        val r = repo ?: return
        queueLoadJob?.cancel()
        queueLoadJob = viewModelScope.launch(ioDispatcher) {
            try {
                val (cards, sessionId) = reviewMutex.withLock {
                    r.clearReviewUndo()
                    val due = r.getDueCards(lesson, 25, 45)
                    val nextId = currentDueSessionId + 1
                    currentDueSessionId = nextId
                    due.ifEmpty { r.getLessonPracticeCards(lesson, 40) } to nextId
                }
                val fresh = FlashcardSessionState()
                savedStateHandle[KEY_ACTIVE_LESSON_FILTER] = lesson
                persistFlashcardSession(fresh)
                _ui.update {
                    it.copy(
                        dueCards = cards,
                        activeLessonFilter = lesson,
                        dueSessionId = sessionId,
                        flashcardSession = fresh,
                        canUndoReview = false
                    )
                }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("loadLessonPracticeCards", "Không thể tải bài học.", e) }
        }
    }

    fun loadLeechCards() {
        val r = repo ?: return
        queueLoadJob?.cancel()
        queueLoadJob = viewModelScope.launch(ioDispatcher) {
            try {
                val (leeches, sessionId) = reviewMutex.withLock {
                    r.clearReviewUndo()
                    val nextId = currentDueSessionId + 1
                    currentDueSessionId = nextId
                    r.getLeechWords(30) to nextId
                }
                val fresh = FlashcardSessionState()
                savedStateHandle[KEY_ACTIVE_LESSON_FILTER] = -1
                persistFlashcardSession(fresh)
                _ui.update {
                    it.copy(
                        dueCards = leeches,
                        activeLessonFilter = -1,
                        dueSessionId = sessionId,
                        flashcardSession = fresh,
                        canUndoReview = false
                    )
                }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("loadLeechCards", "Không thể tải từ hay quên.", e) }
        }
    }

    fun flipFlashcard(nowMs: Long = 0L) {
        var shouldSpeak: String? = null
        _ui.update { st ->
            if (st.flashcardSession.index >= st.dueCards.size) return@update st
            val nextFlipped = !st.flashcardSession.flipped
            if (nextFlipped && st.autoSpeakOnFlip) {
                val c = st.dueCards[st.flashcardSession.index]
                shouldSpeak = c.hiragana.ifBlank { c.kanji }
            }
            val nextSession = st.flashcardSession.copy(
                flipped = nextFlipped,
                cardShownAtMs = if (st.flashcardSession.cardShownAtMs == 0L) nowMs else st.flashcardSession.cardShownAtMs
            )
            persistFlashcardSession(nextSession)
            st.copy(flashcardSession = nextSession)
        }
        shouldSpeak?.let { speak(it, slow = false) }
    }

    fun rateCurrentFlashcard(rating: ReviewRating, durationMs: Long, nextShownAtMs: Long = 0L) {
        val passed = rating != ReviewRating.AGAIN
        var ratedCard: VocabEntry? = null
        var sessionId = 0
        _ui.update { cur ->
            val s = cur.flashcardSession
            if (!s.flipped) return@update cur
            val card = cur.dueCards.getOrNull(s.index) ?: return@update cur
            ratedCard = card
            sessionId = cur.dueSessionId
            val nextSession = s.copy(
                index = s.index + 1,
                flipped = false,
                sessionTotal = s.sessionTotal + 1,
                sessionCorrect = if (passed) s.sessionCorrect + 1 else s.sessionCorrect,
                ratingHistory = s.ratingHistory + passed,
                cardShownAtMs = nextShownAtMs
            )
            persistFlashcardSession(nextSession)
            cur.copy(flashcardSession = nextSession, canUndoReview = false)
        }
        ratedCard?.let { submitReview(it.id, rating, durationMs, sessionId) }
    }

    fun undoFlashcardReview(nowMs: Long = 0L) {
        val r = repo ?: return
        val snapshot = _ui.value
        if (snapshot.flashcardSession.index <= 0 || !snapshot.canUndoReview) return
        val expectedSessionId = snapshot.dueSessionId
        viewModelScope.launch(ioDispatcher) {
            try {
                val (restored, canUndo, staleSession) = reviewMutex.withLock {
                    if (currentDueSessionId != expectedSessionId) {
                        return@withLock Triple(false, false, true)
                    }
                    val ok = r.undoLastReview() != null
                    Triple(ok, r.canUndoReview(), false)
                }
                if (staleSession) return@launch
                if (restored) {
                    _ui.update { cur ->
                        if (cur.dueSessionId != expectedSessionId) return@update cur
                        val s = cur.flashcardSession
                        val lastPassed = s.ratingHistory.lastOrNull() == true
                        val nextSession = s.copy(
                            index = (s.index - 1).coerceAtLeast(0),
                            flipped = true,
                            sessionTotal = (s.sessionTotal - 1).coerceAtLeast(0),
                            sessionCorrect = if (lastPassed) (s.sessionCorrect - 1).coerceAtLeast(0) else s.sessionCorrect,
                            ratingHistory = if (s.ratingHistory.isNotEmpty()) s.ratingHistory.dropLast(1) else emptyList(),
                            cardShownAtMs = nowMs
                        )
                        persistFlashcardSession(nextSession)
                        cur.copy(
                            canUndoReview = canUndo,
                            flashcardSession = nextSession
                        )
                    }
                    refreshStatsOnly(r)
                    updateWidgetSafe()
                } else {
                    _ui.update { cur ->
                        if (cur.dueSessionId == expectedSessionId) cur.copy(canUndoReview = canUndo) else cur
                    }
                }
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("undoFlashcardReview", "Không thể hoàn tác lượt ôn.", e) }
        }
    }

    fun restartFlashcardSession() {
        val filter = _ui.value.activeLessonFilter
        if (filter > 0) loadLessonPracticeCards(filter)
        else loadDueCards(-1, _ui.value.activePracticeLevelFilter)
    }

    fun shuffleRemainingDueCards(fromIndex: Int = _ui.value.flashcardSession.index) {
        _ui.update { st ->
            val safeFrom = fromIndex.coerceIn(0, st.dueCards.size)
            if (safeFrom >= st.dueCards.size) return@update st
            val head = st.dueCards.subList(0, safeFrom)
            val tail = st.dueCards.subList(safeFrom, st.dueCards.size).shuffled()
            st.copy(
                dueCards = head + tail,
                flashcardSession = st.flashcardSession.copy(flipped = false)
            )
        }
    }

    suspend fun previewSchedule(vocabId: String): SchedulePreview? = withContext(ioDispatcher) {
        repo?.previewCardSchedule(vocabId)
    }

    fun submitReview(
        vocabId: String,
        rating: ReviewRating,
        durationMs: Long,
        expectedSessionId: Int? = null
    ) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                val canUndo = reviewMutex.withLock {
                    r.submitReview(vocabId, rating, durationMs.coerceIn(0L, 120_000L))
                    if (expectedSessionId == null || currentDueSessionId == expectedSessionId) {
                        r.canUndoReview()
                    } else false
                }
                _ui.update { st ->
                    if (expectedSessionId == null || st.dueSessionId == expectedSessionId) {
                        st.copy(canUndoReview = canUndo)
                    } else st
                }
                refreshStatsOnly(r)
                updateWidgetSafe()
                triggerAutoBackup(r)
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("submitReview", "Không thể lưu kết quả ôn tập.", e) }
        }
    }

    fun submitQuizAnswer(vocabId: String, isCorrect: Boolean, durationMs: Long) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                reviewMutex.withLock {
                    r.submitQuizAnswer(vocabId, isCorrect, durationMs.coerceIn(0L, 120_000L))
                }
                refreshStatsOnly(r)
                updateWidgetSafe()
                triggerAutoBackup(r)
            } catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("submitQuizAnswer", "Không thể lưu kết quả trắc nghiệm.", e) }
        }
    }

    suspend fun getFurigana(v: VocabEntry): List<RubySegment> =
        withContext(ioDispatcher) { runCatching { parseFurigana(v.kanji, v.hiragana) }.getOrDefault(emptyList()) }

    suspend fun generateQuiz(
        lesson: Int,
        mode: String,
        count: Int,
        jlptLevel: String = _ui.value.activePracticeLevelFilter
    ): List<QuizQuestion> = withContext(ioDispatcher) {
        val effectiveLevel = if (lesson > 0) "" else jlptLevel
        repo?.generateQuizByLevel(effectiveLevel, lesson, mode, count) ?: emptyList()
    }

    suspend fun exportBackupJson(): String? = withContext(ioDispatcher) {
        repo?.exportBackupJson()
    }

    fun setBackupStatus(message: String, isError: Boolean = false) {
        _ui.update { it.copy(backupStatus = message, backupIsError = isError) }
    }

    fun importBackupJson(json: String) {
        val r = repo ?: return
        viewModelScope.launch(ioDispatcher) {
            try {
                if (AutoBackupManager.isEncryptedContent(json)) {
                    _ui.update {
                        it.copy(
                            backupStatus = "Tệp này là bản sao lưu mã hóa (.kotojp.enc). Vui lòng khôi phục qua mục Đồng bộ đám mây với mật khẩu tương ứng.",
                            backupIsError = true
                        )
                    }
                    return@launch
                }
                val isV2Backup = runCatching { JSONObject(json).has("cards") }.getOrDefault(false)
                val msg = cloudSyncMutex.withLock {
                    reviewMutex.withLock {
                        if (isV2Backup) {
                            val res = r.importBackupJson(json)
                            "Đã khôi phục ${res.cardsUpdated} thẻ và ${res.logsAdded} lượt ôn!"
                        } else {
                            val count = r.importLegacyProgressJson(json)
                            "Đã nhập tiến độ cũ ($count mục)!"
                        }
                    }
                }
                reloadSyncedSettingsAndUndo(r)
                refreshStatsAndSearch(r)
                updateWidgetSafe()
                _ui.update { it.copy(backupStatus = msg, backupIsError = false) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update {
                    it.copy(
                        backupStatus = "Lỗi khôi phục: ${e.message ?: "Tệp không hợp lệ"}",
                        backupIsError = true
                    )
                }
            }
        }
    }

    private fun maybeCheckForUpdatePassively(r: KotoRepository) {
        if (!BuildConfig.ENABLE_SELF_UPDATER) return
        val now = System.currentTimeMillis()
        val lastCheck = r.getSetting("last_update_check_at")?.toLongOrNull() ?: 0L
        if (now - lastCheck < DAILY_UPDATE_CHECK_INTERVAL_MS) return
        if (updateJob?.isActive == true) return
        updateJob = viewModelScope.launch(ioDispatcher) {
            try {
                r.setSetting("last_update_check_at", now.toString())
                val res = GithubAppUpdater.checkLatestUpdate()
                if (res is UpdateCheckResult.Available) {
                    _ui.update { it.copy(updateState = UpdateUiState.Available(res.update)) }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                // Silent failure for passive background check
                reportError("passiveUpdateCheck", null, e)
            }
        }
    }

    fun checkForUpdate() {
        if (!BuildConfig.ENABLE_SELF_UPDATER) {
            _ui.update { it.copy(updateState = UpdateUiState.Idle) }
            return
        }
        val cur = _ui.value.updateState
        if (cur is UpdateUiState.Checking || cur is UpdateUiState.Downloading || cur is UpdateUiState.Verifying) {
            return
        }
        _ui.update { it.copy(updateState = UpdateUiState.Checking) }
        updateJob?.cancel()
        updateJob = viewModelScope.launch(ioDispatcher) {
            try {
                repo?.let { r ->
                    runCatching { r.setSetting("last_update_check_at", System.currentTimeMillis().toString()) }
                }
                val res = GithubAppUpdater.checkLatestUpdate()
                _ui.update {
                    it.copy(
                        updateState = when (res) {
                            is UpdateCheckResult.UpToDate -> UpdateUiState.UpToDate(res.currentVersion)
                            is UpdateCheckResult.Available -> UpdateUiState.Available(res.update)
                        }
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update {
                    it.copy(updateState = UpdateUiState.Error(e.message ?: "Không thể kiểm tra cập nhật."))
                }
            }
        }
    }

    fun downloadAndVerifyUpdate(onReadyToInstall: (File) -> Unit) {
        if (!BuildConfig.ENABLE_SELF_UPDATER) return
        val cur = _ui.value.updateState
        if (cur is UpdateUiState.Downloading || cur is UpdateUiState.Verifying) return
        val available = (cur as? UpdateUiState.Available)?.update ?: return
        val totalMbStr = String.format(Locale.US, "%.1f MB", available.sizeBytes.toDouble() / (1024.0 * 1024.0))
        _ui.update {
            it.copy(
                updateState = UpdateUiState.Downloading(
                    progress = 0f,
                    progressText = "0.0 / $totalMbStr",
                    stageText = "Đang tải phiên bản v${available.versionName}..."
                )
            )
        }
        updateJob?.cancel()
        updateJob = viewModelScope.launch(ioDispatcher) {
            val activeJob = currentCoroutineContext()[Job]
            try {
                val apkFile = GithubAppUpdater.downloadAndVerifyApk(
                    context = getApplication(),
                    update = available,
                    onProgress = { read, total ->
                        val ratio = if (total > 0L) (read.toFloat() / total.toFloat()).coerceIn(0f, 1f) else 0f
                        val readMb = read.toDouble() / (1024.0 * 1024.0)
                        val totalMb = total.toDouble() / (1024.0 * 1024.0)
                        _ui.update {
                            it.copy(
                                updateState = UpdateUiState.Downloading(
                                    progress = ratio,
                                    progressText = String.format(Locale.US, "%.1f / %.1f MB", readMb, totalMb),
                                    stageText = "Đang tải phiên bản v${available.versionName}..."
                                )
                            )
                        }
                    },
                    onStage = { stage ->
                        _ui.update { it.copy(updateState = UpdateUiState.Verifying(stage)) }
                    },
                    isCancelled = { activeJob?.isActive == false }
                )
                _ui.update { it.copy(updateState = UpdateUiState.Available(available)) }
                withContext(Dispatchers.Main) {
                    onReadyToInstall(apkFile)
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                _ui.update {
                    it.copy(updateState = UpdateUiState.Error(e.message ?: "Không thể tải bản cập nhật."))
                }
            }
        }
    }

    private suspend fun updateWidgetSafe() {
        if (skipPlatformInit) return
        try {
            KotoJpWidget().updateAll(getApplication())
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            reportError("updateWidgetSafe", null, e)
        }
    }

    override fun onCleared() {
        initJob?.cancel()
        searchJob?.cancel()
        grammarSearchJob?.cancel()
        queueLoadJob?.cancel()
        updateJob?.cancel()
        autoBackupJob?.cancel()
        tts?.stop()
        tts?.shutdown()
        try {
            repo?.close()
        } catch (e: Exception) {
            reportError("onCleared", null, e)
        }
        repo = null
        super.onCleared()
    }
}
