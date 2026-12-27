package vn.kotojp.app.data

import uniffi.kotojp_core.BackupImportResult
import uniffi.kotojp_core.CloudSyncOutcome
import uniffi.kotojp_core.DailyPlanStatus
import uniffi.kotojp_core.DailyStat
import uniffi.kotojp_core.DashboardStats
import uniffi.kotojp_core.DictEntry
import uniffi.kotojp_core.ExamQuestion
import uniffi.kotojp_core.ExamResult
import uniffi.kotojp_core.ExamSession
import uniffi.kotojp_core.GrammarCardEntry
import uniffi.kotojp_core.GrammarEntry
import uniffi.kotojp_core.KanaItem
import uniffi.kotojp_core.KanjiInfo
import uniffi.kotojp_core.KotoJpCore
import uniffi.kotojp_core.LessonSummary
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
    fun generatePlacementTest(): List<ExamQuestion> = emptyList()
    fun evaluatePlacementTest(
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): PlacementResult? = null
    fun listKanaChart(script: String): List<KanaItem> = emptyList()
    fun exportAnkiTsv(jlptLevel: String, lessonFilter: Int): String = ""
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

class CoreKotoRepository(private val core: KotoJpCore) : KotoRepository {
    override fun getVocabById(id: String): VocabEntry? = core.getVocabById(id)

    override fun quickLookupFiltered(
        query: String,
        sourceFilter: Int,
        lessonFilter: Int,
        limit: Int,
        offset: Int
    ): QuickLookupResult = core.quickLookupFiltered(query, sourceFilter, lessonFilter, limit, offset)

    override fun quickLookupWithLevel(
        query: String,
        sourceFilter: Int,
        lessonFilter: Int,
        jlptLevel: String,
        limit: Int,
        offset: Int
    ): QuickLookupResult = core.quickLookupWithLevel(query, sourceFilter, lessonFilter, jlptLevel, limit, offset)

    override fun getDashboardStats(): DashboardStats = core.getDashboardStats()
    override fun getDailyPlanStatus(): DailyPlanStatus = core.getDailyPlanStatus()
    override fun getLessonSummaries(): List<LessonSummary> = core.getLessonSummaries()

    override fun getDueCards(lessonFilter: Int, newLimit: Int, totalLimit: Int): List<VocabEntry> =
        core.getDueCards(lessonFilter, newLimit, totalLimit)

    override fun getDueCardsByLevel(
        jlptLevel: String,
        lessonFilter: Int,
        newLimit: Int,
        totalLimit: Int
    ): List<VocabEntry> = core.getDueCardsByLevel(jlptLevel, lessonFilter, newLimit, totalLimit)

    override fun getLessonPracticeCards(lesson: Int, limit: Int): List<VocabEntry> =
        core.getLessonPracticeCards(lesson, limit)

    override fun getLeechWords(limit: Int): List<VocabEntry> = core.getLeechWords(limit)

    override fun submitReview(vocabId: String, rating: ReviewRating, durationMs: Long): SrsCardRecord =
        core.submitReview(vocabId, rating, durationMs)

    override fun undoLastReview(): String? = core.undoLastReview()
    override fun canUndoReview(): Boolean = core.canUndoReview()
    override fun clearReviewUndo() = core.clearReviewUndo()
    override fun previewCardSchedule(vocabId: String): SchedulePreview = core.previewCardSchedule(vocabId)

    override fun submitQuizAnswer(vocabId: String, isCorrect: Boolean, durationMs: Long): SrsCardRecord =
        core.submitQuizAnswer(vocabId, isCorrect, durationMs)

    override fun generateQuiz(lessonFilter: Int, mode: String, count: Int): List<QuizQuestion> =
        core.generateQuiz(lessonFilter, mode, count)

    override fun generateQuizByLevel(
        jlptLevel: String,
        lessonFilter: Int,
        mode: String,
        count: Int
    ): List<QuizQuestion> = core.generateQuizByLevel(jlptLevel, lessonFilter, mode, count)

