package vn.kotojp.app.data

import uniffi.kotojp_core.BackupImportResult
import uniffi.kotojp_core.CloudSyncOutcome
import uniffi.kotojp_core.DailyPlanStatus
import uniffi.kotojp_core.DailyStat
import uniffi.kotojp_core.DashboardStats
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.ExamHistoryRecord
import uniffi.kotojp_core.ExamQuestion
import uniffi.kotojp_core.ExamResult
import uniffi.kotojp_core.ExamSession
import uniffi.kotojp_core.GrammarCardEntry
import uniffi.kotojp_core.GrammarEntry
import uniffi.kotojp_core.KanaItem
import uniffi.kotojp_core.KanjiCardEntry
import uniffi.kotojp_core.KanjiInfo
import uniffi.kotojp_core.KotoJpCore
import uniffi.kotojp_core.LessonSummary
import uniffi.kotojp_core.LevelProgressSummary
import uniffi.kotojp_core.MaturityStats
import uniffi.kotojp_core.PlacementResult
import uniffi.kotojp_core.QuickLookupResult
import uniffi.kotojp_core.QuizQuestion
import uniffi.kotojp_core.ReadingPassageDetail
import uniffi.kotojp_core.ReadingPassageSummary
import uniffi.kotojp_core.ReviewRating
import uniffi.kotojp_core.SchedulePreview
import uniffi.kotojp_core.SrsCardRecord
import uniffi.kotojp_core.VocabEntry
import uniffi.kotojp_core.listKanaChart as coreListKanaChart

