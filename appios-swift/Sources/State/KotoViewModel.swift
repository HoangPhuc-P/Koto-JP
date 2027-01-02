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
    var repository: KotoRepository?
    let tts = JapaneseTtsService()
    let cloudSyncManager = CloudFolderSyncManager()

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
    var cardShownAt: Date = Date()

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
    @Published var updateState: IosUpdateUiState = .idle

    var dictSearchTask: Task<Void, Never>?
    var grammarSearchTask: Task<Void, Never>?
    var toastTask: Task<Void, Never>?
    var isSubmittingFlashcard = false
    var dictSearchGen: Int = 0
    var grammarSearchGen: Int = 0
    var kanjiLoadGen: Int = 0
    var flashcardLoadGen: Int = 0
    var quizLoadGen: Int = 0
    var typingLoadGen: Int = 0
    var readingLoadGen: Int = 0
    var lastRequeuedVocabId: String?
    var lastActiveDay: Date?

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
            Task { [weak self] in
                await self?.checkForIosUpdate(passive: true)
            }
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

}
