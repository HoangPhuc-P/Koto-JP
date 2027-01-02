import SwiftUI

struct GrammarCourseView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var expandedGrammarId: String?
    @State private var showGrammarQuiz = false
    @State private var showGrammarSrs = false

    private let grammarLevelTabs = ["ALL", "N5", "N4", "N3", "N2", "N1"]

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        VStack(spacing: 0) {
            VStack(spacing: 8) {
                HStack(spacing: 8) {
                    HStack {
                        Image(systemName: "magnifyingglass")
                            .foregroundStyle(palette.textMuted)
                        TextField("Tìm mẫu ngữ pháp hoặc nghĩa...", text: $vm.grammarQuery)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                            .onChange(of: vm.grammarQuery) { _ in
                                vm.scheduleGrammarSearch()
                            }
                        if !vm.grammarQuery.isEmpty {
                            Button {
                                vm.grammarQuery = ""
                                Task { await vm.searchGrammarNow() }
                            } label: {
                                Image(systemName: "xmark.circle.fill")
                                    .foregroundStyle(palette.textMuted)
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.horizontal, 12)
                    .padding(.vertical, 8)
                    .background(palette.background, in: RoundedRectangle(cornerRadius: 10))

                    Button {
                        showGrammarQuiz = true
                    } label: {
                        Label("Quiz", systemImage: "questionmark.circle.fill")
                            .font(.caption.weight(.bold))
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.small)
                }
                .padding(.horizontal, 16)

                HStack(spacing: 8) {
                    Button {
                        showGrammarSrs = true
                    } label: {
                        HStack(spacing: 6) {
                            Image(systemName: "rectangle.stack.fill")
                            Text("Ôn Ngữ pháp (SRS)")
                                .fontWeight(.bold)
                            if vm.grammarDueCount > 0 {
                                Text("\(vm.grammarDueCount)")
                                    .font(.caption2.weight(.bold))
                                    .padding(.horizontal, 6)
                                    .padding(.vertical, 2)
                                    .background(palette.onPrimary.opacity(0.22), in: Capsule())
                            }
                        }
                        .font(.caption)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 8)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 10))
                    }
                    .buttonStyle(.plain)
                }
                .padding(.horizontal, 16)

                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 6) {
                        ForEach(grammarLevelTabs, id: \.self) { lvl in
                            let active = vm.grammarLevelFilter == lvl
                            Button {
                                vm.grammarLevelFilter = lvl
                                Task { await vm.searchGrammarNow() }
                            } label: {
                                Text(lvl == "ALL" ? "Tất cả (\(vm.grammarTotalCount))" : lvl)
                                    .font(.caption2.weight(.bold))
                                    .foregroundStyle(active ? palette.onPrimary : palette.textSecondary)
                                    .padding(.horizontal, 11)
                                    .padding(.vertical, 6)
                                    .background(
                                        active ? palette.primaryButton : palette.surfaceVariant,
                                        in: Capsule()
                                    )
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.horizontal, 16)
                }
            }
            .padding(.vertical, 10)
            .background(palette.surface)

            ScrollView {
                LazyVStack(spacing: 10) {
                    HStack {
                        Text("Đã nắm vững \(vm.masteredGrammarIds.count) mẫu ngữ pháp")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(palette.textMuted)
                        Spacer()
                    }

                    if vm.grammarEntries.isEmpty {
                        Text("Không tìm thấy mẫu ngữ pháp phù hợp.")
                            .font(.footnote)
                            .foregroundStyle(palette.textMuted)
                            .padding(.top, 32)
                    } else {
                        ForEach(vm.grammarEntries) { item in
                            grammarCard(item: item, palette: palette)
                        }
                    }
                }
                .padding(16)
            }
        }
        .sheet(isPresented: $showGrammarQuiz) {
            GrammarQuizSheetView(level: vm.grammarLevelFilter)
                .environmentObject(vm)
        }
        .sheet(isPresented: $showGrammarSrs) {
            GrammarSrsSheetView(level: vm.grammarLevelFilter)
                .environmentObject(vm)
        }
    }

    @ViewBuilder
    private func grammarCard(item: GrammarEntry, palette: KotoPalette) -> some View {
        let isExpanded = expandedGrammarId == item.id
        let isMastered = vm.masteredGrammarIds.contains(item.id)

        VStack(alignment: .leading, spacing: 10) {
            HStack(alignment: .top, spacing: 8) {
                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 6) {
                        JlptBadge(level: item.level)
                        if isMastered {
                            Label("Đã thuộc", systemImage: "checkmark.circle.fill")
                                .font(.caption2.weight(.bold))
                                .foregroundStyle(palette.good.color)
                        }
                    }
                    Text(item.pattern)
                        .font(.headline)
                        .foregroundStyle(palette.textPrimary)
                    Text(item.meaningVi)
                        .font(.subheadline)
                        .foregroundStyle(palette.textSecondary)
                }
                Spacer()
                Button {
                    Task { await vm.toggleGrammarMastered(item.id) }
                } label: {
                    Image(systemName: isMastered ? "checkmark.seal.fill" : "checkmark.seal")
                        .font(.title3)
                        .foregroundStyle(isMastered ? palette.good.color : palette.textMuted)
                }
                .buttonStyle(.plain)
            }
            .contentShape(Rectangle())
            .onTapGesture {
                withAnimation(.easeInOut(duration: 0.2)) {
                    expandedGrammarId = isExpanded ? nil : item.id
                }
            }

            if isExpanded {
                Divider()
                if !item.formation.isEmpty {
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Cấu trúc")
                            .font(.caption2.weight(.bold))
                            .foregroundStyle(palette.textMuted)
                        Text(item.formation)
                            .font(.footnote.weight(.semibold))
                            .foregroundStyle(palette.primary)
                    }
                }
                if !item.explanationVi.isEmpty {
                    Text(item.explanationVi)
                        .font(.footnote)
                        .foregroundStyle(palette.textSecondary)
                }
                if !item.exampleJp.isEmpty {
                    grammarExampleRow(jp: item.exampleJp, vi: item.exampleVi, palette: palette)
                }
                if !item.example2Jp.isEmpty {
                    grammarExampleRow(jp: item.example2Jp, vi: item.example2Vi, palette: palette)
                }
            }
        }
        .kotoCard(palette, cornerRadius: 14, padding: 14)
    }

    @ViewBuilder
    private func grammarExampleRow(jp: String, vi: String, palette: KotoPalette) -> some View {
        HStack(alignment: .top, spacing: 8) {
            VStack(alignment: .leading, spacing: 2) {
                Text(jp)
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(palette.textPrimary)
                if !vi.isEmpty {
                    Text(vi)
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
            }
            Spacer()
            Button {
                vm.tts.speak(jp, slow: false)
            } label: {
                Image(systemName: "speaker.wave.2.fill")
                    .font(.caption)
                    .foregroundStyle(palette.primary)
                    .padding(7)
                    .background(palette.primaryContainer, in: Circle())
            }
            .buttonStyle(.plain)
        }
        .padding(10)
        .background(palette.background, in: RoundedRectangle(cornerRadius: 10))
    }
}

