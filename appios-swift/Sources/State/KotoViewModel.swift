import Foundation
import SwiftUI

struct DictDetailBundle {
    let entry: DictEntry
    let kanjiBreakdown: [KanjiInfo]
    let compoundsByKanji: [String: [DictEntry]]
    let conjugations: [ConjugationRow]
    let userNote: String
}

@MainActor
final class KotoViewModel: ObservableObject {
    // MARK: - Core & Services
    private var repository: KotoRepository?
    let tts = JapaneseTtsService()
    private let cloudSyncManager = CloudFolderSyncManager()

    // MARK: - Navigation & Global UI
    @Published var selectedTab: AppTab = .home
    @Published var isLoading: Bool = true
    @Published var fatalErrorMessage: String?
    @Published var toastMessage: String?

    // MARK: - Dashboard & Stats
    @Published var stats = DashboardStats(
        totalVocab: 0, totalLessons: 0, dueCount: 0, newCount: 0,
        masteredCount: 0, favoriteCount: 0, leechCount: 0,
        reviewedToday: 0, streakDays: 0, retentionRate: 0, heatmap30d: []
    )
    @Published var dailyPlan = DailyPlanStatus(
        reviewedToday: 0, dailyGoal: 20, grammarDue: 0,
        grammarReviewedToday: 0, kanjiDue: 0, kanjiReviewedToday: 0,
        readingDoneToday: 0, streakDays: 0, streakFreezes: 0, freezeUsedRecently: false
    )
    @Published var allLevelProgress: [LevelProgressSummary] = []
    @Published var examHistory: [ExamHistoryRecord] = []
    @Published var lessons: [LessonSummary] = []
    @Published var customVocabCount: Int32 = 0
    @Published var leechWords: [VocabEntry] = []
    @Published var forecast14d: [DailyStat] = []
    @Published var maturityStats = MaturityStats(newCount: 0, learningCount: 0, youngCount: 0, matureCount: 0)
    @Published var settings = AppSettingsState()

    // MARK: - Dictionary State
    @Published var dictQuery: String = ""
    @Published var dictSourceFilter: DictSourceFilter = .all
    @Published var dictJlptFilter: String = "ALL"
    @Published var dictResult = QuickLookupResult(query: "", deinflections: [], entries: [])
    @Published var dictHistory: [String] = []
    @Published var isSearchingDict: Bool = false
    @Published var quickLookupSheetPresented: Bool = false
    @Published var quickLookupQuery: String = ""

    // MARK: - Practice State
    @Published var practiceMode: PracticeSubMode = .flashcard
    @Published var practiceJlptFilter: String = "ALL"
    @Published var practiceLessonFilter: Int32 = -1

    // Flashcard sub-state
    @Published var flashcardDeck: [VocabEntry] = []
    @Published var flashcardIndex: Int = 0
    @Published var isCardFlipped: Bool = false
    @Published var currentSchedulePreview: SchedulePreview?
    @Published var canUndoReview: Bool = false
    @Published var sessionReviewedCount: Int = 0
    private var cardShownAt: Date = Date()

    // Quiz sub-state
    @Published var quizMode: QuizModeOption = .meaning
    @Published var quizQuestions: [QuizQuestion] = []
    @Published var quizIndex: Int = 0
    @Published var quizSelectedOption: Int? = nil
    @Published var quizCorrectCount: Int = 0
    @Published var quizHideText: Bool = false
    @Published var audioSpeed: Double = 1.0

    // Typing sub-state
    @Published var typingCards: [VocabEntry] = []
    @Published var typingIndex: Int = 0
    @Published var typingInput: String = ""
    @Published var typingSubmitted: Bool = false
    @Published var typingWasCorrect: Bool = false
    @Published var typingCorrectCount: Int = 0

    // MARK: - Courses State
    @Published var courseSegment: CourseSegment = .vocab
    @Published var courseVocabLevel: String = "N5"
    @Published var kanjiLevelFilter: String = "N5"
    @Published var kanjiEntries: [KanjiCardEntry] = []
    @Published var isLoadingKanji: Bool = false
    @Published var grammarQuery: String = ""
    @Published var grammarLevelFilter: String = "ALL"
    @Published var grammarEntries: [GrammarEntry] = []
    @Published var grammarTotalCount: Int32 = 0
    @Published var masteredGrammarIds: Set<String> = []
    @Published var grammarDueCount: Int32 = 0
    @Published var readingLevelFilter: String = "ALL"
    @Published var readingPassages: [ReadingPassageSummary] = []
    @Published var readingTotalCount: Int32 = 0
    @Published var kanaScript: String = "hiragana"
    @Published var kanaItems: [KanaItem] = []

    // MARK: - Sync & Backup State
    @Published var isSyncingLan: Bool = false
    @Published var lanSyncStatus: String?
    @Published var showLanSyncSheet: Bool = false
    @Published var pendingLanSyncParams: SyncQrParams?
    @Published var cloudSyncFolderName: String?
    @Published var cloudSyncStatus: String?
    @Published var isCloudSyncing: Bool = false
    @Published var cloudSyncPassphrase: String = ""

    private var dictSearchTask: Task<Void, Never>?
    private var grammarSearchTask: Task<Void, Never>?
    private var toastTask: Task<Void, Never>?
    private var isSubmittingFlashcard = false
    private var dictSearchGen: Int = 0
    private var grammarSearchGen: Int = 0
    private var kanjiLoadGen: Int = 0
    private var flashcardLoadGen: Int = 0
    private var quizLoadGen: Int = 0
    private var typingLoadGen: Int = 0
    private var readingLoadGen: Int = 0
    private var lastRequeuedVocabId: String?
    private var lastActiveDay: Date?

    var preferredColorScheme: ColorScheme? {
        switch settings.themeMode {
        case .system: return nil
        case .light: return .light
        case .dark: return .dark
        }
    }