    override fun toggleFavorite(vocabId: String): Boolean = core.toggleFavorite(vocabId)
    override fun toggleMastered(vocabId: String): Boolean = core.toggleMastered(vocabId)
    override fun mineDictEntryToSrs(dictId: String): VocabEntry = core.mineDictEntryToSrs(dictId)
    override fun getUserNote(vocabId: String): String = core.getUserNote(vocabId)
    override fun setUserNote(vocabId: String, note: String) = core.setUserNote(vocabId, note)
    override fun lookupKanjiBreakdown(text: String): List<KanjiInfo> = core.lookupKanjiBreakdown(text)
    override fun findKanjiCompounds(kanjiCh: String, limit: Int): List<DictEntry> =
        core.findKanjiCompounds(kanjiCh, limit)
    override fun grammarCount(): Int = core.grammarCount()
    override fun searchGrammar(query: String, levelFilter: String, limit: Int): List<GrammarEntry> =
        core.searchGrammar(query, levelFilter, limit)
    override fun toggleGrammarMastered(grammarId: String): Boolean = core.toggleGrammarMastered(grammarId)
    override fun listMasteredGrammarIds(): List<String> = core.listMasteredGrammarIds()
    override fun generateGrammarQuiz(jlptLevel: String, count: Int): List<QuizQuestion> =
        core.generateGrammarQuiz(jlptLevel, count)
    override fun generateGrammarQuizByMode(jlptLevel: String, mode: String, count: Int): List<QuizQuestion> =
        core.generateGrammarQuizByMode(jlptLevel, mode, count)
    override fun grammarDueCount(jlptLevel: String): Int = core.grammarDueCount(jlptLevel)
    override fun getDueGrammarCards(jlptLevel: String, newLimit: Int, totalLimit: Int): List<GrammarCardEntry> =
        core.getDueGrammarCards(jlptLevel, newLimit, totalLimit)
    override fun previewGrammarSchedule(grammarId: String): SchedulePreview =
        core.previewGrammarSchedule(grammarId)
    override fun submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Long): SrsCardRecord =
        core.submitGrammarReview(grammarId, rating, durationMs)
    override fun readingCount(): Int = core.readingCount()
    override fun listReadingPassages(jlptLevel: String, limit: Int): List<ReadingPassageSummary> =
        core.listReadingPassages(jlptLevel, limit)
    override fun getReadingPassage(readingId: String): ReadingPassageDetail? =
        core.getReadingPassage(readingId)
    override fun submitReadingResult(readingId: String, score: Int, total: Int) =
        core.submitReadingResult(readingId, score, total)
    override fun generateJlptMockExam(jlptLevel: String, preset: String): ExamSession =
        core.generateJlptMockExam(jlptLevel, preset)
    override fun evaluateJlptMockExam(
        level: String,
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): ExamResult = core.evaluateJlptMockExam(level, questions, selectedIndices)
    override fun generatePlacementTest(): List<ExamQuestion> = core.generatePlacementTest()
    override fun evaluatePlacementTest(
        questions: List<ExamQuestion>,
        selectedIndices: List<Int>
    ): PlacementResult = core.evaluatePlacementTest(questions, selectedIndices)
    override fun listKanaChart(script: String): List<KanaItem> = coreListKanaChart(script)
    override fun exportAnkiTsv(jlptLevel: String, lessonFilter: Int): String =
        core.exportAnkiTsv(jlptLevel, lessonFilter)

    override fun getSearchHistory(limit: Int): List<String> = core.getSearchHistory(limit)
    override fun recordSearchHistory(query: String) = core.recordSearchHistory(query)
    override fun clearSearchHistory() = core.clearSearchHistory()
    override fun customVocabCount(): Int = core.customVocabCount()
    override fun getReviewForecast(days: Int): List<DailyStat> = core.getReviewForecast(days)
    override fun getCardMaturityStats(): MaturityStats = core.getCardMaturityStats()
    override fun exportBackupJson(): String = core.exportBackupJson()
    override fun importBackupJson(jsonStr: String): BackupImportResult = core.importBackupJson(jsonStr)
    override fun mergeCloudBackupAndExport(existingContent: String?, passphrase: String?): CloudSyncOutcome =
        core.mergeCloudBackupAndExport(existingContent, passphrase)
    override fun importLegacyProgressJson(jsonStr: String): Int = core.importLegacyProgressJson(jsonStr)
    override fun getSetting(key: String): String? = core.getSetting(key)
    override fun setSetting(key: String, value: String) = core.setSetting(key, value)
    override fun close() = core.close()
}