interface KotoRepository {
    fun getVocabById(id: String): VocabEntry?
    fun quickLookupFiltered(
        query: String,
        sourceFilter: Int,
        lessonFilter: Int,
        limit: Int,
        offset: Int
    ): QuickLookupResult
    fun quickLookupWithLevel(
        query: String,
        sourceFilter: Int,
        lessonFilter: Int,
        jlptLevel: String,
        limit: Int,
        offset: Int
    ): QuickLookupResult = quickLookupFiltered(query, sourceFilter, lessonFilter, limit, offset)
    fun getDashboardStats(): DashboardStats
    fun getDailyPlanStatus(): DailyPlanStatus? = null
    fun getDailyPlanStatusForLevel(jlptLevel: String): DailyPlanStatus? = getDailyPlanStatus()
    fun getLevelProgressSummary(jlptLevel: String): LevelProgressSummary? = null
    fun getAllLevelProgress(): List<LevelProgressSummary> = emptyList()
    fun getLessonSummaries(): List<LessonSummary>
    fun getDueCards(lessonFilter: Int, newLimit: Int, totalLimit: Int): List<VocabEntry>
    fun getDueCardsByLevel(
        jlptLevel: String,
        lessonFilter: Int,
        newLimit: Int,
        totalLimit: Int
    ): List<VocabEntry> = getDueCards(lessonFilter, newLimit, totalLimit)
    fun getLessonPracticeCards(lesson: Int, limit: Int): List<VocabEntry>
    fun getLeechWords(limit: Int): List<VocabEntry>
    fun submitReview(vocabId: String, rating: ReviewRating, durationMs: Long): SrsCardRecord
    fun undoLastReview(): String?
    fun canUndoReview(): Boolean
    fun clearReviewUndo()
    fun previewCardSchedule(vocabId: String): SchedulePreview
    fun submitQuizAnswer(vocabId: String, isCorrect: Boolean, durationMs: Long): SrsCardRecord
    fun generateQuiz(lessonFilter: Int, mode: String, count: Int): List<QuizQuestion>
    fun generateQuizByLevel(
        jlptLevel: String,
        lessonFilter: Int,
        mode: String,
        count: Int
    ): List<QuizQuestion> = generateQuiz(lessonFilter, mode, count)
    fun toggleFavorite(vocabId: String): Boolean
    fun toggleMastered(vocabId: String): Boolean
    fun mineDictEntryToSrs(dictId: String): VocabEntry
    fun getUserNote(vocabId: String): String
    fun setUserNote(vocabId: String, note: String)
    fun lookupKanjiBreakdown(text: String): List<KanjiInfo>
    fun findKanjiCompounds(kanjiCh: String, limit: Int): List<DictEntry>
    fun getDueKanjiCards(jlptLevel: String, newLimit: Int, totalLimit: Int): List<KanjiCardEntry> = emptyList()
    fun submitKanjiReview(
        kanjiChar: String,
        rating: ReviewRating,
        strokeScore: Int,
        durationMs: Long
    ): KanjiCardEntry? = null
    fun listKanjiByLevel(jlptLevel: String, limit: Int): List<KanjiCardEntry> = emptyList()
    fun grammarCount(): Int
    fun searchGrammar(query: String, levelFilter: String, limit: Int): List<GrammarEntry>
    fun toggleGrammarMastered(grammarId: String): Boolean = false
    fun listMasteredGrammarIds(): List<String> = emptyList()
    fun generateGrammarQuiz(jlptLevel: String, count: Int): List<QuizQuestion> = emptyList()
    fun generateGrammarQuizByMode(jlptLevel: String, mode: String, count: Int): List<QuizQuestion> =
        generateGrammarQuiz(jlptLevel, count)
    fun grammarDueCount(jlptLevel: String): Int = 0
    fun getDueGrammarCards(jlptLevel: String, newLimit: Int, totalLimit: Int): List<GrammarCardEntry> = emptyList()
    fun previewGrammarSchedule(grammarId: String): SchedulePreview? = null
    fun submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Long): SrsCardRecord? = null
    fun readingCount(): Int = 0
    fun listReadingPassages(jlptLevel: String, limit: Int): List<ReadingPassageSummary> = emptyList()
    fun getReadingPassage(readingId: String): ReadingPassageDetail? = null
    fun submitReadingResult(readingId: String, score: Int, total: Int) {}
    fun generateJlptMockExam(jlptLevel: String, preset: String): ExamSession? = null
    fun evaluateJlptMockExam(
        level: String,
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): ExamResult? = null
    fun gradeJlptMockExam(
        level: String,
        preset: String,
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): ExamResult? = evaluateJlptMockExam(level, questions, selectedIndices)
    fun getExamHistory(jlptLevel: String, limit: Int): List<ExamHistoryRecord> = emptyList()
    fun generatePlacementTest(): List<ExamQuestion> = emptyList()
    fun evaluatePlacementTest(
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): PlacementResult? = null
    fun listKanaChart(script: String): List<KanaItem> = emptyList()
    fun exportAnkiTsv(jlptLevel: String, lessonFilter: Int): String = ""
    fun importAnkiTsv(tsvContent: String): BackupImportResult? = null
    fun getSearchHistory(limit: Int): List<String>
    fun recordSearchHistory(query: String)
    fun clearSearchHistory()
    fun customVocabCount(): Int
    fun getReviewForecast(days: Int): List<DailyStat>
    fun getCardMaturityStats(): MaturityStats
    fun exportBackupJson(): String
    fun importBackupJson(jsonStr: String): BackupImportResult
    fun mergeCloudBackupAndExport(existingContent: String?, passphrase: String?): CloudSyncOutcome =
        CloudSyncOutcome(
            mergedContent = exportBackupJson(),
            cardsMerged = 0,
            cardsUpdated = 0,
            logsAdded = 0,
            grammarMerged = 0,
            readingMerged = 0,
            hadRemote = existingContent != null
        )
    fun importLegacyProgressJson(jsonStr: String): Int
    fun getSetting(key: String): String?
    fun setSetting(key: String, value: String)
    fun close()
}

class CoreKotoRepository(private val lease: KotoCoreLease) : KotoRepository {
    private fun <T> withCore(block: (KotoJpCore) -> T): T =
        lease.withCore(block)

    override fun getVocabById(id: String): VocabEntry? = withCore { it.getVocabById(id) }

    override fun quickLookupFiltered(
        query: String,
        sourceFilter: Int,
        lessonFilter: Int,
        limit: Int,
        offset: Int
    ): QuickLookupResult = withCore { it.quickLookupFiltered(query, sourceFilter, lessonFilter, limit, offset) }

    override fun quickLookupWithLevel(
        query: String,
        sourceFilter: Int,
        lessonFilter: Int,
        jlptLevel: String,
        limit: Int,
        offset: Int
    ): QuickLookupResult = withCore { it.quickLookupWithLevel(query, sourceFilter, lessonFilter, jlptLevel, limit, offset) }