    var currentFlashcard: VocabEntry? {
        guard flashcardIndex >= 0 && flashcardIndex < flashcardDeck.count else { return nil }
        return flashcardDeck[flashcardIndex]
    }

    var currentTypingCard: VocabEntry? {
        guard typingIndex >= 0 && typingIndex < typingCards.count else { return nil }
        return typingCards[typingIndex]
    }

    var activeTargetLevelOption: TargetJlptOption {
        TargetJlptOption(rawValue: settings.targetJlptLevel.uppercased()) ?? .n5
    }

    var activeLevelProgress: LevelProgressSummary? {
        let key = activeTargetLevelOption.coreLevelFilter
        if !key.isEmpty, let match = allLevelProgress.first(where: { $0.level.uppercased() == key }) {
            return match
        }
        return allLevelProgress.first(where: { $0.level.uppercased() == "N5" }) ?? allLevelProgress.first
    }

    var suggestedLessons: [LessonSummary] {
        let preferredLevel: String
        switch settings.targetJlptLevel.uppercased() {
        case "N5", "N4", "N3", "N2", "N1":
            preferredLevel = settings.targetJlptLevel.uppercased()
        default:
            preferredLevel = "N5"
        }
        let filtered = lessons.filter { $0.lesson > 0 && $0.level.uppercased() == preferredLevel }
        let candidates = filtered.isEmpty ? lessons.filter { $0.lesson > 0 } : filtered
        let prioritized = candidates.sorted { lhs, rhs in
            let lUnfinished = lhs.mastered < lhs.total
            let rUnfinished = rhs.mastered < rhs.total
            if lUnfinished != rUnfinished { return lUnfinished }
            if lhs.due != rhs.due { return lhs.due > rhs.due }
            return lhs.lesson < rhs.lesson
        }
        return Array(prioritized.prefix(3))
    }

    // MARK: - Bootstrap

    func bootstrap() async {
        guard repository == nil else { return }
        isLoading = true
        do {
            let repo = try KotoRepository()
            try await repo.ensureSeeded()
            self.repository = repo
            self.cloudSyncFolderName = cloudSyncManager.savedFolderName
            self.lastActiveDay = Calendar.current.startOfDay(for: Date())
            await refreshAllData()
            loadKanaChart(script: kanaScript)
            await loadFlashcardDeck()
            await loadKanjiByLevel()
            await searchGrammarNow()
            await loadReadingPassages()
            await performDictSearch(recordHistory: false)
            isLoading = false
        } catch {
            fatalErrorMessage = "Không thể khởi tạo cơ sở dữ liệu KotoJP: \(error.localizedDescription)"
            isLoading = false
        }
    }

    func refreshOnForeground() async {
        guard repository != nil, !isLoading else { return }
        let today = Calendar.current.startOfDay(for: Date())
        if lastActiveDay != today {
            lastActiveDay = today
            await refreshAllData()
            await loadFlashcardDeck()
        }
    }

    func refreshAllData() async {
        guard let repo = repository else { return }
        do {
            let loadedSettings = try await repo.loadSettings()
            let levelFilter = (TargetJlptOption(rawValue: loadedSettings.targetJlptLevel.uppercased()) ?? .n5).coreLevelFilter
            let loadedStats = try await repo.getDashboardStats()
            let loadedPlan = try await repo.getDailyPlanStatusForLevel(jlptLevel: levelFilter)
            let loadedAllProgress = try await repo.getAllLevelProgress()
            let loadedExamHistory = try await repo.getExamHistory(jlptLevel: "", limit: 20)
            let loadedLessons = try await repo.getLessonSummaries()
            let loadedCustomCount = try await repo.customVocabCount()
            let loadedLeeches = try await repo.getLeechWords(limit: 20)
            let loadedForecast = try await repo.getReviewForecast(days: 14)
            let loadedMaturity = try await repo.getCardMaturityStats()
            let loadedHistory = try await repo.getSearchHistory(limit: 12)
            let loadedMasteredGrammar = try await repo.listMasteredGrammarIds()
            let loadedGrammarCount = try await repo.grammarCount()
            let loadedGrammarDue = try await repo.grammarDueCount(jlptLevel: levelFilter)
            let loadedReadingCount = try await repo.readingCount()
            let undoable = await repo.canUndoReview()

            self.settings = loadedSettings
            self.stats = loadedStats
            self.dailyPlan = loadedPlan
            self.allLevelProgress = loadedAllProgress
            self.examHistory = loadedExamHistory
            self.lessons = loadedLessons
            self.customVocabCount = loadedCustomCount
            self.leechWords = loadedLeeches
            self.forecast14d = loadedForecast
            self.maturityStats = loadedMaturity
            self.dictHistory = loadedHistory
            self.masteredGrammarIds = Set(loadedMasteredGrammar)
            self.grammarTotalCount = loadedGrammarCount
            self.grammarDueCount = loadedGrammarDue
            self.readingTotalCount = loadedReadingCount
            self.canUndoReview = undoable

            if ["N5", "N4", "N3", "N2", "N1"].contains(loadedSettings.targetJlptLevel.uppercased()) {
                let targetLvl = loadedSettings.targetJlptLevel.uppercased()
                self.courseVocabLevel = targetLvl
                self.kanjiLevelFilter = targetLvl
            }

            await repo.persistWidgetSnapshot(stats: loadedStats, settings: loadedSettings)
        } catch {
            showToast("Lỗi tải dữ liệu: \(error.localizedDescription)")
        }
    }

    func showToast(_ message: String) {
        toastTask?.cancel()
        toastMessage = message
        toastTask = Task {
            try? await Task.sleep(nanoseconds: 2_600_000_000)
            if !Task.isCancelled {
                self.toastMessage = nil
            }
        }
    }

    // MARK: - Onboarding & Navigation Shortcuts