private struct GrammarQuizSheetView: View {
    let level: String

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var quizMode: GrammarQuizModeOption = .meaning
    @State private var questions: [QuizQuestion] = []
    @State private var index = 0
    @State private var selected: Int?
    @State private var correctCount = 0

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 16) {
                Picker("Chế độ Quiz", selection: $quizMode) {
                    ForEach(GrammarQuizModeOption.allCases) { mode in
                        Text(mode.title).tag(mode)
                    }
                }
                .pickerStyle(.segmented)
                .onChange(of: quizMode) { _ in
                    Task {
                        questions = await vm.generateGrammarQuizQuestions(level: level, mode: quizMode)
                        index = 0
                        selected = nil
                        correctCount = 0
                    }
                }

                if index < questions.count {
                    let q = questions[index]
                    HStack {
                        Text("Câu \(index + 1)/\(questions.count)")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.textMuted)
                        Spacer()
                        Text("Đúng: \(correctCount)")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.good.color)
                    }

                    VStack(spacing: 8) {
                        Text(q.prompt)
                            .font(.title3.bold())
                            .foregroundStyle(palette.textPrimary)
                            .multilineTextAlignment(.center)
                        if !q.subPrompt.isEmpty {
                            Text(q.subPrompt)
                                .font(.footnote)
                                .foregroundStyle(palette.textMuted)
                                .multilineTextAlignment(.center)
                        }
                    }
                    .frame(maxWidth: .infinity)
                    .kotoCard(palette)

                    VStack(spacing: 10) {
                        ForEach(Array(q.options.enumerated()), id: \.offset) { idx, opt in
                            let isSel = selected == idx
                            let isRight = Int32(idx) == q.correctIndex
                            Button {
                                guard selected == nil else { return }
                                selected = idx
                                if isRight { correctCount += 1 }
                            } label: {
                                HStack {
                                    Text(opt)
                                        .font(.subheadline.weight(.medium))
                                        .foregroundStyle(palette.textPrimary)
                                        .multilineTextAlignment(.leading)
                                    Spacer()
                                }
                                .padding(13)
                                .background(
                                    selected == nil ? palette.surface :
                                        (isRight ? palette.good.container : (isSel ? palette.again.container : palette.surface)),
                                    in: RoundedRectangle(cornerRadius: 12)
                                )
                                .overlay(
                                    RoundedRectangle(cornerRadius: 12)
                                        .stroke(selected == nil ? palette.border : (isRight ? palette.good.color : palette.border), lineWidth: 1)
                                )
                            }
                            .buttonStyle(.plain)
                        }
                    }

                    if selected != nil {
                        Button(index + 1 < questions.count ? "Câu tiếp theo →" : "Xem kết quả") {
                            index += 1
                            selected = nil
                        }
                        .buttonStyle(.borderedProminent)
                        .tint(palette.primaryButton)
                    }
                    Spacer()
                } else {
                    Spacer()
                    Image(systemName: "rosette")
                        .font(.system(size: 48))
                        .foregroundStyle(palette.primary)
                    Text(questions.isEmpty ? "Chưa đủ mẫu ngữ pháp để tạo đề." : "Hoàn thành! Đúng \(correctCount)/\(questions.count)")
                        .font(.title3.bold())
                        .foregroundStyle(palette.textPrimary)
                    Button("Làm bộ đề mới") {
                        Task {
                            questions = await vm.generateGrammarQuizQuestions(level: level, mode: quizMode)
                            index = 0
                            selected = nil
                            correctCount = 0
                        }
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(palette.primaryButton)
                    Spacer()
                }
            }
            .padding(16)
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Trắc nghiệm Ngữ pháp")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .task {
                questions = await vm.generateGrammarQuizQuestions(level: level, mode: quizMode)
            }
        }
    }
}

