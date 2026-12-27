import SwiftUI

struct PracticeView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var showLessonPicker = false

    private let jlptLevels = ["ALL", "N5", "N4", "N3", "N2", "N1"]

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
                        }
                    }
                    .padding(16)
                }
                .background(palette.background)
            }
            .navigationTitle("Luyện tập")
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

    private func reloadActivePracticeMode() {
        Task {
            switch vm.practiceMode {
            case .flashcard: await vm.loadFlashcardDeck()
            case .quiz: await vm.loadQuiz()
            case .typing: await vm.loadTypingDeck()
            }
        }
    }

    private var activeLessonLabel: String {
        if vm.practiceLessonFilter == -1 { return "Tất cả bài" }
        if vm.practiceLessonFilter == 0 { return "Từ của tôi" }
        if let found = vm.lessons.first(where: { $0.lesson == vm.practiceLessonFilter }) {
            return "Bài \(found.lesson): \(found.title)"
        }
        return "Bài \(vm.practiceLessonFilter)"
    }

    // MARK: - Top Controls (Sub-mode + JLPT + Lesson Picker)

    @ViewBuilder
    private func topControls(palette: KotoPalette) -> some View {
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

    @ViewBuilder
    private func flashcardContent(palette: KotoPalette) -> some View {
        if let card = vm.currentFlashcard {
            let total = vm.flashcardDeck.count
            let currentNum = min(vm.flashcardIndex + 1, total)

            // Header bar: progress + Undo + Shuffle
            HStack(spacing: 10) {
                Text("Thẻ \(currentNum) / \(total)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.textMuted)
                Spacer()
                Button {
                    Task { await vm.undoLastFlashcardReview() }
                } label: {
                    Label("Hoàn tác", systemImage: "arrow.uturn.backward")
                        .font(.caption.weight(.semibold))
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
                .disabled(!vm.canUndoReview)

                Button {
                    vm.shuffleRemainingDeck()
                } label: {
                    Label("Trộn", systemImage: "shuffle")
                        .font(.caption.weight(.semibold))
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }

            ProgressView(value: total > 0 ? Double(currentNum) / Double(total) : 0)
                .tint(palette.primary)

            // Main Flashcard
            VStack(spacing: 16) {
                HStack {
                    if !card.level.isEmpty {
                        JlptBadge(level: card.level)
                    }
                    if card.lesson > 0 {
                        Text("Bài \(card.lesson)")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(palette.textMuted)
                    } else if card.lesson == 0 {
                        Text("Từ của tôi")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(palette.primary)
                    }
                    Spacer()
                    Button {
                        Task { await vm.toggleFavoriteCurrentCard() }
                    } label: {
                        Image(systemName: card.isFavorite ? "star.fill" : "star")
                            .font(.title3)
                            .foregroundStyle(card.isFavorite ? palette.favorite : palette.textMuted)
                    }
                    .buttonStyle(.plain)
                }

                Spacer(minLength: 8)

                // Front
                if vm.isCardFlipped {
                    FuriganaTextView(
                        surface: card.kanji.isEmpty ? card.hiragana : card.kanji,
                        reading: card.hiragana,
                        fontSize: 40,
                        alignment: .center
                    )
                } else {
                    Text(card.kanji.isEmpty ? card.hiragana : card.kanji)
                        .font(.system(size: 46, weight: .bold))
                        .foregroundStyle(palette.textPrimary)
                        .multilineTextAlignment(.center)
                }

                // Audio controls
                HStack(spacing: 12) {
                    let speech = card.hiragana.isEmpty ? card.kanji : card.hiragana
                    Button {
                        vm.tts.speak(speech, slow: false)
                    } label: {
                        Label("Nghe", systemImage: "speaker.wave.2.fill")
                            .font(.caption.weight(.semibold))
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.small)

                    Button {
                        vm.tts.speak(speech, slow: true)
                    } label: {
                        Label("Chậm", systemImage: "tortoise.fill")
                            .font(.caption.weight(.semibold))
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.small)
                }

                if vm.isCardFlipped {
                    Divider()
                        .padding(.vertical, 4)

                    VStack(spacing: 8) {
                        if vm.settings.showRomaji && !card.romaji.isEmpty {
                            Text(card.romaji)
                                .font(.subheadline)
                                .foregroundStyle(palette.textMuted)
                        }
                        if !card.hanviet.isEmpty {
                            Text("Hán Việt: \(card.hanviet)")
                                .font(.footnote.weight(.bold))
                                .foregroundStyle(palette.primary)
                        }
                        Text(card.meaning)
                            .font(.title3.bold())
                            .foregroundStyle(palette.textPrimary)
                            .multilineTextAlignment(.center)

                        if !card.wordType.isEmpty {
                            Text(card.wordType)
                                .font(.caption)
                                .foregroundStyle(palette.textMuted)
                        }

                        if !card.exampleJp.isEmpty {
                            VStack(spacing: 4) {
                                Text(card.exampleJp)
                                    .font(.footnote.weight(.medium))
                                    .foregroundStyle(palette.textSecondary)
                                    .multilineTextAlignment(.center)
                                if !card.exampleVi.isEmpty {
                                    Text(card.exampleVi)
                                        .font(.caption)
                                        .foregroundStyle(palette.textMuted)
                                        .multilineTextAlignment(.center)
                                }
                            }
                            .padding(10)
                            .frame(maxWidth: .infinity)
                            .background(palette.background, in: RoundedRectangle(cornerRadius: 10))
                        }

                        if !card.note.isEmpty {
                            Text(card.note)
                                .font(.caption)
                                .foregroundStyle(palette.textMuted)
                                .multilineTextAlignment(.center)
                        }
                    }
                } else {
                    Text("Chạm nút bên dưới để lật thẻ xem nghĩa")
                        .font(.footnote)
                        .foregroundStyle(palette.textMuted)
                        .padding(.top, 12)
                }

                Spacer(minLength: 8)
            }
            .frame(maxWidth: .infinity, minHeight: 330)
            .kotoCard(palette, cornerRadius: 20, padding: 20)
            .onTapGesture {
                if !vm.isCardFlipped {
                    vm.flipCurrentCard()
                }
            }

            // Hide rating buttons until card is flipped!
            if !vm.isCardFlipped {
                Button {
                    withAnimation(.easeInOut(duration: 0.2)) {
                        vm.flipCurrentCard()
                    }
                } label: {
                    Text("Xem đáp án")
                        .font(.headline)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 14)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 14))
                }
                .buttonStyle(.plain)
            } else {
                let preview = vm.currentSchedulePreview
                HStack(spacing: 8) {
                    ratingButton(
                        title: "Quên",
                        interval: preview?.againLabel ?? "Học lại",
                        colors: palette.again,
                        rating: .again
                    )
                    ratingButton(
                        title: "Khó",
                        interval: preview?.hardLabel ?? "1 ngày",
                        colors: palette.hard,
                        rating: .hard
                    )
                    ratingButton(
                        title: "Tốt",
                        interval: preview?.goodLabel ?? "3 ngày",
                        colors: palette.good,
                        rating: .good
                    )
                    ratingButton(
                        title: "Dễ",
                        interval: preview?.easyLabel ?? "7 ngày",
                        colors: palette.easy,
                        rating: .easy
                    )
                }
            }
        } else {
            VStack(spacing: 14) {
                Image(systemName: "checkmark.circle.fill")
                    .font(.system(size: 48))
                    .foregroundStyle(palette.good.color)
                Text(vm.sessionReviewedCount > 0 ? "Hoàn thành phiên ôn tập!" : "Không có thẻ cần ôn trong bộ lọc này")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                    .multilineTextAlignment(.center)
                Text("Bạn đã ôn \(vm.sessionReviewedCount) lượt trong phiên này. Hãy chọn bài học khác hoặc tải thêm thẻ mới.")
                    .font(.footnote)
                    .foregroundStyle(palette.textMuted)
                    .multilineTextAlignment(.center)
                HStack(spacing: 10) {
                    if vm.canUndoReview {
                        Button("Hoàn tác thẻ cuối") {
                            Task { await vm.undoLastFlashcardReview() }
                        }
                        .buttonStyle(.bordered)
                    }
                    Button("Tải thêm thẻ") {
                        Task { await vm.loadFlashcardDeck() }
                    }
                    .buttonStyle(.borderedProminent)
                }
            }
            .frame(maxWidth: .infinity)
            .kotoCard(palette, cornerRadius: 18, padding: 24)
        }
    }

    @ViewBuilder
    private func ratingButton(title: String, interval: String, colors: KotoRatingColors, rating: ReviewRating) -> some View {
        Button {
            Task { await vm.submitFlashcardRating(rating) }
        } label: {
            VStack(spacing: 4) {
                Text(title)
                    .font(.subheadline.bold())
                Text(interval)
                    .font(.caption2.weight(.medium))
                    .lineLimit(1)
                    .minimumScaleFactor(0.75)
            }
            .foregroundStyle(colors.onContainer)
            .frame(maxWidth: .infinity)
            .padding(.vertical, 12)
            .background(colors.container, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .stroke(colors.color.opacity(0.45), lineWidth: 1)
            )
        }
        .buttonStyle(.plain)
    }

    // MARK: - 4-Mode Quiz Sub-Screen

    @ViewBuilder
    private func quizContent(palette: KotoPalette) -> some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(QuizModeOption.allCases) { m in
                    let active = vm.quizMode == m
                    Button {
                        vm.quizMode = m
                        Task { await vm.loadQuiz() }
                    } label: {
                        Text(m.title)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(active ? palette.onPrimaryContainer : palette.textMuted)
                            .padding(.horizontal, 12)
                            .padding(.vertical, 7)
                            .background(
                                active ? palette.primaryContainer : palette.surface,
                                in: Capsule()
                            )
                            .overlay(Capsule().stroke(active ? palette.primary : palette.border, lineWidth: 1))
                    }
                    .buttonStyle(.plain)
                }
            }
        }

        if vm.quizIndex < vm.quizQuestions.count {
            let q = vm.quizQuestions[vm.quizIndex]
            let total = vm.quizQuestions.count

            HStack {
                Text("Câu \(vm.quizIndex + 1) / \(total)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.textMuted)
                Spacer()
                Text("Đúng: \(vm.quizCorrectCount)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.good.color)
            }

            VStack(spacing: 14) {
                if vm.quizMode == .listening {
                    Button {
                        vm.tts.speak(q.prompt, slow: false)
                    } label: {
                        VStack(spacing: 8) {
                            Image(systemName: "speaker.wave.3.fill")
                                .font(.system(size: 38))
                            Text("Chạm để nghe lại")
                                .font(.caption.weight(.semibold))
                        }
                        .foregroundStyle(palette.primary)
                        .padding(20)
                        .background(palette.primaryContainer, in: Circle())
                    }
                    .buttonStyle(.plain)
                } else {
                    Text(q.prompt)
                        .font(.system(size: 28, weight: .bold))
                        .foregroundStyle(palette.textPrimary)
                        .multilineTextAlignment(.center)
                }

                if !q.subPrompt.isEmpty {
                    Text(q.subPrompt)
                        .font(.subheadline)
                        .foregroundStyle(palette.textMuted)
                        .multilineTextAlignment(.center)
                }
            }
            .frame(maxWidth: .infinity, minHeight: 150)
            .kotoCard(palette, cornerRadius: 18, padding: 20)

            VStack(spacing: 10) {
                ForEach(Array(q.options.enumerated()), id: \.offset) { idx, option in
                    let isSelected = vm.quizSelectedOption == idx
                    let isCorrect = Int32(idx) == q.correctIndex
                    let bg: Color = {
                        guard vm.quizSelectedOption != nil else { return palette.surface }
                        if isCorrect { return palette.good.container }
                        if isSelected { return palette.again.container }
                        return palette.surface
                    }()
                    let border: Color = {
                        guard vm.quizSelectedOption != nil else { return palette.border }
                        if isCorrect { return palette.good.color }
                        if isSelected { return palette.again.color }
                        return palette.border
                    }()

                    Button {
                        Task { await vm.answerQuizOption(idx) }
                    } label: {
                        HStack {
                            Text(option)
                                .font(.subheadline.weight(.medium))
                                .foregroundStyle(palette.textPrimary)
                                .multilineTextAlignment(.leading)
                            Spacer()
                            if vm.quizSelectedOption != nil {
                                if isCorrect {
                                    Image(systemName: "checkmark.circle.fill")
                                        .foregroundStyle(palette.good.color)
                                } else if isSelected {
                                    Image(systemName: "xmark.circle.fill")
                                        .foregroundStyle(palette.again.color)
                                }
                            }
                        }
                        .padding(14)
                        .frame(maxWidth: .infinity)
                        .background(bg, in: RoundedRectangle(cornerRadius: 12))
                        .overlay(RoundedRectangle(cornerRadius: 12).stroke(border, lineWidth: 1.2))
                    }
                    .buttonStyle(.plain)
                    .disabled(vm.quizSelectedOption != nil)
                }
            }

            if vm.quizSelectedOption != nil {
                if !q.hint.isEmpty {
                    Text("Gợi ý: \(q.hint)")
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
                Button {
                    vm.nextQuizQuestion()
                } label: {
                    Text(vm.quizIndex + 1 < total ? "Câu tiếp theo →" : "Xem kết quả")
                        .font(.headline)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 13)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 12))
                }
                .buttonStyle(.plain)
            }
        } else {
            VStack(spacing: 14) {
                Image(systemName: "trophy.fill")
                    .font(.system(size: 44))
                    .foregroundStyle(palette.favorite)
                Text(vm.quizQuestions.isEmpty ? "Chưa đủ từ để tạo trắc nghiệm" : "Kết quả: \(vm.quizCorrectCount) / \(vm.quizQuestions.count)")
                    .font(.title3.bold())
                    .foregroundStyle(palette.textPrimary)
                Button("Làm bộ trắc nghiệm mới") {
                    Task { await vm.loadQuiz() }
                }
                .buttonStyle(.borderedProminent)
            }
            .frame(maxWidth: .infinity)
            .kotoCard(palette, cornerRadius: 18, padding: 24)
        }
    }

    // MARK: - Active Recall Typing Sub-Screen

    @ViewBuilder
    private func typingContent(palette: KotoPalette) -> some View {
        if let card = vm.currentTypingCard {
            let total = vm.typingCards.count
            let liveKana = romajiToKana(input: vm.typingInput)

            HStack {
                Text("Câu \(vm.typingIndex + 1) / \(total)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.textMuted)
                Spacer()
                Text("Đúng: \(vm.typingCorrectCount)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.good.color)
            }

            VStack(spacing: 12) {
                if !card.level.isEmpty {
                    JlptBadge(level: card.level)
                }
                Text("Gõ cách đọc tiếng Nhật cho từ sau:")
                    .font(.caption)
                    .foregroundStyle(palette.textMuted)
                Text(card.meaning)
                    .font(.title2.bold())
                    .foregroundStyle(palette.textPrimary)
                    .multilineTextAlignment(.center)
                if !card.hanviet.isEmpty {
                    Text("Gợi ý Hán Việt: \(card.hanviet)")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(palette.primary)
                }
                if !card.kanji.isEmpty && card.kanji != card.hiragana {
                    Text(card.kanji)
                        .font(.title.bold())
                        .foregroundStyle(palette.textSecondary)
                }
            }
            .frame(maxWidth: .infinity, minHeight: 170)
            .kotoCard(palette, cornerRadius: 18, padding: 20)

            VStack(alignment: .leading, spacing: 8) {
                TextField("Nhập Romaji hoặc Hiragana (vd: taberu)...", text: $vm.typingInput)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .padding(12)
                    .background(palette.surface, in: RoundedRectangle(cornerRadius: 12))
                    .overlay(RoundedRectangle(cornerRadius: 12).stroke(palette.borderStrong, lineWidth: 1))
                    .disabled(vm.typingSubmitted)
                    .onSubmit {
                        Task { await vm.submitTypingAnswer() }
                    }

                if !vm.typingInput.isEmpty {
                    HStack(spacing: 6) {
                        Text("Chuyển sang Kana:")
                            .font(.caption)
                            .foregroundStyle(palette.textMuted)
                        Text(liveKana)
                            .font(.subheadline.bold())
                            .foregroundStyle(palette.primary)
                    }
                }
            }

            if !vm.typingSubmitted {
                Button {
                    Task { await vm.submitTypingAnswer() }
                } label: {
                    Text("Kiểm tra")
                        .font(.headline)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 13)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 12))
                }
                .buttonStyle(.plain)
                .disabled(vm.typingInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
            } else {
                let resultColors = vm.typingWasCorrect ? palette.good : palette.again
                VStack(alignment: .leading, spacing: 6) {
                    HStack {
                        Image(systemName: vm.typingWasCorrect ? "checkmark.circle.fill" : "xmark.circle.fill")
                        Text(vm.typingWasCorrect ? "Chính xác!" : "Chưa chính xác")
                            .fontWeight(.bold)
                        Spacer()
                        Button {
                            vm.tts.speak(card.hiragana.isEmpty ? card.kanji : card.hiragana, slow: false)
                        } label: {
                            Image(systemName: "speaker.wave.2.fill")
                        }
                    }
                    .foregroundStyle(resultColors.onContainer)

                    Text("Đáp án: \(card.kanji.isEmpty ? card.hiragana : "\(card.kanji) (\(card.hiragana))")")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(resultColors.onContainer)
                    if !card.romaji.isEmpty {
                        Text("Romaji: \(card.romaji)")
                            .font(.caption)
                            .foregroundStyle(resultColors.onContainer.opacity(0.85))
                    }
                }
                .padding(14)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(resultColors.container, in: RoundedRectangle(cornerRadius: 12))

                Button {
                    vm.nextTypingCard()
                } label: {
                    Text(vm.typingIndex + 1 < total ? "Từ tiếp theo →" : "Xem tổng kết")
                        .font(.headline)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 13)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 12))
                }
                .buttonStyle(.plain)
            }
        } else {
            VStack(spacing: 14) {
                Image(systemName: "keyboard.badge.ellipsis")
                    .font(.system(size: 44))
                    .foregroundStyle(palette.primary)
                Text(vm.typingCards.isEmpty ? "Chưa có thẻ luyện gõ trong bộ lọc này" : "Hoàn thành! Đúng \(vm.typingCorrectCount)/\(vm.typingCards.count)")
                    .font(.title3.bold())
                    .foregroundStyle(palette.textPrimary)
                Button("Luyện bộ gõ mới") {
                    Task { await vm.loadTypingDeck() }
                }
                .buttonStyle(.borderedProminent)
            }
            .frame(maxWidth: .infinity)
            .kotoCard(palette, cornerRadius: 18, padding: 24)
        }
    }
}