    func completeOnboarding(level: TargetJlptOption, dailyGoal: Int) async {
        guard let repo = repository else { return }
        do {
            try await repo.setSetting(key: "target_jlpt_level", value: level.rawValue)
            try await repo.setSetting(key: "daily_goal", value: String(dailyGoal))
            try await repo.setSetting(key: "onboarding_done", value: "1")
            await refreshAllData()
            practiceJlptFilter = level.coreLevelFilter.isEmpty ? "ALL" : level.coreLevelFilter
            await loadFlashcardDeck()
            if level == .beginner {
                courseSegment = .kana
            }
            showToast("Đã lưu lộ trình \(level.shortLabel) · \(dailyGoal) thẻ/ngày")
        } catch {
            showToast("Không thể lưu thiết lập ban đầu.")
        }
    }

    func startPracticeForLesson(_ lesson: Int32, mode: PracticeSubMode = .flashcard) async {
        practiceLessonFilter = lesson
        if lesson > 0, let summary = lessons.first(where: { $0.lesson == lesson }) {
            practiceJlptFilter = summary.level.uppercased()
        } else if lesson == 0 {
            practiceJlptFilter = "ALL"
        }
        practiceMode = mode
        selectedTab = .practice
        switch mode {
        case .flashcard:
            await loadFlashcardDeck()
        case .quiz:
            await loadQuiz()
        case .typing:
            await loadTypingDeck()
        case .mockExam:
            break
        }
    }

    func startTargetDailyReview() async {
        practiceLessonFilter = -1
        let target = TargetJlptOption(rawValue: settings.targetJlptLevel.uppercased()) ?? .n5
        practiceJlptFilter = target.coreLevelFilter.isEmpty ? "ALL" : target.coreLevelFilter
        practiceMode = .flashcard
        selectedTab = .practice
        await loadFlashcardDeck()
    }

    func openKanaChart() {
        courseSegment = .kana
        selectedTab = .courses
    }

    func openKanjiCourse(level: String? = nil) async {
        if let level, ["N5", "N4", "N3", "N2", "N1"].contains(level.uppercased()) {
            kanjiLevelFilter = level.uppercased()
        }
        courseSegment = .kanji
        selectedTab = .courses
        await loadKanjiByLevel()
    }

    func switchTargetLevel(_ option: TargetJlptOption) async {
        guard let repo = repository else { return }
        do {
            try await repo.setSetting(key: "target_jlpt_level", value: option.rawValue)
            settings = try await repo.loadSettings()
            let levelFilter = option.coreLevelFilter
            practiceJlptFilter = levelFilter.isEmpty ? "ALL" : levelFilter
            if ["N5", "N4", "N3", "N2", "N1"].contains(option.rawValue) {
                courseVocabLevel = option.rawValue
                kanjiLevelFilter = option.rawValue
            }
            if let plan = try? await repo.getDailyPlanStatusForLevel(jlptLevel: levelFilter) {
                dailyPlan = plan
                grammarDueCount = plan.grammarDue
            }
            if let progress = try? await repo.getAllLevelProgress() {
                allLevelProgress = progress
            }
            await repo.persistWidgetSnapshot(stats: stats, settings: settings)
            await loadKanjiByLevel()
        } catch {
            showToast("Không thể đổi trình độ mục tiêu.")
        }
    }

    // MARK: - Dictionary

    func scheduleDictSearch() {
        dictSearchTask?.cancel()
        dictSearchTask = Task {
            try? await Task.sleep(nanoseconds: 180_000_000)
            guard !Task.isCancelled else { return }
            await performDictSearch(recordHistory: false)
        }
    }

    func performDictSearch(recordHistory: Bool) async {
        guard let repo = repository else { return }
        dictSearchGen &+= 1
        let gen = dictSearchGen
        let q = dictQuery.trimmingCharacters(in: .whitespacesAndNewlines)
        isSearchingDict = true
        defer {
            if gen == dictSearchGen {
                isSearchingDict = false
            }
        }

        do {
            let jlpt = dictJlptFilter == "ALL" ? "" : dictJlptFilter
            let res = try await repo.quickLookupWithLevel(
                query: q,
                sourceFilter: dictSourceFilter.rawValue,
                lessonFilter: -1,
                jlptLevel: jlpt,
                limit: 60,
                offset: 0
            )
            guard gen == dictSearchGen && !Task.isCancelled else { return }
            self.dictResult = res
            if recordHistory && !q.isEmpty {
                try await repo.recordSearchHistory(query: q)
                let hist = try await repo.getSearchHistory(limit: 12)
                if gen == dictSearchGen && !Task.isCancelled {
                    self.dictHistory = hist
                }
            }
        } catch {
            if gen == dictSearchGen && !Task.isCancelled {
                showToast("Lỗi tra cứu: \(error.localizedDescription)")
            }
        }
    }

    func clearSearchHistory() async {
        guard let repo = repository else { return }
        do {
            try await repo.clearSearchHistory()
            dictHistory = []
        } catch {
            showToast("Không thể xóa lịch sử tra cứu.")
        }
    }

    func loadDictDetail(for entry: DictEntry) async -> DictDetailBundle {
        guard let repo = repository else {
            return DictDetailBundle(entry: entry, kanjiBreakdown: [], compoundsByKanji: [:], conjugations: [], userNote: "")
        }
        let surface = entry.kanji.isEmpty ? entry.hiragana : entry.kanji
        let conjugations = conjugateWord(surface: surface, reading: entry.hiragana, posTags: entry.posTags)
        let kanjiList = (try? await repo.lookupKanjiBreakdown(text: entry.kanji)) ?? []
        var compounds: [String: [DictEntry]] = [:]
        for k in kanjiList {
            let comps = (try? await repo.findKanjiCompounds(kanjiCh: k.character, limit: 8)) ?? []
            compounds[k.character] = comps
        }
        let vocabId = entry.vocabId ?? entry.id
        let note = (try? await repo.getUserNote(vocabId: vocabId)) ?? ""
        return DictDetailBundle(
            entry: entry,
            kanjiBreakdown: kanjiList,
            compoundsByKanji: compounds,
            conjugations: conjugations,
            userNote: note
        )
    }

