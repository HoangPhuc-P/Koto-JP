import SwiftUI

struct PracticeView: View {
    @EnvironmentObject var vm: KotoViewModel
    @Environment(\.colorScheme) var colorScheme

    @State var showLessonPicker = false

    // JLPT Mock Exam state
    @State var examLevel: String = "N5"
    @State var examPreset: String = "quick"
    @State var examSession: ExamSession?
    @State var examIndex: Int = 0
    @State var examAnswers: [Int32] = []
    @State var examEndDate: Date?
    @State var examRemainingSecs: Int = 0
    @State var examResult: ExamResult?
    @State var examAddedWrongToSrs: Bool = false
    @State var examShowCancelConfirm: Bool = false
    @State var examShowSubmitConfirm: Bool = false

    var isMockExamTimerActive: Bool {
        vm.practiceMode == .mockExam && examSession != nil && examResult == nil && examEndDate != nil
    }

    let jlptLevels = ["ALL", "N5", "N4", "N3", "N2", "N1"]
    let examLevels = ["N5", "N4", "N3", "N2", "N1"]

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 0) {
                topControls(palette: palette)
                Divider()

                ScrollView {
                    VStack(spacing: 16) {
                        switch vm.practiceMode {
                        case .flashcard:
                            flashcardContent(palette: palette)
                        case .quiz:
                            quizContent(palette: palette)
                        case .typing:
                            typingContent(palette: palette)
                        case .mockExam:
                            mockExamContent(palette: palette)
                        }
                    }
                    .padding(16)
                }
                .background(palette.background)
            }
            .navigationTitle("Luyện tập")
            .task(id: isMockExamTimerActive) {
                guard isMockExamTimerActive else { return }
                while !Task.isCancelled {
                    guard let endDate = examEndDate, examSession != nil, examResult == nil else { break }
                    let remaining = max(0, Int(ceil(endDate.timeIntervalSinceNow)))
                    examRemainingSecs = remaining
                    if remaining == 0 {
                        await finishMockExam()
                        break
                    }
                    try? await Task.sleep(nanoseconds: 500_000_000)
                }
            }
            .alert("Hủy bài thi thử?", isPresented: $examShowCancelConfirm) {
                Button("Tiếp tục làm", role: .cancel) {}
                Button("Hủy bài", role: .destructive) { cancelMockExam() }
            } message: {
                Text("Tiến độ bài thi hiện tại sẽ không được lưu.")
            }
            .alert("Nộp bài sớm?", isPresented: $examShowSubmitConfirm) {
                Button("Tiếp tục làm", role: .cancel) {}
                Button("Nộp bài") { Task { await finishMockExam() } }
            } message: {
                let unanswered = examAnswers.filter { $0 < 0 }.count
                Text(unanswered > 0
                     ? "Bạn còn \(unanswered) câu chưa chọn đáp án. Vẫn nộp bài ngay?"
                     : "Bạn đã trả lời tất cả câu hỏi. Nộp bài để xem kết quả?")
            }
            .sheet(isPresented: $showLessonPicker) {
                LessonPickerSheet(
                    lessons: vm.lessons,
                    customVocabCount: vm.customVocabCount,
                    selectedLesson: vm.practiceLessonFilter,
                    onSelect: { lesson in
                        vm.practiceLessonFilter = lesson
                        reloadActivePracticeMode()
                    },
                    onDismiss: { showLessonPicker = false }
                )
            }
        }
    }

    func reloadActivePracticeMode() {
        Task {
            switch vm.practiceMode {
            case .flashcard: await vm.loadFlashcardDeck()
            case .quiz: await vm.loadQuiz()
            case .typing: await vm.loadTypingDeck()
            case .mockExam: break
            }
        }
    }

    var activeLessonLabel: String {
        if vm.practiceLessonFilter == -1 { return "Tất cả bài" }
        if vm.practiceLessonFilter == 0 { return "Từ của tôi" }
        if let found = vm.lessons.first(where: { $0.lesson == vm.practiceLessonFilter }) {
            return "Bài \(found.lesson): \(found.title)"
        }
        return "Bài \(vm.practiceLessonFilter)"
    }

    // MARK: - Top Controls (Sub-mode + JLPT + Lesson Picker)

    @ViewBuilder
    func topControls(palette: KotoPalette) -> some View {
        VStack(spacing: 10) {
            Picker("Chế độ luyện tập", selection: $vm.practiceMode) {
                ForEach(PracticeSubMode.allCases) { mode in
                    Text(mode.title).tag(mode)
                }
            }
            .pickerStyle(.segmented)
            .padding(.horizontal, 16)
            .onChange(of: vm.practiceMode) { _ in
                reloadActivePracticeMode()
            }

            HStack(spacing: 8) {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 6) {
                        ForEach(jlptLevels, id: \.self) { lvl in
                            let selected = vm.practiceJlptFilter == lvl
                            Button {
                                vm.practiceJlptFilter = lvl
                                if vm.practiceLessonFilter > 0 {
                                    vm.practiceLessonFilter = -1
                                }
                                reloadActivePracticeMode()
                            } label: {
                                Text(lvl == "ALL" ? "Tất cả" : lvl)
                                    .font(.caption2.weight(.bold))
                                    .foregroundStyle(selected ? palette.onPrimary : palette.textSecondary)
                                    .padding(.horizontal, 10)
                                    .padding(.vertical, 6)
                                    .background(
                                        selected ? palette.primaryButton : palette.surfaceVariant,
                                        in: Capsule()
                                    )
                            }
                            .buttonStyle(.plain)
                        }
                    }
                }

                Button {
                    showLessonPicker = true
                } label: {
                    HStack(spacing: 4) {
                        Image(systemName: "line.3.horizontal.decrease.circle")
                        Text(activeLessonLabel)
                            .lineLimit(1)
                            .truncationMode(.tail)
                    }
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(palette.onPrimaryContainer)
                    .padding(.horizontal, 10)
                    .padding(.vertical, 6)
                    .background(palette.primaryContainer, in: Capsule())
                }
                .buttonStyle(.plain)
                .frame(maxWidth: 165, alignment: .trailing)
            }
            .padding(.horizontal, 16)
        }
        .padding(.vertical, 10)
        .background(palette.surface)
    }

    // MARK: - Flashcard Sub-Screen
}