    override fun getDashboardStats(): DashboardStats = withCore { it.getDashboardStats() }
    override fun getDailyPlanStatus(): DailyPlanStatus = withCore { it.getDailyPlanStatus() }
    override fun getDailyPlanStatusForLevel(jlptLevel: String): DailyPlanStatus =
        withCore { it.getDailyPlanStatusForLevel(jlptLevel) }
    override fun getLevelProgressSummary(jlptLevel: String): LevelProgressSummary =
        withCore { it.getLevelProgressSummary(jlptLevel) }
    override fun getAllLevelProgress(): List<LevelProgressSummary> =
        withCore { it.getAllLevelProgress() }
    override fun getLessonSummaries(): List<LessonSummary> = withCore { it.getLessonSummaries() }

    override fun getDueCards(lessonFilter: Int, newLimit: Int, totalLimit: Int): List<VocabEntry> =
        withCore { it.getDueCards(lessonFilter, newLimit, totalLimit) }

    override fun getDueCardsByLevel(
        jlptLevel: String,
        lessonFilter: Int,
        newLimit: Int,
        totalLimit: Int
    ): List<VocabEntry> = withCore { it.getDueCardsByLevel(jlptLevel, lessonFilter, newLimit, totalLimit) }

    override fun getLessonPracticeCards(lesson: Int, limit: Int): List<VocabEntry> =
        withCore { it.getLessonPracticeCards(lesson, limit) }

    override fun getLeechWords(limit: Int): List<VocabEntry> = withCore { it.getLeechWords(limit) }

    override fun submitReview(vocabId: String, rating: ReviewRating, durationMs: Long): SrsCardRecord =
        withCore { it.submitReview(vocabId, rating, durationMs) }

    override fun undoLastReview(): String? = withCore { it.undoLastReview() }
    override fun canUndoReview(): Boolean = withCore { it.canUndoReview() }
    override fun clearReviewUndo() = withCore { it.clearReviewUndo() }
    override fun previewCardSchedule(vocabId: String): SchedulePreview = withCore { it.previewCardSchedule(vocabId) }

    override fun submitQuizAnswer(vocabId: String, isCorrect: Boolean, durationMs: Long): SrsCardRecord =
        withCore { it.submitQuizAnswer(vocabId, isCorrect, durationMs) }

    override fun generateQuiz(lessonFilter: Int, mode: String, count: Int): List<QuizQuestion> =
        withCore { it.generateQuiz(lessonFilter, mode, count) }

    override fun generateQuizByLevel(
        jlptLevel: String,
        lessonFilter: Int,
        mode: String,
        count: Int
    ): List<QuizQuestion> = withCore { it.generateQuizByLevel(jlptLevel, lessonFilter, mode, count) }