private struct GrammarSrsSheetView: View {
    let level: String

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var deck: [GrammarCardEntry] = []
    @State private var index = 0
    @State private var isFlipped = false
    @State private var preview: SchedulePreview?
    @State private var reviewed = 0
    @State private var cardShownAt = Date()
    @State private var loading = true
    @State private var isSubmitting = false

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 16) {
                if loading {
                    Spacer()
                    ProgressView("Đang tải thẻ ngữ pháp...")
                    Spacer()
                } else if index < deck.count {
                    let card = deck[index]
                    let entry = card.entry

                    HStack {
                        Text("Mẫu \(index + 1) / \(deck.count)")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.textMuted)
                        Spacer()
                        JlptBadge(level: entry.level)
                    }

                    VStack(spacing: 12) {
                        Text(entry.pattern)
                            .font(.title.bold())
                            .foregroundStyle(palette.textPrimary)
                            .multilineTextAlignment(.center)
                        if !entry.blankPromptJp.isEmpty && !isFlipped {
                            Text(entry.blankPromptJp)
                                .font(.subheadline)
                                .foregroundStyle(palette.textSecondary)
                                .multilineTextAlignment(.center)
                        }

                        if isFlipped {
                            Divider()
                            Text(entry.meaningVi)
                                .font(.headline)
                                .foregroundStyle(palette.primary)
                                .multilineTextAlignment(.center)
                            if !entry.formation.isEmpty {
                                Text(entry.formation)
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(palette.textSecondary)
                            }
                            if !entry.explanationVi.isEmpty {
                                Text(entry.explanationVi)
                                    .font(.footnote)
                                    .foregroundStyle(palette.textMuted)
                                    .multilineTextAlignment(.center)
                            }
                            if !entry.exampleJp.isEmpty {
                                VStack(spacing: 3) {
                                    Text(entry.exampleJp)
                                        .font(.footnote.weight(.semibold))
                                        .foregroundStyle(palette.textPrimary)
                                    if !entry.exampleVi.isEmpty {
                                        Text(entry.exampleVi)
                                            .font(.caption)
                                            .foregroundStyle(palette.textMuted)
                                    }
                                }
                                .padding(10)
                                .frame(maxWidth: .infinity)
                                .background(palette.background, in: RoundedRectangle(cornerRadius: 10))
                            }
                        } else {
                            Text("Chạm \"Xem đáp án\" để lật thẻ ngữ pháp")
                                .font(.footnote)
                                .foregroundStyle(palette.textMuted)
                                .padding(.top, 8)
                        }
                    }
                    .frame(maxWidth: .infinity, minHeight: 240)
                    .kotoCard(palette, cornerRadius: 18, padding: 20)

                    if !isFlipped {
                        Button {
                            withAnimation(.easeInOut(duration: 0.2)) { isFlipped = true }
                            if vm.settings.autoSpeakOnFlip && !entry.exampleJp.isEmpty {
                                vm.tts.speak(entry.exampleJp, slow: false)
                            }
                        } label: {
                            Text("Xem đáp án")
                                .font(.headline)
                                .foregroundStyle(palette.onPrimary)
                                .frame(maxWidth: .infinity)
                                .padding(.vertical, 13)
                                .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 14))
                        }
                        .buttonStyle(.plain)
                    } else {
                        HStack(spacing: 8) {
                            grammarRateButton("Quên", preview?.againLabel ?? "Học lại", palette.again, .again, entry.id)
                            grammarRateButton("Khó", preview?.hardLabel ?? "1 ngày", palette.hard, .hard, entry.id)
                            grammarRateButton("Tốt", preview?.goodLabel ?? "3 ngày", palette.good, .good, entry.id)
                            grammarRateButton("Dễ", preview?.easyLabel ?? "7 ngày", palette.easy, .easy, entry.id)
                        }
                    }
                    Spacer()
                } else {
                    Spacer()
                    Image(systemName: "checkmark.seal.fill")
                        .font(.system(size: 50))
                        .foregroundStyle(palette.good.color)
                    Text(reviewed > 0 ? "Hoàn thành! Đã ôn \(reviewed) mẫu ngữ pháp" : "Không có mẫu ngữ pháp đến hạn.")
                        .font(.headline)
                        .foregroundStyle(palette.textPrimary)
                        .multilineTextAlignment(.center)
                    Button("Tải lại") {
                        Task { await loadDeck() }
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(palette.primaryButton)
                    Spacer()
                }
            }
            .padding(16)
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Ôn Ngữ pháp (FSRS v5)")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .task { await loadDeck() }
        }
    }

    @ViewBuilder
    private func grammarRateButton(
        _ title: String,
        _ interval: String,
        _ colors: KotoRatingColors,
        _ rating: ReviewRating,
        _ grammarId: String
    ) -> some View {
        Button {
            guard !isSubmitting, index < deck.count else { return }
            isSubmitting = true
            let currentCard = deck[index]
            Task {
                defer { isSubmitting = false }
                let elapsed = max(200, Int64(Date().timeIntervalSince(cardShownAt) * 1000))
                await vm.submitGrammarReview(grammarId: grammarId, rating: rating, durationMs: elapsed)
                reviewed += 1
                if rating == .again && deck.count > 1 {
                    let reinsert = min(deck.count, index + 3)
                    deck.insert(currentCard, at: reinsert)
                }
                index += 1
                isFlipped = false
                cardShownAt = Date()
                await refreshPreview()
            }
        } label: {
            VStack(spacing: 3) {
                Text(title).font(.subheadline.bold())
                Text(interval).font(.caption2).lineLimit(1).minimumScaleFactor(0.75)
            }
            .foregroundStyle(colors.onContainer)
            .frame(maxWidth: .infinity)
            .padding(.vertical, 11)
            .background(colors.container, in: RoundedRectangle(cornerRadius: 12))
            .overlay(RoundedRectangle(cornerRadius: 12).stroke(colors.color.opacity(0.45), lineWidth: 1))
        }
        .buttonStyle(.plain)
    }

    private func loadDeck() async {
        loading = true
        deck = await vm.loadDueGrammarCards(level: level)
        index = 0
        isFlipped = false
        reviewed = 0
        cardShownAt = Date()
        await refreshPreview()
        loading = false
    }

    private func refreshPreview() async {
        guard index < deck.count else {
            preview = nil
            return
        }
        preview = await vm.previewGrammarSchedule(grammarId: deck[index].entry.id)
    }
}
