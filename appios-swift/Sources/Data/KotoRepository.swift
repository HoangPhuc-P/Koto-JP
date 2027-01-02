import Foundation
import WidgetKit

enum KotoRepositoryError: LocalizedError {
    case missingBundledPack(String)

    var errorDescription: String? {
        switch self {
        case .missingBundledPack(let name):
            return "Không tìm thấy gói dữ liệu ngoại tuyến: \(name)"
        }
    }
}

/// Thread-safe Swift actor wrapper around the UniFFI `KotoJpCore` SQLite engine.
actor KotoRepository {
    private let core: KotoJpCore

    init() throws {
        let dbURL = try Self.resolveDatabaseURL()
        self.core = try KotoJpCore.open(dbPath: dbURL.path)
    }

    private static func resolveDatabaseURL() throws -> URL {
        let fm = FileManager.default
        let baseDir: URL
        if let appSupport = fm.urls(for: .applicationSupportDirectory, in: .userDomainMask).first {
            baseDir = appSupport.appendingPathComponent("KotoJP", isDirectory: true)
        } else {
            baseDir = fm.temporaryDirectory.appendingPathComponent("KotoJP", isDirectory: true)
        }
        try fm.createDirectory(at: baseDir, withIntermediateDirectories: true)
        return baseDir.appendingPathComponent("kotojp.db")
    }

    private static func loadBundledGzip(baseName: String) throws -> Data {
        let candidates: [URL?] = [
            Bundle.main.url(forResource: "\(baseName).json", withExtension: "gz"),
            Bundle.main.url(forResource: baseName, withExtension: "json.gz"),
            Bundle.main.url(forResource: "\(baseName).json.gz", withExtension: nil)
        ]
        for candidate in candidates {
            if let url = candidate {
                return try Data(contentsOf: url)
            }
        }
        throw KotoRepositoryError.missingBundledPack("\(baseName).json.gz")
    }

    // MARK: - Seeding

    func ensureSeeded() throws {
        let expectedVocabVer = vocabDatasetVersion()
        let savedVocabVer = try core.getSetting(key: "vocab_dataset_version")
        let vocabCount = try core.vocabCount()
        if savedVocabVer != expectedVocabVer || vocabCount == 0 {
            let gz = try Self.loadBundledGzip(baseName: "vocab_data")
            _ = try core.importVocabJsonGzip(gzBytes: gz)
            try core.setSetting(key: "vocab_dataset_version", value: expectedVocabVer)
        }

        let expectedDictVer = dictPackVersion()
        let savedDictVer = try core.getSetting(key: "dict_pack_version")
        let dictCount = try core.dictCount()
        let kanjiCount = try core.kanjiCount()
        if savedDictVer != expectedDictVer || dictCount == 0 || kanjiCount == 0 {
            let dictGz = try Self.loadBundledGzip(baseName: "dict_core")
            _ = try core.importDictionaryPackGzip(gzBytes: dictGz)
            let kanjiGz = try Self.loadBundledGzip(baseName: "kanji_joyo")
            _ = try core.importKanjiPackGzip(gzBytes: kanjiGz)
            try core.setSetting(key: "dict_pack_version", value: expectedDictVer)
        }

        let expectedGrammarVer = grammarPackVersion()
        let savedGrammarVer = try core.getSetting(key: "grammar_pack_version")
        let grammarCount = try core.grammarCount()
        if savedGrammarVer != expectedGrammarVer || grammarCount == 0 {
            let grammarGz = try Self.loadBundledGzip(baseName: "grammar_n5_n1")
            _ = try core.importGrammarPackGzip(gzBytes: grammarGz)
            try core.setSetting(key: "grammar_pack_version", value: expectedGrammarVer)
        }

        let expectedReadingVer = readingPackVersion()
        let savedReadingVer = try core.getSetting(key: "reading_pack_version")
        let readingCount = try core.readingCount()
        if savedReadingVer != expectedReadingVer || readingCount == 0 {
            let readingGz = try Self.loadBundledGzip(baseName: "reading_n5_n1")
            _ = try core.importReadingPackGzip(gzBytes: readingGz)
            try core.setSetting(key: "reading_pack_version", value: expectedReadingVer)
        }
    }

    // MARK: - Dashboard & Stats

    func getDashboardStats() throws -> DashboardStats {
        try core.getDashboardStats()
    }

    func getDailyPlanStatus() throws -> DailyPlanStatus {
        try core.getDailyPlanStatus()
    }

    func getDailyPlanStatusForLevel(jlptLevel: String) throws -> DailyPlanStatus {
        try core.getDailyPlanStatusForLevel(jlptLevel: jlptLevel)
    }

    func getLevelProgressSummary(jlptLevel: String) throws -> LevelProgressSummary {
        try core.getLevelProgressSummary(jlptLevel: jlptLevel)
    }

    func getAllLevelProgress() throws -> [LevelProgressSummary] {
        try core.getAllLevelProgress()
    }

    func getLessonSummaries() throws -> [LessonSummary] {
        try core.getLessonSummaries()
    }

    func getLeechWords(limit: Int32 = 20) throws -> [VocabEntry] {
        try core.getLeechWords(limit: limit)
    }

    func getReviewForecast(days: Int32 = 14) throws -> [DailyStat] {
        try core.getReviewForecast(days: days)
    }

    func getCardMaturityStats() throws -> MaturityStats {
        try core.getCardMaturityStats()
    }

    func customVocabCount() throws -> Int32 {
        try core.customVocabCount()
    }

    func getCustomVocabCards(limit: Int32 = 200) throws -> [VocabEntry] {
        try core.getCustomVocabCards(limit: limit)
    }

    // MARK: - Settings

    func loadSettings() throws -> AppSettingsState {
        var s = AppSettingsState()
        if let v = try core.getSetting(key: "daily_goal"), let n = Int(v), (1...5000).contains(n) {
            s.dailyGoal = n
        }
        if let v = try core.getSetting(key: "new_cards_per_day"), let n = Int(v), (1...5000).contains(n) {
            s.newCardsPerDay = n
        }
        if let v = try core.getSetting(key: "fsrs_retention"), let d = Double(v), (0.75...0.97).contains(d) {
            s.fsrsRetention = d
        }
        if let v = try core.getSetting(key: "onboarding_done") {
            s.onboardingDone = (v == "1" || v.lowercased() == "true")
        }
        if let v = try core.getSetting(key: "show_romaji") {
            s.showRomaji = (v != "0" && v.lowercased() != "false")
        }
        if let v = try core.getSetting(key: "auto_speak_on_flip") {
            s.autoSpeakOnFlip = (v != "0" && v.lowercased() != "false")
        }
        if let v = try core.getSetting(key: "target_jlpt_level"), !v.isEmpty {
            s.targetJlptLevel = v
        }
        if let v = try core.getSetting(key: "theme_mode"), let mode = AppThemeMode(rawValue: v) {
            s.themeMode = mode
        }
        if let v = try core.getSetting(key: "reminders_enabled") {
            s.remindersEnabled = (v == "1" || v.lowercased() == "true")
        }
        if let v = try core.getSetting(key: "reminder_hour"), let h = Int(v), (0...23).contains(h) {
            s.reminderHour = h
        }
        if let v = try core.getSetting(key: "reminder_minute"), let m = Int(v), (0...59).contains(m) {
            s.reminderMinute = m
        }
        if let v = try core.getSetting(key: "cloud_sync_encrypted") {
            s.cloudSyncEncrypted = (v == "1" || v.lowercased() == "true")
        }
        if let v = try core.getSetting(key: "advanced_srs_expanded") {
            s.advancedSrsExpanded = (v == "1" || v.lowercased() == "true")
        }
        return s
    }

    func setSetting(key: String, value: String) throws {
        try core.setSetting(key: key, value: value)
    }

    // MARK: - Flashcard, SRS, Quiz

    func getDueCardsByLevel(jlptLevel: String, lessonFilter: Int32, newLimit: Int32, totalLimit: Int32) throws -> [VocabEntry] {
        try core.getDueCardsByLevel(
            jlptLevel: jlptLevel,
            lessonFilter: lessonFilter,
            newLimit: newLimit,
            totalLimit: totalLimit
        )
    }

    func getLessonPracticeCards(lesson: Int32, limit: Int32) throws -> [VocabEntry] {
        try core.getLessonPracticeCards(lesson: lesson, limit: limit)
    }

    func previewCardSchedule(vocabId: String) throws -> SchedulePreview {
        try core.previewCardSchedule(vocabId: vocabId)
    }

    func submitReview(vocabId: String, rating: ReviewRating, durationMs: Int64) throws -> SrsCardRecord {
        try core.submitReview(vocabId: vocabId, rating: rating, durationMs: durationMs)
    }

    func submitQuizAnswer(vocabId: String, isCorrect: Bool, durationMs: Int64) throws -> SrsCardRecord {
        try core.submitQuizAnswer(vocabId: vocabId, isCorrect: isCorrect, durationMs: durationMs)
    }

    func canUndoReview() -> Bool {
        core.canUndoReview()
    }

    func undoLastReview() throws -> String? {
        try core.undoLastReview()
    }

    func clearReviewUndo() throws {
        try core.clearReviewUndo()
    }

    func generateQuizByLevel(jlptLevel: String, lessonFilter: Int32, mode: String, count: Int32) throws -> [QuizQuestion] {
        try core.generateQuizByLevel(
            jlptLevel: jlptLevel,
            lessonFilter: lessonFilter,
            mode: mode,
            count: count
        )
    }

    func getVocabById(vocabId: String) throws -> VocabEntry? {
        try core.getVocabById(vocabId: vocabId)
    }

    func searchVocab(query: String, lessonFilter: Int32, statusFilter: Int32, limit: Int32) throws -> [VocabEntry] {
        try core.searchVocab(
            query: query,
            lessonFilter: lessonFilter,
            statusFilter: statusFilter,
            limit: limit
        )
    }

    func toggleFavorite(vocabId: String) throws -> Bool {
        try core.toggleFavorite(vocabId: vocabId)
    }

    func toggleMastered(vocabId: String) throws -> Bool {
        try core.toggleMastered(vocabId: vocabId)
    }

    // MARK: - Dictionary, Kanji, Notes

    func quickLookupWithLevel(
        query: String,
        sourceFilter: Int32,
        lessonFilter: Int32,
        jlptLevel: String,
        limit: Int32,
        offset: Int32
    ) throws -> QuickLookupResult {
        try core.quickLookupWithLevel(
            query: query,
            sourceFilter: sourceFilter,
            lessonFilter: lessonFilter,
            jlptLevel: jlptLevel,
            limit: limit,
            offset: offset
        )
    }

    func getDictEntryById(id: String) throws -> DictEntry? {
        try core.getDictEntryById(id: id)
    }

    func lookupKanjiBreakdown(text: String) throws -> [KanjiInfo] {
        try core.lookupKanjiBreakdown(text: text)
    }

    func findKanjiCompounds(kanjiCh: String, limit: Int32 = 12) throws -> [DictEntry] {
        try core.findKanjiCompounds(kanjiCh: kanjiCh, limit: limit)
    }

    func getDueKanjiCards(jlptLevel: String, newLimit: Int32 = 10, totalLimit: Int32 = 30) throws -> [KanjiCardEntry] {
        try core.getDueKanjiCards(jlptLevel: jlptLevel, newLimit: newLimit, totalLimit: totalLimit)
    }

    func listKanjiByLevel(jlptLevel: String, limit: Int32 = 500) throws -> [KanjiCardEntry] {
        try core.listKanjiByLevel(jlptLevel: jlptLevel, limit: limit)
    }

    func submitKanjiReview(kanjiChar: String, rating: ReviewRating, strokeScore: Int32, durationMs: Int64) throws -> KanjiCardEntry {
        try core.submitKanjiReview(
            kanjiChar: kanjiChar,
            rating: rating,
            strokeScore: strokeScore,
            durationMs: durationMs
        )
    }

    func mineDictEntryToSrs(dictId: String) throws -> VocabEntry {
        try core.mineDictEntryToSrs(dictId: dictId)
    }

    func getUserNote(vocabId: String) throws -> String {
        try core.getUserNote(vocabId: vocabId)
    }

    func setUserNote(vocabId: String, note: String) throws {
        try core.setUserNote(vocabId: vocabId, note: note)
    }

    func recordSearchHistory(query: String) throws {
        try core.recordSearchHistory(query: query)
    }

    func getSearchHistory(limit: Int32 = 12) throws -> [String] {
        try core.getSearchHistory(limit: limit)
    }

    func clearSearchHistory() throws {
        try core.clearSearchHistory()
    }

    // MARK: - Grammar & Grammar FSRS v5 SRS

    func grammarCount() throws -> Int32 {
        try core.grammarCount()
    }

    func searchGrammar(query: String, levelFilter: String, limit: Int32 = 500) throws -> [GrammarEntry] {
        try core.searchGrammar(query: query, levelFilter: levelFilter, limit: limit)
    }

    func toggleGrammarMastered(grammarId: String) throws -> Bool {
        try core.toggleGrammarMastered(grammarId: grammarId)
    }

    func listMasteredGrammarIds() throws -> [String] {
        try core.listMasteredGrammarIds()
    }

    func generateGrammarQuiz(jlptLevel: String, count: Int32 = 10) throws -> [QuizQuestion] {
        try core.generateGrammarQuiz(jlptLevel: jlptLevel, count: count)
    }

    func generateGrammarQuizByMode(jlptLevel: String, mode: String, count: Int32 = 10) throws -> [QuizQuestion] {
        try core.generateGrammarQuizByMode(jlptLevel: jlptLevel, mode: mode, count: count)
    }

    func getDueGrammarCards(jlptLevel: String, newLimit: Int32 = 10, totalLimit: Int32 = 30) throws -> [GrammarCardEntry] {
        try core.getDueGrammarCards(jlptLevel: jlptLevel, newLimit: newLimit, totalLimit: totalLimit)
    }

    func previewGrammarSchedule(grammarId: String) throws -> SchedulePreview {
        try core.previewGrammarSchedule(grammarId: grammarId)
    }

    func submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Int64) throws -> SrsCardRecord {
        try core.submitGrammarReview(grammarId: grammarId, rating: rating, durationMs: durationMs)
    }

    func grammarDueCount(jlptLevel: String = "") throws -> Int32 {
        try core.grammarDueCount(jlptLevel: jlptLevel)
    }

    // MARK: - Reading Comprehension (Dokkai)

    func readingCount() throws -> Int32 {
        try core.readingCount()
    }

    func listReadingPassages(jlptLevel: String = "", limit: Int32 = 200) throws -> [ReadingPassageSummary] {
        try core.listReadingPassages(jlptLevel: jlptLevel, limit: limit)
    }

    func getReadingPassage(readingId: String) throws -> ReadingPassageDetail? {
        try core.getReadingPassage(readingId: readingId)
    }

    func submitReadingResult(readingId: String, score: Int32, total: Int32) throws {
        try core.submitReadingResult(readingId: readingId, score: score, total: total)
    }

    // MARK: - JLPT Mock Exam & Placement Test

    func generateJlptMockExam(jlptLevel: String, preset: String) throws -> ExamSession {
        try core.generateJlptMockExam(jlptLevel: jlptLevel, preset: preset)
    }

    func evaluateJlptMockExam(level: String, questions: [ExamQuestion], selectedIndices: [Int32]) -> ExamResult {
        core.evaluateJlptMockExam(level: level, questions: questions, selectedIndices: selectedIndices)
    }

    func gradeJlptMockExam(level: String, preset: String, questions: [ExamQuestion], selectedIndices: [Int32]) throws -> ExamResult {
        try core.gradeJlptMockExam(level: level, preset: preset, questions: questions, selectedIndices: selectedIndices)
    }

    func getExamHistory(jlptLevel: String = "", limit: Int32 = 20) throws -> [ExamHistoryRecord] {
        try core.getExamHistory(jlptLevel: jlptLevel, limit: limit)
    }

    func generatePlacementTest() throws -> [ExamQuestion] {
        try core.generatePlacementTest()
    }

    func evaluatePlacementTest(questions: [ExamQuestion], selectedIndices: [Int32]) -> PlacementResult {
        core.evaluatePlacementTest(questions: questions, selectedIndices: selectedIndices)
    }

    // MARK: - Backup, 2-Way Cloud Sync, Anki & Legal

    func exportBackupJson() throws -> String {
        try core.exportBackupJson()
    }

    func importBackupJson(jsonStr: String) throws -> BackupImportResult {
        try core.importBackupJson(jsonStr: jsonStr)
    }

    func mergeCloudBackupAndExport(existingContent: String?, passphrase: String?) throws -> CloudSyncOutcome {
        try core.mergeCloudBackupAndExport(existingContent: existingContent, passphrase: passphrase)
    }

    func exportAnkiTsv(jlptLevel: String, lessonFilter: Int32) throws -> String {
        try core.exportAnkiTsv(jlptLevel: jlptLevel, lessonFilter: lessonFilter)
    }

    func importAnkiTsv(tsvContent: String) throws -> BackupImportResult {
        try core.importAnkiTsv(tsvContent: tsvContent)
    }

    nonisolated static func thirdPartyLicenses() -> String {
        thirdPartyLicensesText()
    }

    nonisolated static func privacyPolicyVi() -> String {
        privacyPolicyViText()
    }

    // MARK: - Shared Widget Snapshot

    func persistWidgetSnapshot(stats: DashboardStats, settings: AppSettingsState) {
        let snapshot = WidgetSnapshot(
            dueCount: Int(stats.dueCount),
            reviewedToday: Int(stats.reviewedToday),
            dailyGoal: settings.dailyGoal,
            streakDays: Int(stats.streakDays),
            masteredCount: Int(stats.masteredCount),
            targetLevel: settings.targetJlptLevel,
            updatedAtEpoch: Date().timeIntervalSince1970
        )
        guard let encoded = try? JSONEncoder().encode(snapshot) else { return }
        if let containerURL = FileManager.default.containerURL(
            forSecurityApplicationGroupIdentifier: AppConstants.appGroupIdentifier
        ) {
            let fileURL = containerURL.appendingPathComponent(AppConstants.widgetSnapshotFileName)
            try? encoded.write(to: fileURL, options: .atomic)
        }
        if let defaults = UserDefaults(suiteName: AppConstants.appGroupIdentifier) {
            defaults.set(encoded, forKey: AppConstants.widgetSnapshotFileName)
        }
        WidgetCenter.shared.reloadAllTimelines()
    }
}