    func mineEntryToSrs(_ entry: DictEntry) async -> DictEntry? {
        guard let repo = repository else { return nil }
        do {
            let mined = try await repo.mineDictEntryToSrs(dictId: entry.id)
            showToast("Đã thêm \"\(mined.kanji.isEmpty ? mined.hiragana : mined.kanji)\" vào sổ ôn tập")
            await refreshAllData()
            await performDictSearch(recordHistory: false)
            return try await repo.getDictEntryById(id: entry.id) ?? entry
        } catch {
            showToast("Không thể thêm từ vào sổ ôn tập.")
            return nil
        }
    }

    func saveUserNote(vocabId: String, note: String) async {
        guard let repo = repository else { return }
        do {
            try await repo.setUserNote(vocabId: vocabId, note: note)
            showToast("Đã lưu ghi chú cá nhân")
        } catch {
            showToast("Không thể lưu ghi chú.")
        }
    }

    func quickLookupEntries(for query: String) async -> QuickLookupResult {
        guard let repo = repository else {
            return QuickLookupResult(query: query, deinflections: [], entries: [])
        }
        return (try? await repo.quickLookupWithLevel(
            query: query,
            sourceFilter: 0,
            lessonFilter: -1,
            jlptLevel: "",
            limit: 25,
            offset: 0
        )) ?? QuickLookupResult(query: query, deinflections: [], entries: [])
    }

    // MARK: - Practice: Flashcards

    func loadFlashcardDeck() async {
        guard let repo = repository else { return }
        flashcardLoadGen &+= 1
        let gen = flashcardLoadGen
        do {
            let jlpt = practiceJlptFilter == "ALL" ? "" : practiceJlptFilter
            var cards = try await repo.getDueCardsByLevel(
                jlptLevel: jlpt,
                lessonFilter: practiceLessonFilter,
                newLimit: Int32(settings.newCardsPerDay),
                totalLimit: 60
            )
            if cards.isEmpty && practiceLessonFilter > 0 {
                cards = try await repo.getLessonPracticeCards(lesson: practiceLessonFilter, limit: 60)
            }
            guard gen == flashcardLoadGen && !Task.isCancelled else { return }
            self.flashcardDeck = cards
            self.flashcardIndex = 0
            self.isCardFlipped = false
            self.cardShownAt = Date()
            let undoable = await repo.canUndoReview()
            guard gen == flashcardLoadGen && !Task.isCancelled else { return }
            self.canUndoReview = undoable
            await refreshCurrentSchedulePreview()
        } catch {
            if gen == flashcardLoadGen && !Task.isCancelled {
                showToast("Không thể tải bộ thẻ: \(error.localizedDescription)")
            }
        }
    }

    func flipCurrentCard() {
        guard let card = currentFlashcard else { return }
        isCardFlipped = true
        if settings.autoSpeakOnFlip {
            let speech = card.hiragana.isEmpty ? card.kanji : card.hiragana
            tts.speak(speech, slow: false)
        }
    }

    func submitFlashcardRating(_ rating: ReviewRating) async {
        guard let repo = repository, let card = currentFlashcard, !isSubmittingFlashcard else { return }
        isSubmittingFlashcard = true
        defer { isSubmittingFlashcard = false }
        let elapsedMs = max(200, Int64(Date().timeIntervalSince(cardShownAt) * 1000))
        do {
            _ = try await repo.submitReview(vocabId: card.id, rating: rating, durationMs: elapsedMs)
            sessionReviewedCount += 1
            if rating == .again && flashcardDeck.count > 1 {
                // Re-queue forgotten card a few positions ahead within the current session
                let reinsertIdx = min(flashcardDeck.count, flashcardIndex + 4)
                flashcardDeck.insert(card, at: reinsertIdx)
                lastRequeuedVocabId = card.id
            } else {
                lastRequeuedVocabId = nil
            }
            flashcardIndex += 1
            isCardFlipped = false
            cardShownAt = Date()
            canUndoReview = await repo.canUndoReview()
            await refreshCurrentSchedulePreview()
            await refreshStatsLight()
        } catch {
            showToast("Không thể lưu kết quả ôn tập.")
        }
    }

    func undoLastFlashcardReview() async {
        guard let repo = repository else { return }
        do {
            guard let undoneId = try await repo.undoLastReview() else {
                canUndoReview = false
                return
            }
            if let restored = try await repo.getVocabById(vocabId: undoneId) {
                let targetIdx = max(0, min(flashcardIndex, flashcardDeck.count))
                if lastRequeuedVocabId == undoneId,
                   let dupIdx = flashcardDeck[targetIdx...].firstIndex(where: { $0.id == undoneId }) {
                    flashcardDeck.remove(at: dupIdx)
                }
                lastRequeuedVocabId = nil
                flashcardDeck.insert(restored, at: targetIdx)
                flashcardIndex = targetIdx
                isCardFlipped = false
                cardShownAt = Date()
            }
            sessionReviewedCount = max(0, sessionReviewedCount - 1)
            canUndoReview = await repo.canUndoReview()
            await refreshCurrentSchedulePreview()
            await refreshStatsLight()
            showToast("Đã hoàn tác thẻ vừa ôn")
        } catch {
            showToast("Không thể hoàn tác.")
        }
    }

    func shuffleRemainingDeck() {
        guard flashcardIndex < flashcardDeck.count else { return }
        var remaining = Array(flashcardDeck[flashcardIndex...])
        remaining.shuffle()
        flashcardDeck.replaceSubrange(flashcardIndex..., with: remaining)
        isCardFlipped = false
        cardShownAt = Date()
        Task { await refreshCurrentSchedulePreview() }
        showToast("Đã trộn ngẫu nhiên các thẻ còn lại")
    }