    override fun toggleFavorite(vocabId: String): Boolean = withCore { it.toggleFavorite(vocabId) }
    override fun toggleMastered(vocabId: String): Boolean = withCore { it.toggleMastered(vocabId) }
    override fun mineDictEntryToSrs(dictId: String): VocabEntry = withCore { it.mineDictEntryToSrs(dictId) }
    override fun getUserNote(vocabId: String): String = withCore { it.getUserNote(vocabId) }
    override fun setUserNote(vocabId: String, note: String) = withCore { it.setUserNote(vocabId, note) }
    override fun lookupKanjiBreakdown(text: String): List<KanjiInfo> = withCore { it.lookupKanjiBreakdown(text) }
    override fun findKanjiCompounds(kanjiCh: String, limit: Int): List<DictEntry> =
        withCore { it.findKanjiCompounds(kanjiCh, limit) }
    override fun getDueKanjiCards(jlptLevel: String, newLimit: Int, totalLimit: Int): List<KanjiCardEntry> =
        withCore { it.getDueKanjiCards(jlptLevel, newLimit, totalLimit) }
    override fun submitKanjiReview(
        kanjiChar: String,
        rating: ReviewRating,
        strokeScore: Int,
        durationMs: Long
    ): KanjiCardEntry = withCore { it.submitKanjiReview(kanjiChar, rating, strokeScore, durationMs) }
    override fun listKanjiByLevel(jlptLevel: String, limit: Int): List<KanjiCardEntry> =
        withCore { it.listKanjiByLevel(jlptLevel, limit) }
    override fun grammarCount(): Int = withCore { it.grammarCount() }
    override fun searchGrammar(query: String, levelFilter: String, limit: Int): List<GrammarEntry> =
        withCore { it.searchGrammar(query, levelFilter, limit) }
    override fun toggleGrammarMastered(grammarId: String): Boolean = withCore { it.toggleGrammarMastered(grammarId) }
    override fun listMasteredGrammarIds(): List<String> = withCore { it.listMasteredGrammarIds() }
    override fun generateGrammarQuiz(jlptLevel: String, count: Int): List<QuizQuestion> =
        withCore { it.generateGrammarQuiz(jlptLevel, count) }
    override fun generateGrammarQuizByMode(jlptLevel: String, mode: String, count: Int): List<QuizQuestion> =
        withCore { it.generateGrammarQuizByMode(jlptLevel, mode, count) }
    override fun grammarDueCount(jlptLevel: String): Int = withCore { it.grammarDueCount(jlptLevel) }
    override fun getDueGrammarCards(jlptLevel: String, newLimit: Int, totalLimit: Int): List<GrammarCardEntry> =
        withCore { it.getDueGrammarCards(jlptLevel, newLimit, totalLimit) }
    override fun previewGrammarSchedule(grammarId: String): SchedulePreview =
        withCore { it.previewGrammarSchedule(grammarId) }
    override fun submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Long): SrsCardRecord =
        withCore { it.submitGrammarReview(grammarId, rating, durationMs) }
    override fun readingCount(): Int = withCore { it.readingCount() }
    override fun listReadingPassages(jlptLevel: String, limit: Int): List<ReadingPassageSummary> =
        withCore { it.listReadingPassages(jlptLevel, limit) }
    override fun getReadingPassage(readingId: String): ReadingPassageDetail? =
        withCore { it.getReadingPassage(readingId) }
    override fun submitReadingResult(readingId: String, score: Int, total: Int) =
        withCore { it.submitReadingResult(readingId, score, total) }
    override fun generateJlptMockExam(jlptLevel: String, preset: String): ExamSession =
        withCore { it.generateJlptMockExam(jlptLevel, preset) }
    override fun evaluateJlptMockExam(
        level: String,
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): ExamResult = withCore { it.evaluateJlptMockExam(level, questions, selectedIndices) }
    override fun gradeJlptMockExam(
        level: String,
        preset: String,
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): ExamResult = withCore { it.gradeJlptMockExam(level, preset, questions, selectedIndices) }
    override fun getExamHistory(jlptLevel: String, limit: Int): List<ExamHistoryRecord> =
        withCore { it.getExamHistory(jlptLevel, limit) }
    override fun generatePlacementTest(): List<ExamQuestion> = withCore { it.generatePlacementTest() }
    override fun evaluatePlacementTest(
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): PlacementResult = withCore { it.evaluatePlacementTest(questions, selectedIndices) }
    override fun listKanaChart(script: String): List<KanaItem> = coreListKanaChart(script)
    override fun exportAnkiTsv(jlptLevel: String, lessonFilter: Int): String =
        withCore { it.exportAnkiTsv(jlptLevel, lessonFilter) }
    override fun importAnkiTsv(tsvContent: String): BackupImportResult =
        withCore { it.importAnkiTsv(tsvContent) }

    override fun getSearchHistory(limit: Int): List<String> = withCore { it.getSearchHistory(limit) }
    override fun recordSearchHistory(query: String) = withCore { it.recordSearchHistory(query) }
    override fun clearSearchHistory() = withCore { it.clearSearchHistory() }
    override fun customVocabCount(): Int = withCore { it.customVocabCount() }
    override fun getReviewForecast(days: Int): List<DailyStat> = withCore { it.getReviewForecast(days) }
    override fun getCardMaturityStats(): MaturityStats = withCore { it.getCardMaturityStats() }
    override fun exportBackupJson(): String = withCore { it.exportBackupJson() }
    override fun importBackupJson(jsonStr: String): BackupImportResult = withCore { it.importBackupJson(jsonStr) }
    override fun mergeCloudBackupAndExport(existingContent: String?, passphrase: String?): CloudSyncOutcome =
        withCore { it.mergeCloudBackupAndExport(existingContent, passphrase) }
    override fun importLegacyProgressJson(jsonStr: String): Int = withCore { it.importLegacyProgressJson(jsonStr) }
    override fun getSetting(key: String): String? = withCore { it.getSetting(key) }
    override fun setSetting(key: String, value: String) = withCore { it.setSetting(key, value) }
    override fun close() = lease.close()
}
