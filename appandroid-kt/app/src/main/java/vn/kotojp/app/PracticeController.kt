package vn.kotojp.app

import android.os.SystemClock
import androidx.lifecycle.SavedStateHandle
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.coroutines.withContext
import uniffi.kotojp_core.ExamQuestion
import uniffi.kotojp_core.ExamResult
import uniffi.kotojp_core.ExamSession
import uniffi.kotojp_core.PlacementResult
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.VocabEntry
import vn.kotojp.app.data.KotoRepository
import vn.kotojp.app.state.FlashcardSessionState
import vn.kotojp.app.state.MockExamUiState
import vn.kotojp.app.state.UiState
import java.util.Locale

internal class PracticeController(
    private val scope: CoroutineScope,
    private val ioDispatcher: CoroutineDispatcher,
    private val savedStateHandle: SavedStateHandle,
    private val ui: MutableStateFlow<UiState>,
    private val repoProvider: () -> KotoRepository?,
    private val reviewMutex: Mutex,
    private val speak: (text: String, slow: Boolean) -> Unit,
    private val refreshStatsOnly: (KotoRepository) -> Unit,
    private val updateWidgetSafe: suspend () -> Unit,
    private val triggerAutoBackup: (KotoRepository) -> Unit,
    private val reportError: (tag: String, userMessage: String?, e: Exception) -> Unit
) {
    private var queueLoadJob: Job? = null
    @Volatile
    private var currentDueSessionId = 0
    @Volatile
    var pendingInitialLesson: Int? = null

    fun persistFlashcardSession(session: FlashcardSessionState) {
        savedStateHandle[KEY_FLASHCARD_INDEX] = session.index
        savedStateHandle[KEY_FLASHCARD_FLIPPED] = session.flipped
        savedStateHandle[KEY_FLASHCARD_TOTAL] = session.sessionTotal
        savedStateHandle[KEY_FLASHCARD_CORRECT] = session.sessionCorrect
    }

    fun loadDueCards(lessonFilter: Int = -1, jlptLevel: String = ui.value.activePracticeLevelFilter) {
        val r = repoProvider()
        if (r == null) {
            pendingInitialLesson = lessonFilter
            return
        }
        queueLoadJob?.cancel()
        queueLoadJob = scope.launch(ioDispatcher) {
            try {
                val effectiveLevel = if (lessonFilter > 0) "" else jlptLevel
                val (due, sessionId) = reviewMutex.withLock {
                    r.clearReviewUndo()
                    val newLimit = ui.value.newCardsPerDay
                    val nextId = currentDueSessionId + 1
                    currentDueSessionId = nextId
                    r.getDueCardsByLevel(effectiveLevel, lessonFilter, newLimit, 45) to nextId
                }
                val fresh = FlashcardSessionState()
                savedStateHandle[KEY_ACTIVE_LESSON_FILTER] = lessonFilter
                savedStateHandle[KEY_ACTIVE_PRACTICE_LEVEL_FILTER] = jlptLevel
                persistFlashcardSession(fresh)
                ui.update {
                    it.copy(
                        dueCards = due,
                        activeLessonFilter = lessonFilter,
                        activePracticeLevelFilter = jlptLevel,
                        dueSessionId = sessionId,
                        flashcardSession = fresh,
                        canUndoReview = false
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("loadDueCards", "Không thể tải thẻ ôn tập.", e)
            }
        }
    }

    fun setPracticeLevelFilter(jlptLevel: String) {
        val clean = jlptLevel.trim().uppercase(Locale.ROOT).takeIf { it in VALID_JLPT_LEVELS } ?: ""
        savedStateHandle[KEY_ACTIVE_PRACTICE_LEVEL_FILTER] = clean
        ui.update { it.copy(activePracticeLevelFilter = clean) }
        loadDueCards(lessonFilter = -1, jlptLevel = clean)
    }

    fun loadLessonPracticeCards(lesson: Int) {
        val r = repoProvider() ?: return
        queueLoadJob?.cancel()
        queueLoadJob = scope.launch(ioDispatcher) {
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
                ui.update {
                    it.copy(
                        dueCards = cards,
                        activeLessonFilter = lesson,
                        dueSessionId = sessionId,
                        flashcardSession = fresh,
                        canUndoReview = false
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("loadLessonPracticeCards", "Không thể tải bài học.", e)
            }
        }
    }

    fun loadLeechCards() {
        val r = repoProvider() ?: return
        queueLoadJob?.cancel()
        queueLoadJob = scope.launch(ioDispatcher) {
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
                ui.update {
                    it.copy(
                        dueCards = leeches,
                        activeLessonFilter = -1,
                        dueSessionId = sessionId,
                        flashcardSession = fresh,
                        canUndoReview = false
                    )
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("loadLeechCards", "Không thể tải từ hay quên.", e)
            }
        }
    }

    fun flipFlashcard(nowMs: Long = 0L) {
        var shouldSpeak: String? = null
        ui.update { st ->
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
        shouldSpeak?.let { speak(it, false) }
    }

    fun rateCurrentFlashcard(rating: ReviewRating, durationMs: Long, nextShownAtMs: Long = 0L) {
        val passed = rating != ReviewRating.AGAIN
        var ratedCard: VocabEntry? = null
        var sessionId = 0
        ui.update { cur ->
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
        val r = repoProvider() ?: return
        val snapshot = ui.value
        if (snapshot.flashcardSession.index <= 0 || !snapshot.canUndoReview) return
        val expectedSessionId = snapshot.dueSessionId
        scope.launch(ioDispatcher) {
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
                    ui.update { cur ->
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
                    ui.update { cur ->
                        if (cur.dueSessionId == expectedSessionId) cur.copy(canUndoReview = canUndo) else cur
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("undoFlashcardReview", "Không thể hoàn tác lượt ôn.", e)
            }
        }
    }

    fun restartFlashcardSession() {
        val filter = ui.value.activeLessonFilter
        if (filter > 0) loadLessonPracticeCards(filter)
        else loadDueCards(-1, ui.value.activePracticeLevelFilter)
    }

    fun shuffleRemainingDueCards(fromIndex: Int = ui.value.flashcardSession.index) {
        ui.update { st ->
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
        repoProvider()?.previewCardSchedule(vocabId)
    }

    fun submitReview(
        vocabId: String,
        rating: ReviewRating,
        durationMs: Long,
        expectedSessionId: Int? = null
    ) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                val canUndo = reviewMutex.withLock {
                    r.submitReview(vocabId, rating, durationMs.coerceIn(0L, 120_000L))
                    if (expectedSessionId == null || currentDueSessionId == expectedSessionId) {
                        r.canUndoReview()
                    } else false
                }
                ui.update { st ->
                    if (expectedSessionId == null || st.dueSessionId == expectedSessionId) {
                        st.copy(canUndoReview = canUndo)
                    } else st
                }
                refreshStatsOnly(r)
                updateWidgetSafe()
                triggerAutoBackup(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("submitReview", "Không thể lưu kết quả ôn tập.", e)
            }
        }
    }

    fun submitQuizAnswer(vocabId: String, isCorrect: Boolean, durationMs: Long) {
        val r = repoProvider() ?: return
        scope.launch(ioDispatcher) {
            try {
                reviewMutex.withLock {
                    r.submitQuizAnswer(vocabId, isCorrect, durationMs.coerceIn(0L, 120_000L))
                }
                refreshStatsOnly(r)
                updateWidgetSafe()
                triggerAutoBackup(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("submitQuizAnswer", "Không thể lưu kết quả trắc nghiệm.", e)
            }
        }
    }

    suspend fun generateQuiz(
        lesson: Int,
        mode: String,
        count: Int,
        jlptLevel: String = ui.value.activePracticeLevelFilter
    ): List<QuizQuestion> = withContext(ioDispatcher) {
        val effectiveLevel = if (lesson > 0) "" else jlptLevel
        repoProvider()?.generateQuizByLevel(effectiveLevel, lesson, mode, count) ?: emptyList()
    }

    fun addWrongVocabToSrs(vocabIds: List<String>) {
        val r = repoProvider() ?: return
        if (vocabIds.isEmpty()) return
        scope.launch(ioDispatcher) {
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
                    ui.update { it.copy(snackbarMessage = "Đã thêm $added từ sai vào hàng đợi ôn SRS!") }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                reportError("addWrongVocabToSrs", "Không thể thêm từ vào SRS.", e)
            }
        }
    }

    suspend fun generatePlacementTest(): List<ExamQuestion> = withContext(ioDispatcher) {
        repoProvider()?.generatePlacementTest() ?: emptyList()
    }

    suspend fun evaluatePlacementTest(
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): PlacementResult? = withContext(ioDispatcher) {
        repoProvider()?.evaluatePlacementTest(questions, selectedIndices)
    }

    suspend fun generateJlptMockExam(jlptLevel: String, preset: String): ExamSession? =
        withContext(ioDispatcher) {
            repoProvider()?.generateJlptMockExam(jlptLevel, preset)
        }

    fun selectMockExamLevel(level: String) {
        ui.update { it.copy(mockExam = it.mockExam.copy(selectedLevel = level)) }
    }

    fun selectMockExamPreset(preset: String) {
        ui.update { it.copy(mockExam = it.mockExam.copy(selectedPreset = preset)) }
    }

    fun startMockExam(
        level: String,
        preset: String,
        nowElapsedMs: Long = SystemClock.elapsedRealtime()
    ) {
        ui.update {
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
        scope.launch(ioDispatcher) {
            try {
                val generated = repoProvider()?.generateJlptMockExam(level, preset)
                val durationSecs = generated?.durationSecs ?: 0
                ui.update {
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
                ui.update { it.copy(mockExam = it.mockExam.copy(loading = false)) }
                reportError("startMockExam", "Không thể tạo đề thi thử.", e)
            }
        }
    }

    fun answerMockExamQuestion(questionIdx: Int, optionIdx: Int) {
        ui.update { st ->
            val cur = st.mockExam
            if (questionIdx !in cur.answers.indices) return@update st
            val nextAnswers = cur.answers.toMutableList().apply { this[questionIdx] = optionIdx }
            st.copy(mockExam = cur.copy(answers = nextAnswers))
        }
    }

    fun setMockExamQuestionIndex(index: Int) {
        ui.update { st ->
            val size = st.mockExam.session?.questions?.size ?: 0
            val bounded = if (size > 0) index.coerceIn(0, size - 1) else 0
            st.copy(mockExam = st.mockExam.copy(currentIdx = bounded))
        }
    }

    fun updateMockExamRemainingSecs(remainingSecs: Int) {
        ui.update { st ->
            st.copy(mockExam = st.mockExam.copy(remainingSecs = remainingSecs.coerceAtLeast(0)))
        }
    }

    fun submitMockExam() {
        var snapshot: MockExamUiState? = null
        ui.update { st ->
            val cur = st.mockExam
            if (cur.session == null || cur.result != null || cur.submitting) return@update st
            snapshot = cur
            st.copy(mockExam = cur.copy(submitting = true))
        }
        val active = snapshot ?: return
        val session = active.session ?: return
        val r = repoProvider() ?: run {
            ui.update { st -> st.copy(mockExam = st.mockExam.copy(submitting = false)) }
            return
        }
        scope.launch(ioDispatcher) {
            try {
                val evaluated = r.gradeJlptMockExam(
                    level = session.level,
                    preset = session.preset,
                    questions = session.questions,
                    selectedIndices = active.answers
                )
                refreshStatsOnly(r)
                ui.update { st ->
                    st.copy(mockExam = st.mockExam.copy(result = evaluated, submitting = false))
                }
                triggerAutoBackup(r)
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                ui.update { st -> st.copy(mockExam = st.mockExam.copy(submitting = false)) }
                reportError("submitMockExam", "Không thể chấm bài thi thử.", e)
            }
        }
    }

    fun markMockExamWrongAdded() {
        ui.update { st -> st.copy(mockExam = st.mockExam.copy(addedWrongToSrs = true)) }
    }

    fun resetMockExam() {
        ui.update { st ->
            st.copy(
                mockExam = MockExamUiState(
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
        val r = repoProvider() ?: return@withContext null
        val preset = if (questions.size >= 30) "full" else "quick"
        r.gradeJlptMockExam(level, preset, questions, selectedIndices).also {
            refreshStatsOnly(r)
        }
    }

    suspend fun gradeJlptMockExam(
        level: String,
        preset: String,
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): ExamResult? = withContext(ioDispatcher) {
        val r = repoProvider() ?: return@withContext null
        r.gradeJlptMockExam(level, preset, questions, selectedIndices).also {
            refreshStatsOnly(r)
        }
    }

    fun cancel() {
        queueLoadJob?.cancel()
    }

    companion object {
        const val KEY_ACTIVE_LESSON_FILTER = "active_lesson_filter"
        const val KEY_ACTIVE_PRACTICE_LEVEL_FILTER = "active_practice_level_filter"
        const val KEY_FLASHCARD_INDEX = "flashcard_index"
        const val KEY_FLASHCARD_FLIPPED = "flashcard_flipped"
        const val KEY_FLASHCARD_TOTAL = "flashcard_total"
        const val KEY_FLASHCARD_CORRECT = "flashcard_correct"
        private val VALID_JLPT_LEVELS = setOf("N5", "N4", "N3", "N2", "N1")
    }
}