    func toggleFavoriteCurrentCard() async {
        guard let repo = repository, let card = currentFlashcard else { return }
        do {
            let isFav = try await repo.toggleFavorite(vocabId: card.id)
            if flashcardIndex < flashcardDeck.count {
                var updated = flashcardDeck[flashcardIndex]
                updated.isFavorite = isFav
                flashcardDeck[flashcardIndex] = updated
            }
            await refreshStatsLight()
        } catch {
            showToast("Không thể cập nhật yêu thích.")
        }
    }

    private func refreshCurrentSchedulePreview() async {
        guard let repo = repository, let card = currentFlashcard else {
            currentSchedulePreview = nil
            return
        }
        currentSchedulePreview = try? await repo.previewCardSchedule(vocabId: card.id)
    }

    private func refreshStatsLight() async {
        guard let repo = repository else { return }
        let levelFilter = activeTargetLevelOption.coreLevelFilter
        if let newStats = try? await repo.getDashboardStats() {
            self.stats = newStats
            await repo.persistWidgetSnapshot(stats: newStats, settings: settings)
        }
        if let newPlan = try? await repo.getDailyPlanStatusForLevel(jlptLevel: levelFilter) {
            self.dailyPlan = newPlan
            self.grammarDueCount = newPlan.grammarDue
        }
        if let newProgress = try? await repo.getAllLevelProgress() {
            self.allLevelProgress = newProgress
        }
        if let newLessons = try? await repo.getLessonSummaries() {
            self.lessons = newLessons
        }
    }

    // MARK: - Practice: Quiz

    func loadQuiz() async {
        guard let repo = repository else { return }
        quizLoadGen &+= 1
        let gen = quizLoadGen
        do {
            let jlpt = practiceJlptFilter == "ALL" ? "" : practiceJlptFilter
            let qs = try await repo.generateQuizByLevel(
                jlptLevel: jlpt,
                lessonFilter: practiceLessonFilter,
                mode: quizMode.rawValue,
                count: 10
            )
            guard gen == quizLoadGen && !Task.isCancelled else { return }
            self.quizQuestions = qs
            self.quizIndex = 0
            self.quizSelectedOption = nil
            self.quizCorrectCount = 0
            if quizMode == .listening, let first = qs.first {
                tts.speak(first.prompt, slow: false, rateMultiplier: audioSpeed)
            }
        } catch {
            if gen == quizLoadGen && !Task.isCancelled {
                showToast("Không thể tạo bài trắc nghiệm.")
            }
        }
    }

    func answerQuizOption(_ idx: Int) async {
        guard quizSelectedOption == nil,
              quizIndex >= 0 && quizIndex < quizQuestions.count else { return }
        let q = quizQuestions[quizIndex]
        quizSelectedOption = idx
        let isCorrect = (Int32(idx) == q.correctIndex)
        if isCorrect { quizCorrectCount += 1 }
        if let repo = repository {
            _ = try? await repo.submitQuizAnswer(vocabId: q.vocabId, isCorrect: isCorrect, durationMs: 2500)
            await refreshStatsLight()
        }
    }

    func nextQuizQuestion() {
        quizIndex += 1
        quizSelectedOption = nil
        if quizMode == .listening, quizIndex < quizQuestions.count {
            tts.speak(quizQuestions[quizIndex].prompt, slow: false, rateMultiplier: audioSpeed)
        }
    }

    // MARK: - Practice: Active Recall Typing

    func loadTypingDeck() async {
        guard let repo = repository else { return }
        typingLoadGen &+= 1
        let gen = typingLoadGen
        do {
            let jlpt = practiceJlptFilter == "ALL" ? "" : practiceJlptFilter
            var cards = try await repo.getDueCardsByLevel(
                jlptLevel: jlpt,
                lessonFilter: practiceLessonFilter,
                newLimit: 15,
                totalLimit: 20
            )
            if cards.isEmpty && practiceLessonFilter > 0 {
                cards = try await repo.getLessonPracticeCards(lesson: practiceLessonFilter, limit: 20)
            }
            guard gen == typingLoadGen && !Task.isCancelled else { return }
            self.typingCards = cards
            self.typingIndex = 0
            self.typingInput = ""
            self.typingSubmitted = false
            self.typingWasCorrect = false
            self.typingCorrectCount = 0
        } catch {
            if gen == typingLoadGen && !Task.isCancelled {
                showToast("Không thể tải bài luyện gõ.")
            }
        }
    }

    func submitTypingAnswer() async {
        guard let card = currentTypingCard, !typingSubmitted else { return }
        let raw = typingInput.trimmingCharacters(in: .whitespacesAndNewlines)
        let kana = romajiToKana(input: raw).trimmingCharacters(in: .whitespacesAndNewlines)
        let targetHira = card.hiragana.trimmingCharacters(in: .whitespacesAndNewlines)
        let targetKanji = card.kanji.trimmingCharacters(in: .whitespacesAndNewlines)
        let targetRomaji = card.romaji.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()

        let matched = (!raw.isEmpty) && (
            kana == targetHira ||
            raw == targetHira ||
            (!targetKanji.isEmpty && raw == targetKanji) ||
            (!targetRomaji.isEmpty && raw.lowercased() == targetRomaji)
        )
        typingSubmitted = true
        typingWasCorrect = matched
        if matched { typingCorrectCount += 1 }
        tts.speak(targetHira.isEmpty ? targetKanji : targetHira, slow: false)

        if let repo = repository {
            _ = try? await repo.submitQuizAnswer(vocabId: card.id, isCorrect: matched, durationMs: 3000)
            await refreshStatsLight()
        }
    }

    func nextTypingCard() {
        typingIndex += 1
        typingInput = ""
        typingSubmitted = false
        typingWasCorrect = false
    }

    // MARK: - Courses: Kanji FSRS (N5–N1)

