import Foundation

// MARK: - App Constants & Shared Enums

enum AppConstants {
    static let appGroupIdentifier = "group.vn.kotojp.shared"
    static let widgetSnapshotFileName = "widget_snapshot.json"
}

enum AppTab: Int, CaseIterable, Hashable {
    case home = 0
    case dictionary = 1
    case practice = 2
    case courses = 3
    case stats = 4

    var title: String {
        switch self {
        case .home: return "Hôm nay"
        case .dictionary: return "Tra cứu"
        case .practice: return "Luyện tập"
        case .courses: return "Khóa học"
        case .stats: return "Thống kê"
        }
    }

    var systemImage: String {
        switch self {
        case .home: return "house.fill"
        case .dictionary: return "magnifyingglass"
        case .practice: return "rectangle.stack.fill"
        case .courses: return "book.fill"
        case .stats: return "chart.bar.fill"
        }
    }
}

enum AppThemeMode: String, CaseIterable, Identifiable {
    case system = "system"
    case light = "light"
    case dark = "dark"

    var id: String { rawValue }

    var label: String {
        switch self {
        case .system: return "Theo hệ thống"
        case .light: return "Sáng"
        case .dark: return "Tối"
        }
    }
}

enum TargetJlptOption: String, CaseIterable, Identifiable {
    case beginner = "BEGINNER"
    case n5 = "N5"
    case n4 = "N4"
    case n3 = "N3"
    case n2 = "N2"
    case n1 = "N1"
    case all = "ALL"

    var id: String { rawValue }

    var shortLabel: String {
        switch self {
        case .beginner: return "Mới học"
        case .n5: return "N5"
        case .n4: return "N4"
        case .n3: return "N3"
        case .n2: return "N2"
        case .n1: return "N1"
        case .all: return "Tất cả"
        }
    }

    var descriptionVi: String {
        switch self {
        case .beginner: return "Làm quen Hiragana/Katakana & N5 cơ bản"
        case .n5: return "Sơ cấp cơ bản (666 từ · 27 bài)"
        case .n4: return "Sơ trung cấp (601 từ · 23 bài)"
        case .n3: return "Trung cấp (807 từ · 20 bài)"
        case .n2: return "Trung cao cấp (1.737 từ · 61 bài)"
        case .n1: return "Cao cấp (3.304 từ · 107 bài)"
        case .all: return "Toàn bộ giáo trình N5 – N1 (7.115 từ)"
        }
    }

    /// JLPT level string passed into Core filter APIs ("" means all levels).
    var coreLevelFilter: String {
        switch self {
        case .beginner: return "N5"
        case .all: return ""
        default: return rawValue
        }
    }
}

enum PracticeSubMode: Int, CaseIterable, Identifiable {
    case flashcard = 0
    case quiz = 1
    case typing = 2
    case mockExam = 3

    var id: Int { rawValue }

    var title: String {
        switch self {
        case .flashcard: return "Flashcard"
        case .quiz: return "Trắc nghiệm"
        case .typing: return "Gõ nhớ"
        case .mockExam: return "Thi thử JLPT"
        }
    }
}

enum QuizModeOption: String, CaseIterable, Identifiable {
    case meaning = "meaning"
    case reading = "reading"
    case fillBlank = "fill_blank"
    case listening = "listening"

    var id: String { rawValue }

    var title: String {
        switch self {
        case .meaning: return "Nghĩa Việt"
        case .reading: return "Cách đọc"
        case .fillBlank: return "Điền chỗ trống"
        case .listening: return "Nghe hiểu"
        }
    }
}

enum CourseSegment: Int, CaseIterable, Identifiable {
    case vocab = 0
    case kanji = 1
    case grammar = 2
    case reading = 3
    case kana = 4

    var id: Int { rawValue }

    var title: String {
        switch self {
        case .vocab: return "Từ vựng"
        case .kanji: return "Kanji"
        case .grammar: return "Ngữ pháp"
        case .reading: return "Đọc hiểu"
        case .kana: return "Chữ cái"
        }
    }
}

enum GrammarQuizModeOption: String, CaseIterable, Identifiable {
    case meaning = "meaning"
    case fillBlank = "fill_blank"

    var id: String { rawValue }

    var title: String {
        switch self {
        case .meaning: return "Nghĩa"
        case .fillBlank: return "Điền chỗ trống"
        }
    }
}

enum DictSourceFilter: Int32, CaseIterable, Identifiable {
    case all = 0
    case curriculum = 1
    case extended = 2
    case myWords = 3

    var id: Int32 { rawValue }

    var title: String {
        switch self {
        case .all: return "Tất cả"
        case .curriculum: return "Giáo trình"
        case .extended: return "Từ điển mở rộng"
        case .myWords: return "Từ của tôi"
        }
    }
}

struct AppSettingsState: Equatable {
    var dailyGoal: Int = 20
    var newCardsPerDay: Int = 20
    var fsrsRetention: Double = 0.90
    var onboardingDone: Bool = false
    var showRomaji: Bool = true
    var autoSpeakOnFlip: Bool = true
    var targetJlptLevel: String = "N5"
    var themeMode: AppThemeMode = .system
    var remindersEnabled: Bool = false
    var reminderHour: Int = 20
    var reminderMinute: Int = 0
    var cloudSyncEncrypted: Bool = false
    var advancedSrsExpanded: Bool = false
}

struct WidgetSnapshot: Codable, Equatable {
    let dueCount: Int
    let reviewedToday: Int
    let dailyGoal: Int
    let streakDays: Int
    let masteredCount: Int
    let targetLevel: String
    let updatedAtEpoch: TimeInterval
}

// MARK: - Identifiable Conformances for SwiftUI Sheets & Lists

extension DictEntry: Identifiable {}
extension VocabEntry: Identifiable {}
extension GrammarEntry: Identifiable {}

extension LessonSummary: Identifiable {
    public var id: Int32 { lesson }
}

extension KanjiInfo: Identifiable {
    public var id: String { character }
}

extension KanaItem: Identifiable {
    public var id: String { "\(script)_\(kana)_\(romaji)" }
}

extension GrammarCardEntry: Identifiable {
    public var id: String { entry.id }
}

extension ReadingPassageSummary: Identifiable {}
extension ReadingPassageDetail: Identifiable {}
extension ExamQuestion: Identifiable {}

extension ExamSectionScore: Identifiable {
    public var id: String { section }
}

extension KanjiCardEntry: Identifiable {
    public var id: String { info.character }
}

extension ExamHistoryRecord: Identifiable {}

extension LevelProgressSummary: Identifiable {
    public var id: String { level }
}
