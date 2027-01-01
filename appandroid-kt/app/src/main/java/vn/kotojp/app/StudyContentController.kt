package vn.kotojp.app

import androidx.lifecycle.SavedStateHandle
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.ConjugationRow
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.GrammarCardEntry
import uniffi.kotojp_core.KanjiCardEntry
import uniffi.kotojp_core.KanjiInfo
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReadingPassageDetail
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.RubySegment
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.VocabEntry
import uniffi.kotojp_core.conjugateWord
import uniffi.kotojp_core.parseFurigana
import uniffi.kotojp_core.romajiToKana
import vn.kotojp.app.data.KotoRepository
import vn.kotojp.app.state.UiState
import java.util.Locale

internal class StudyContentController(
    private val scope: CoroutineScope,
    private val ioDispatcher: CoroutineDispatcher,
    private val savedStateHandle: SavedStateHandle,
    private val ui: MutableStateFlow<UiState>,
    private val repoProvider: () -> KotoRepository?,
    private val reviewMutex: Mutex,
    private val refreshStatsOnly: (KotoRepository) -> Unit,
    private val updateWidgetSafe: suspend () -> Unit,
    private val triggerAutoBackup: (KotoRepository) -> Unit,
    private val reportError: (tag: String, userMessage: String?, e: Exception) -> Unit
) {
    private var searchJob: Job? = null
    private var grammarSearchJob: Job? = null
    private var kanjiLoadJob: Job? = null

    @Volatile
    var activeGrammarLevelFilter = ""
        private set

    @Volatile
    var lastQuery = ""
        private set

    @Volatile
    var lastSourceFilter = 0

    @Volatile
    var lastLessonFilter = -1

    @Volatile
    var lastLevelFilter = ""

    fun persistDictFilters() {
        savedStateHandle[KEY_DICT_SOURCE_FILTER] = lastSourceFilter
        savedStateHandle[KEY_DICT_LESSON_FILTER] = lastLessonFilter
        savedStateHandle[KEY_DICT_LEVEL_FILTER] = lastLevelFilter
    }

    fun refreshSearch(r: KotoRepository) {
        val dictRes = r.quickLookupWithLevel(lastQuery, lastSourceFilter, lastLessonFilter, lastLevelFilter, 100, 0)
        val history = r.getSearchHistory(10)
        ui.update {
            it.copy(
                activeDictSourceFilter = lastSourceFilter,
                activeDictLessonFilter = lastLessonFilter,
                activeDictLevelFilter = lastLevelFilter,
                dictEntries = dictRes.entries,
                dictDeinflections = dictRes.deinflections,
                searchHistory = history
            )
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
        ui.update {
            it.copy(
                activeDictSourceFilter = sourceFilter,
                activeDictLessonFilter = lessonFilter,
                activeDictLevelFilter = jlptLevel
            )
        }
        val r = repoProvider() ?: return
        searchJob?.cancel()
        searchJob = scope.launch(ioDispatcher) {
            if (!immediate) delay(120)
            try {
                val res = r.quickLookupWithLevel(query, sourceFilter, lessonFilter, jlptLevel, limit, 0)
                ui.update {
                    it.copy(
                        dictEntries = res.entries,
                        dictDeinflections = res.deinflections,
                        activeDictSourceFilter = sourceFilter,
                        activeDictLessonFilter = lessonFilter,
                        activeDictLevelFilter = jlptLevel
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("quickLookupDict", "Tra từ thất bại.", e)
            }
        }
    }

    suspend fun getVocabById(id: String): VocabEntry? =
        withContext(ioDispatcher) { repoProvider()?.getVocabById(id) }

    fun recordSearchQuery(query: String) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                r.recordSearchHistory(query)
                ui.update { it.copy(searchHistory = r.getSearchHistory(10)) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("recordSearchQuery", null, e)
            }
        }
    }

    fun clearSearchHistory() {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                r.clearSearchHistory()
                ui.update { it.copy(searchHistory = emptyList()) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("clearSearchHistory", "Không thể xóa lịch sử tìm kiếm.", e)
            }
        }
    }

    fun loadKanjiByLevel(jlptLevel: String, limit: Int = 500) {
        val clean = jlptLevel.trim().uppercase(Locale.ROOT).takeIf { it in VALID_JLPT_LEVELS } ?: "N5"
        ui.update { it.copy(activeKanjiLevelFilter = clean) }
        val r = repoProvider() ?: return
        kanjiLoadJob?.cancel()
        kanjiLoadJob = scope.launch(ioDispatcher) {
            try {
                val items = r.listKanjiByLevel(clean, limit)
                val summary = r.getLevelProgressSummary(clean)
                ui.update {
                    it.copy(
                        kanjiEntries = items,
                        levelProgress = if (KotoJpViewModel.scopeLevelForQuery(it.targetJlptLevel).ifBlank { "N5" } == clean) summary else it.levelProgress
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("loadKanjiByLevel", "Không thể tải danh sách Kanji.", e)
            }
        }
    }

    suspend fun getDueKanjiCards(
        jlptLevel: String,
        newLimit: Int = 15,
        totalLimit: Int = 30
    ): List<KanjiCardEntry> = withContext(ioDispatcher) {
        repoProvider()?.getDueKanjiCards(jlptLevel, newLimit, totalLimit) ?: emptyList()
    }

    fun submitKanjiReview(kanjiChar: String, rating: ReviewRating, strokeScore: Int, durationMs: Long) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                val updated = reviewMutex.withLock {
                    r.submitKanjiReview(kanjiChar, rating, strokeScore.coerceIn(0, 100), durationMs.coerceIn(0L, 120_000L))
                }
                if (updated != null) {
                    ui.update { st ->
                        st.copy(
                            kanjiEntries = st.kanjiEntries.map { entry ->
                                if (entry.info.character == kanjiChar) updated else entry
                            }
                        )
                    }
                }
                refreshStatsOnly(r)
                updateWidgetSafe()
                triggerAutoBackup(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("submitKanjiReview", "Không thể lưu kết quả ôn Kanji.", e)
            }
        }
    }

    fun searchGrammar(query: String, levelFilter: String = "") {
        activeGrammarLevelFilter = levelFilter
        val r = repoProvider() ?: return
        grammarSearchJob?.cancel()
        grammarSearchJob = scope.launch(ioDispatcher) {
            if (query.isNotEmpty()) delay(100)
            try {
                val items = r.searchGrammar(query, levelFilter, 500)
                val due = r.grammarDueCount(levelFilter)
                ui.update { it.copy(grammarEntries = items, grammarDueCount = due) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("searchGrammar", "Không thể tìm mẫu ngữ pháp.", e)
            }
        }
    }

    fun toggleGrammarMastered(grammarId: String) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                val mastered = r.toggleGrammarMastered(grammarId)
                ui.update { st ->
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

    suspend fun generateGrammarQuiz(levelFilter: String, count: Int = 10, mode: String = "meaning"): List<QuizQuestion> =
        withContext(ioDispatcher) { repoProvider()?.generateGrammarQuizByMode(levelFilter, mode, count) ?: emptyList() }

    suspend fun getDueGrammarCards(jlptLevel: String, newLimit: Int = 15, totalLimit: Int = 30): List<GrammarCardEntry> =
        withContext(ioDispatcher) { repoProvider()?.getDueGrammarCards(jlptLevel, newLimit, totalLimit) ?: emptyList() }

    suspend fun previewGrammarSchedule(grammarId: String): SchedulePreview? =
        withContext(ioDispatcher) { repoProvider()?.previewGrammarSchedule(grammarId) }

    fun submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Long) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                val (mastered, due) = reviewMutex.withLock {
                    r.submitGrammarReview(grammarId, rating, durationMs.coerceIn(0L, 120_000L))
                    r.listMasteredGrammarIds().toSet() to r.grammarDueCount(activeGrammarLevelFilter)
                }
                ui.update { it.copy(masteredGrammarIds = mastered, grammarDueCount = due) }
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
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                val list = r.listReadingPassages(jlptLevel, 100)
                ui.update { it.copy(readingPassages = list) }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("loadReadingPassages", "Không thể tải danh sách bài đọc.", e)
            }
        }
    }

    suspend fun getReadingPassage(readingId: String): ReadingPassageDetail? =
        withContext(ioDispatcher) { repoProvider()?.getReadingPassage(readingId) }

    fun submitReadingResult(readingId: String, score: Int, total: Int) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                r.submitReadingResult(readingId, score, total)
                val updated = r.listReadingPassages("", 100)
                ui.update { it.copy(readingPassages = updated) }
                refreshStatsOnly(r)
                triggerAutoBackup(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("submitReadingResult", "Không thể lưu kết quả đọc hiểu.", e)
            }
        }
    }

    suspend fun exportAnkiTsv(jlptLevel: String = "", lessonFilter: Int = -1): String? =
        withContext(ioDispatcher) { repoProvider()?.exportAnkiTsv(jlptLevel, lessonFilter) }

    suspend fun lookupKanji(text: String): List<KanjiInfo> =
        withContext(ioDispatcher) { repoProvider()?.lookupKanjiBreakdown(text) ?: emptyList() }

    suspend fun findKanjiCompounds(ch: String): List<DictEntry> =
        withContext(ioDispatcher) { repoProvider()?.findKanjiCompounds(ch, 10) ?: emptyList() }

    fun getConjugations(surface: String, reading: String, posTags: String): List<ConjugationRow> =
        runCatching { conjugateWord(surface, reading, posTags) }.getOrDefault(emptyList())

    fun convertRomajiToKana(raw: String): String =
        runCatching { romajiToKana(raw) }.getOrDefault(raw)

    suspend fun getUserNote(vocabId: String): String =
        withContext(ioDispatcher) { repoProvider()?.getUserNote(vocabId).orEmpty() }

    fun setUserNote(vocabId: String, note: String) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try { r.setUserNote(vocabId, note) }
            catch (e: CancellationException) { throw e }
            catch (e: Exception) { reportError("setUserNote", "Không thể lưu ghi chú.", e) }
        }
    }

    fun mineDictEntryToSrs(dictId: String, onDone: (VocabEntry?) -> Unit = {}) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            var mined: VocabEntry? = null
            try {
                mined = r.mineDictEntryToSrs(dictId)
                refreshStatsOnly(r)
                refreshSearch(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("mineDictEntryToSrs", "Không thể thêm từ vào SRS.", e)
            }
            withContext(Dispatchers.Main) { onDone(mined) }
        }
    }

    fun toggleFavorite(vocabId: String) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                val fav = r.toggleFavorite(vocabId)
                ui.update { st ->
                    st.copy(dueCards = st.dueCards.map { card -> if (card.id == vocabId) card.copy(isFavorite = fav) else card })
                }
                refreshStatsOnly(r)
                refreshSearch(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("toggleFavorite", "Không thể cập nhật yêu thích.", e)
            }
        }
    }

    fun toggleMastered(vocabId: String) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                r.toggleMastered(vocabId)
                refreshStatsOnly(r)
                refreshSearch(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("toggleMastered", "Không thể cập nhật trạng thái thuộc.", e)
            }
        }
    }

    suspend fun getFurigana(v: VocabEntry): List<RubySegment> =
        withContext(ioDispatcher) { runCatching { parseFurigana(v.kanji, v.hiragana) }.getOrDefault(emptyList()) }

    fun cancel() {
        searchJob?.cancel()
        grammarSearchJob?.cancel()
        kanjiLoadJob?.cancel()
    }

    companion object {
        const val KEY_DICT_SOURCE_FILTER = "dict_source_filter"
        const val KEY_DICT_LESSON_FILTER = "dict_lesson_filter"
        const val KEY_DICT_LEVEL_FILTER = "dict_level_filter"
        private val VALID_JLPT_LEVELS = setOf("N5", "N4", "N3", "N2", "N1")
    }
}