    func loadKanjiByLevel() async {
        guard let repo = repository else { return }
        kanjiLoadGen &+= 1
        let gen = kanjiLoadGen
        let level = kanjiLevelFilter.uppercased()
        isLoadingKanji = true
        defer {
            if gen == kanjiLoadGen {
                isLoadingKanji = false
            }
        }
        let items = (try? await repo.listKanjiByLevel(jlptLevel: level, limit: 1500)) ?? []
        guard gen == kanjiLoadGen && !Task.isCancelled else { return }
        self.kanjiEntries = items
    }

    func loadDueKanjiCards(level: String) async -> [KanjiCardEntry] {
        guard let repo = repository else { return [] }
        let filter = level == "ALL" ? "" : level.uppercased()
        return (try? await repo.getDueKanjiCards(jlptLevel: filter, newLimit: 15, totalLimit: 40)) ?? []
    }

    func submitKanjiReview(
        kanjiChar: String,
        rating: ReviewRating,
        strokeScore: Int32,
        durationMs: Int64
    ) async -> KanjiCardEntry? {
        guard let repo = repository else { return nil }
        do {
            let updated = try await repo.submitKanjiReview(
                kanjiChar: kanjiChar,
                rating: rating,
                strokeScore: strokeScore,
                durationMs: durationMs
            )
            if let idx = kanjiEntries.firstIndex(where: { $0.info.character == kanjiChar }) {
                kanjiEntries[idx] = updated
            }
            await refreshStatsLight()
            return updated
        } catch {
            showToast("Không thể lưu kết quả ôn Kanji.")
            return nil
        }
    }

    // MARK: - Courses: Vocab, Grammar, Kana

    func loadLessonWords(lesson: Int32) async -> [VocabEntry] {
        guard let repo = repository else { return [] }
        if lesson == 0 {
            return (try? await repo.getCustomVocabCards(limit: 300)) ?? []
        }
        return (try? await repo.searchVocab(query: "", lessonFilter: lesson, statusFilter: 0, limit: 300)) ?? []
    }

    func toggleVocabFavorite(_ vocabId: String) async -> Bool? {
        guard let repo = repository else { return nil }
        let result = try? await repo.toggleFavorite(vocabId: vocabId)
        await refreshStatsLight()
        return result
    }

    func toggleVocabMastered(_ vocabId: String) async -> Bool? {
        guard let repo = repository else { return nil }
        let result = try? await repo.toggleMastered(vocabId: vocabId)
        await refreshStatsLight()
        return result
    }

    func scheduleGrammarSearch() {
        grammarSearchTask?.cancel()
        grammarSearchTask = Task {
            try? await Task.sleep(nanoseconds: 160_000_000)
            guard !Task.isCancelled else { return }
            await searchGrammarNow()
        }
    }

    func searchGrammarNow() async {
        guard let repo = repository else { return }
        grammarSearchTask?.cancel()
        grammarSearchGen &+= 1
        let gen = grammarSearchGen
        let lvl = grammarLevelFilter == "ALL" ? "" : grammarLevelFilter
        let list = (try? await repo.searchGrammar(query: grammarQuery, levelFilter: lvl, limit: 500)) ?? []
        guard gen == grammarSearchGen && !Task.isCancelled else { return }
        self.grammarEntries = list
    }

    func toggleGrammarMastered(_ grammarId: String) async {
        guard let repo = repository else { return }
        if let mastered = try? await repo.toggleGrammarMastered(grammarId: grammarId) {
            if mastered {
                masteredGrammarIds.insert(grammarId)
            } else {
                masteredGrammarIds.remove(grammarId)
            }
        }
    }

    func generateGrammarQuizQuestions(level: String, mode: GrammarQuizModeOption = .meaning) async -> [QuizQuestion] {
        guard let repo = repository else { return [] }
        let filter = level == "ALL" ? "" : level
        return (try? await repo.generateGrammarQuizByMode(jlptLevel: filter, mode: mode.rawValue, count: 10)) ?? []
    }

    // MARK: - Grammar FSRS v5 SRS

    func loadDueGrammarCards(level: String) async -> [GrammarCardEntry] {
        guard let repo = repository else { return [] }
        let filter = level == "ALL" ? "" : level
        return (try? await repo.getDueGrammarCards(jlptLevel: filter, newLimit: 10, totalLimit: 30)) ?? []
    }

    func previewGrammarSchedule(grammarId: String) async -> SchedulePreview? {
        guard let repo = repository else { return nil }
        return try? await repo.previewGrammarSchedule(grammarId: grammarId)
    }

    func submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Int64) async {
        guard let repo = repository else { return }
        do {
            _ = try await repo.submitGrammarReview(grammarId: grammarId, rating: rating, durationMs: durationMs)
            if let masteredIds = try? await repo.listMasteredGrammarIds() {
                masteredGrammarIds = Set(masteredIds)
            }
            await refreshStatsLight()
        } catch {
            showToast("Không thể lưu kết quả ôn ngữ pháp.")
        }
    }

    // MARK: - Reading Comprehension (Dokkai)

    func loadReadingPassages() async {
        guard let repo = repository else { return }
        readingLoadGen &+= 1
        let gen = readingLoadGen
        let lvl = readingLevelFilter == "ALL" ? "" : readingLevelFilter
        let items = (try? await repo.listReadingPassages(jlptLevel: lvl, limit: 100)) ?? []
        guard gen == readingLoadGen && !Task.isCancelled else { return }
        self.readingPassages = items
    }

    func fetchReadingPassageDetail(id: String) async -> ReadingPassageDetail? {
        guard let repo = repository else { return nil }
        return try? await repo.getReadingPassage(readingId: id)
    }

    func submitReadingScore(readingId: String, score: Int32, total: Int32) async {
        guard let repo = repository else { return }
        do {
            try await repo.submitReadingResult(readingId: readingId, score: score, total: total)
            await loadReadingPassages()
            await refreshStatsLight()
        } catch {
            showToast("Không thể lưu kết quả đọc hiểu.")
        }
    }

    // MARK: - JLPT Mock Exam & Placement Test

    func generateMockExam(level: String, preset: String) async -> ExamSession? {
        guard let repo = repository else { return nil }
        do {
            return try await repo.generateJlptMockExam(jlptLevel: level, preset: preset)
        } catch {
            showToast("Không thể tạo đề thi thử: \(error.localizedDescription)")
            return nil
        }
    }

    func evaluateMockExam(level: String, preset: String = "quick", questions: [ExamQuestion], selectedIndices: [Int32]) async -> ExamResult? {
        guard let repo = repository else { return nil }
        do {
            let result = try await repo.gradeJlptMockExam(
                level: level,
                preset: preset,
                questions: questions,
                selectedIndices: selectedIndices
            )
            if let hist = try? await repo.getExamHistory(jlptLevel: "", limit: 20) {
                self.examHistory = hist
            }
            if let progress = try? await repo.getAllLevelProgress() {
                self.allLevelProgress = progress
            }
            return result
        } catch {
            showToast("Không thể chấm và lưu kết quả thi thử: \(error.localizedDescription)")
            return await repo.evaluateJlptMockExam(level: level, questions: questions, selectedIndices: selectedIndices)
        }
    }

    func generatePlacementTestQuestions() async -> [ExamQuestion] {
        guard let repo = repository else { return [] }
        do {
            return try await repo.generatePlacementTest()
        } catch {
            showToast("Không thể tạo bài kiểm tra đầu vào.")
            return []
        }
    }

    func evaluatePlacement(questions: [ExamQuestion], selectedIndices: [Int32]) async -> PlacementResult? {
        guard let repo = repository else { return nil }
        return await repo.evaluatePlacementTest(questions: questions, selectedIndices: selectedIndices)
    }

    func applyPlacementResult(_ result: PlacementResult) async {
        guard let repo = repository else { return }
        try? await repo.setSetting(key: "target_jlpt_level", value: result.recommendedLevel)
        try? await repo.setSetting(key: "onboarding_done", value: "1")
        await refreshAllData()
        let opt = TargetJlptOption(rawValue: result.recommendedLevel.uppercased()) ?? .n5
        practiceJlptFilter = opt.coreLevelFilter.isEmpty ? "ALL" : opt.coreLevelFilter
        showToast("Đã cập nhật lộ trình gợi ý: \(result.recommendedLevel)")
    }

    func addWrongExamItemsToSrs(vocabIds: [String], grammarIds: [String]) async {
        guard let repo = repository else { return }
        var added = 0
        for id in Set(vocabIds) where !id.isEmpty {
            if (try? await repo.submitReview(vocabId: id, rating: .again, durationMs: 500)) != nil {
                added += 1
            }
        }
        for id in Set(grammarIds) where !id.isEmpty {
            if (try? await repo.submitGrammarReview(grammarId: id, rating: .again, durationMs: 500)) != nil {
                added += 1
            }
        }
        await refreshStatsLight()
        showToast(added > 0 ? "Đã thêm \(added) mục cần ôn lại vào SRS!" : "Không có mục mới để thêm.")
    }

    // MARK: - True 2-Way iCloud Drive / Files Folder Sync

    func selectCloudFolder(url: URL) {
        do {
            let name = try cloudSyncManager.saveFolderURL(url)
            cloudSyncFolderName = name
            cloudSyncStatus = "Đã liên kết thư mục \"\(name)\". Bấm \"Đồng bộ ngay\" để gộp 2 chiều."
            showToast("Đã chọn thư mục \(name)")
        } catch {
            cloudSyncStatus = "Không thể lưu thư mục: \(error.localizedDescription)"
        }
    }

    func clearCloudFolder() {
        cloudSyncManager.clearSavedFolder()
        cloudSyncFolderName = nil
        cloudSyncStatus = "Đã hủy liên kết thư mục đồng bộ."
    }

    func performCloudSyncNow() async {
        guard let repo = repository, !isCloudSyncing else { return }
        let trimmedPass = cloudSyncPassphrase.trimmingCharacters(in: .whitespacesAndNewlines)
        let passphraseOpt: String? = trimmedPass.isEmpty ? nil : trimmedPass

        isCloudSyncing = true
        cloudSyncStatus = "Đang đọc và gộp tiến độ 2 chiều..."
        defer { isCloudSyncing = false }

        do {
            let outcome = try await cloudSyncManager.performTwoWaySync(passphrase: passphraseOpt) { existing in
                try await repo.mergeCloudBackupAndExport(existingContent: existing, passphrase: passphraseOpt)
            }
            try await repo.setSetting(key: "cloud_sync_encrypted", value: passphraseOpt == nil ? "0" : "1")
            await refreshAllData()
            await loadFlashcardDeck()
            let fileLabel = CloudFolderSyncManager.targetFilename(forPassphrase: passphraseOpt)
            let remoteNote = outcome.hadRemote ? "gộp với bản có sẵn" : "tạo bản mới"
            cloudSyncStatus = "Đồng bộ xong (\(remoteNote) → \(fileLabel)): +\(outcome.cardsMerged) thẻ, cập nhật \(outcome.cardsUpdated), +\(outcome.logsAdded) lượt học, +\(outcome.grammarMerged) ngữ pháp, +\(outcome.readingMerged) bài đọc."
            showToast("Đồng bộ 2 chiều thành công!")
        } catch {
            cloudSyncStatus = "Đồng bộ thất bại: \(error.localizedDescription)"
        }
    }

    func thirdPartyLicenses() -> String {
        KotoRepository.thirdPartyLicenses()
    }

    func privacyPolicyVi() -> String {
        KotoRepository.privacyPolicyVi()
    }

    func loadKanaChart(script: String) {
        kanaScript = script
        kanaItems = listKanaChart(script: script)
    }

    // MARK: - Settings, Reminders, Sync, Backup

    func updateSetting(key: String, value: String) async {
        guard let repo = repository else { return }
        do {
            try await repo.setSetting(key: key, value: value)
            self.settings = try await repo.loadSettings()
            await repo.persistWidgetSnapshot(stats: stats, settings: settings)
        } catch {
            showToast("Không thể lưu cài đặt.")
        }
    }

    func updateReminder(enabled: Bool, hour: Int, minute: Int) async {
        guard let repo = repository else { return }
        if enabled {
            let scheduled = await ReminderManager.scheduleDailyReminder(
                hour: hour,
                minute: minute,
                dueCount: Int(stats.dueCount)
            )
            if !scheduled {
                showToast("Hãy bật quyền Thông báo cho KotoJP trong Cài đặt iPhone.")
                try? await repo.setSetting(key: "reminders_enabled", value: "0")
                self.settings = (try? await repo.loadSettings()) ?? settings
                return
            }
            try? await repo.setSetting(key: "reminders_enabled", value: "1")
            try? await repo.setSetting(key: "reminder_hour", value: String(hour))
            try? await repo.setSetting(key: "reminder_minute", value: String(minute))
            self.settings = (try? await repo.loadSettings()) ?? settings
            showToast(String(format: "Đã đặt nhắc học hàng ngày lúc %02d:%02d", hour, minute))
        } else {
            ReminderManager.cancelDailyReminder()
            try? await repo.setSetting(key: "reminders_enabled", value: "0")
            self.settings = (try? await repo.loadSettings()) ?? settings
            showToast("Đã tắt nhắc học hàng ngày")
        }
    }

    func handleLanSyncDeepLink(_ rawUri: String) {
        selectedTab = .stats
        showLanSyncSheet = true
        guard let params = LanSyncClient.parseQrUri(rawUri) else {
            pendingLanSyncParams = nil
            lanSyncStatus = LanSyncError.invalidQrUri.localizedDescription
            return
        }
        pendingLanSyncParams = params
        lanSyncStatus = nil
    }

    func cancelPendingLanSync() {
        pendingLanSyncParams = nil
        lanSyncStatus = nil
    }

    func confirmPendingLanSync() async {
        guard let params = pendingLanSyncParams else { return }
        pendingLanSyncParams = nil
        await syncWithLanParams(params)
    }

    func syncWithLanQrUri(_ rawUri: String) async {
        guard let params = LanSyncClient.parseQrUri(rawUri) else {
            lanSyncStatus = LanSyncError.invalidQrUri.localizedDescription
            return
        }
        await syncWithLanParams(params)
    }

    private func syncWithLanParams(_ params: SyncQrParams) async {
        guard let repo = repository else {
            lanSyncStatus = "Ứng dụng đang khởi tạo dữ liệu. Vui lòng thử lại sau giây lát."
            return
        }
        guard !isSyncingLan else { return }

        isSyncingLan = true
        lanSyncStatus = "Đang kết nối an toàn với máy tính \(params.host.isEmpty ? params.ips.first ?? "" : params.host)..."
        defer { isSyncingLan = false }

        do {
            let localJson = try await repo.exportBackupJson()
            let mergedJson = try await LanSyncClient.syncWithHost(params: params, localBackupJson: localJson)
            let result = try await repo.importBackupJson(jsonStr: mergedJson)
            await refreshAllData()
            await loadFlashcardDeck()
            lanSyncStatus = "Đồng bộ thành công! Đã gộp \(result.cardsMerged) thẻ, cập nhật \(result.cardsUpdated) thẻ và \(result.logsAdded) lượt học."
            showToast("Đồng bộ với máy tính thành công!")
        } catch {
            lanSyncStatus = error.localizedDescription
        }
    }

    func prepareBackupDocument() async -> KotoBackupDocument? {
        guard let repo = repository else { return nil }
        do {
            let json = try await repo.exportBackupJson()
            return KotoBackupDocument(jsonText: json)
        } catch {
            showToast("Không thể tạo bản sao lưu.")
            return nil
        }
    }

    func restoreBackup(from url: URL) async {
        guard let repo = repository else { return }
        let maxBytes = CloudFolderSyncManager.maxBackupBytes
        let accessed = url.startAccessingSecurityScopedResource()
        defer {
            if accessed { url.stopAccessingSecurityScopedResource() }
        }
        do {
            let data = try await Task.detached(priority: .userInitiated) { () throws -> Data in
                let values = try url.resourceValues(forKeys: [.fileSizeKey])
                if let size = values.fileSize, size > maxBytes {
                    throw CloudFolderSyncError.ioFailure("Tệp sao lưu vượt quá giới hạn an toàn (32 MB).")
                }
                let raw = try Data(contentsOf: url)
                guard raw.count <= maxBytes else {
                    throw CloudFolderSyncError.ioFailure("Tệp sao lưu vượt quá giới hạn an toàn (32 MB).")
                }
                return raw
            }.value
            guard let jsonStr = String(data: data, encoding: .utf8) else {
                showToast("Tệp sao lưu không hợp lệ.")
                return
            }
            let res = try await repo.importBackupJson(jsonStr: jsonStr)
            await refreshAllData()
            await loadFlashcardDeck()
            showToast("Khôi phục xong: gộp \(res.cardsMerged) thẻ, \(res.logsAdded) lượt học")
        } catch {
            showToast("Lỗi khôi phục sao lưu: \(error.localizedDescription)")
        }
    }

    func prepareAnkiDocument(jlptLevel: String = "", lessonFilter: Int32 = -1) async -> AnkiTsvDocument? {
        guard let repo = repository else { return nil }
        do {
            let tsv = try await repo.exportAnkiTsv(jlptLevel: jlptLevel, lessonFilter: lessonFilter)
            return AnkiTsvDocument(tsvText: tsv)
        } catch {
            showToast("Không thể xuất tệp Anki.")
            return nil
        }
    }
}
