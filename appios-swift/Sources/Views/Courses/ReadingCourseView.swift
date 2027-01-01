import SwiftUI

struct ReadingCourseView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var selectedReadingId: ReadingSelection?

    private let readingLevelTabs = ["ALL", "N5", "N4", "N3", "N2", "N1"]

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        VStack(spacing: 0) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    ForEach(readingLevelTabs, id: \.self) { lvl in
                        let active = vm.readingLevelFilter == lvl
                        Button {
                            vm.readingLevelFilter = lvl
                            Task { await vm.loadReadingPassages() }
                        } label: {
                            Text(lvl == "ALL" ? "Tất cả (\(vm.readingTotalCount))" : lvl)
                                .font(.caption.weight(.bold))
                                .foregroundStyle(active ? palette.onPrimary : palette.textSecondary)
                                .padding(.horizontal, 12)
                                .padding(.vertical, 7)
                                .background(active ? palette.primaryButton : palette.surfaceVariant, in: Capsule())
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 10)
            }
            .background(palette.surface)

            ScrollView {
                LazyVStack(spacing: 10) {
                    if vm.readingPassages.isEmpty {
                        Text("Chưa có bài đọc hiểu ở cấp độ này.")
                            .font(.footnote)
                            .foregroundStyle(palette.textMuted)
                            .padding(.top, 32)
                    } else {
                        ForEach(vm.readingPassages) { item in
                            Button {
                                selectedReadingId = ReadingSelection(id: item.id)
                            } label: {
                                VStack(alignment: .leading, spacing: 8) {
                                    HStack {
                                        JlptBadge(level: item.level)
                                        Text("\(item.questionCount) câu hỏi")
                                            .font(.caption.weight(.semibold))
                                            .foregroundStyle(palette.textMuted)
                                        Spacer()
                                        if item.completed {
                                            Label("\(item.bestScore)/\(item.totalQuestions)", systemImage: "checkmark.circle.fill")
                                                .font(.caption2.weight(.bold))
                                                .foregroundStyle(palette.good.color)
                                        }
                                    }
                                    Text(item.titleJp)
                                        .font(.headline)
                                        .foregroundStyle(palette.textPrimary)
                                        .multilineTextAlignment(.leading)
                                    Text(item.titleVi)
                                        .font(.subheadline)
                                        .foregroundStyle(palette.textSecondary)
                                        .multilineTextAlignment(.leading)
                                    HStack {
                                        if item.attempts > 0 {
                                            Text("Đã làm \(item.attempts) lần")
                                                .font(.caption2)
                                                .foregroundStyle(palette.textMuted)
                                        }
                                        Spacer()
                                        Text("Đọc & làm bài →")
                                            .font(.caption.weight(.semibold))
                                            .foregroundStyle(palette.primary)
                                    }
                                }
                                .kotoCard(palette, cornerRadius: 14, padding: 14)
                            }
                            .buttonStyle(.plain)
                        }
                    }
                }
                .padding(16)
            }
        }
        .task {
            if vm.readingPassages.isEmpty {
                await vm.loadReadingPassages()
            }
        }
        .sheet(item: $selectedReadingId) { sel in
            ReadingDetailSheetView(readingId: sel.id)
                .environmentObject(vm)
        }
    }
}

private struct ReadingSelection: Identifiable {
    let id: String
}

private struct QuickLookupSelection: Identifiable {
    let query: String
    var id: String { query }
}

private struct ReadingDetailSheetView: View {
    let readingId: String

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var detail: ReadingPassageDetail?
    @State private var loading = true
    @State private var showFurigana = true
    @State private var showTranslation = false
    @State private var answers: [Int: Int] = [:]
    @State private var submitted = false
    @State private var quickLookupTarget: QuickLookupSelection?

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            Group {
                if loading {
                    ProgressView("Đang tải bài đọc...")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if let d = detail {
                    ScrollView {
                        VStack(alignment: .leading, spacing: 14) {
                            HStack {
                                JlptBadge(level: d.level)
                                Spacer()
                                if !d.passageFurigana.isEmpty {
                                    Toggle("Furigana", isOn: $showFurigana)
                                        .toggleStyle(.button)
                                        .controlSize(.small)
                                }
                                Toggle("Dịch nghĩa", isOn: $showTranslation)
                                    .toggleStyle(.button)
                                    .controlSize(.small)
                            }

                            VStack(alignment: .leading, spacing: 6) {
                                Text(d.titleJp)
                                    .font(.title3.bold())
                                    .foregroundStyle(palette.textPrimary)
                                Text(d.titleVi)
                                    .font(.subheadline)
                                    .foregroundStyle(palette.textMuted)
                            }

                            VStack(alignment: .leading, spacing: 10) {
                                Text(showFurigana && !d.passageFurigana.isEmpty ? d.passageFurigana : d.passageJp)
                                    .font(.body)
                                    .lineSpacing(6)
                                    .foregroundStyle(palette.textPrimary)

                                HStack {
                                    Button {
                                        vm.tts.speak(d.passageJp, slow: false, rateMultiplier: vm.audioSpeed)
                                    } label: {
                                        Label("Nghe bài đọc", systemImage: "speaker.wave.2.fill")
                                            .font(.caption.weight(.semibold))
                                    }
                                    .buttonStyle(.bordered)
                                    .controlSize(.small)

                                    Spacer()
                                }

                                if showTranslation && !d.translationVi.isEmpty {
                                    Divider()
                                    Text(d.translationVi)
                                        .font(.footnote)
                                        .foregroundStyle(palette.textSecondary)
                                }
                            }
                            .kotoCard(palette)

                            if !d.keyVocab.isEmpty {
                                VStack(alignment: .leading, spacing: 8) {
                                    Text("Từ vựng trọng tâm")
                                        .font(.subheadline.weight(.bold))
                                        .foregroundStyle(palette.textPrimary)
                                    WrappingFlowLayout(horizontalSpacing: 8, verticalSpacing: 8) {
                                        ForEach(d.keyVocab, id: \.self) { word in
                                            Button {
                                                quickLookupTarget = QuickLookupSelection(query: word)
                                            } label: {
                                                Text(word)
                                                    .font(.caption.weight(.semibold))
                                                    .foregroundStyle(palette.onPrimaryContainer)
                                                    .padding(.horizontal, 10)
                                                    .padding(.vertical, 6)
                                                    .background(palette.primaryContainer, in: Capsule())
                                            }
                                            .buttonStyle(.plain)
                                        }
                                    }
                                }
                            }

                            VStack(alignment: .leading, spacing: 12) {
                                Text("Câu hỏi đọc hiểu (\(d.questions.count))")
                                    .font(.headline)
                                    .foregroundStyle(palette.textPrimary)

                                ForEach(Array(d.questions.enumerated()), id: \.offset) { qIdx, q in
                                    VStack(alignment: .leading, spacing: 8) {
                                        Text("\(qIdx + 1). \(q.questionJp)")
                                            .font(.subheadline.weight(.bold))
                                            .foregroundStyle(palette.textPrimary)
                                        if !q.questionVi.isEmpty {
                                            Text(q.questionVi)
                                                .font(.caption)
                                                .foregroundStyle(palette.textMuted)
                                        }
                                        ForEach(Array(q.options.enumerated()), id: \.offset) { oIdx, opt in
                                            let isChosen = answers[qIdx] == oIdx
                                            let isCorrect = Int32(oIdx) == q.correctIndex
                                            let bg: Color = {
                                                if submitted {
                                                    if isCorrect { return palette.good.container }
                                                    if isChosen { return palette.again.container }
                                                }
                                                return isChosen ? palette.primaryContainer : palette.background
                                            }()
                                            Button {
                                                guard !submitted else { return }
                                                answers[qIdx] = oIdx
                                            } label: {
                                                HStack {
                                                    Text(opt)
                                                        .font(.footnote.weight(.medium))
                                                        .foregroundStyle(palette.textPrimary)
                                                        .multilineTextAlignment(.leading)
                                                    Spacer()
                                                    if submitted && isCorrect {
                                                        Image(systemName: "checkmark.circle.fill")
                                                            .foregroundStyle(palette.good.color)
                                                    } else if submitted && isChosen && !isCorrect {
                                                        Image(systemName: "xmark.circle.fill")
                                                            .foregroundStyle(palette.again.color)
                                                    }
                                                }
                                                .padding(10)
                                                .background(bg, in: RoundedRectangle(cornerRadius: 10))
                                            }
                                            .buttonStyle(.plain)
                                        }
                                        if submitted && !q.explanationVi.isEmpty {
                                            Text("Giải thích: \(q.explanationVi)")
                                                .font(.caption)
                                                .foregroundStyle(palette.textSecondary)
                                                .padding(.top, 2)
                                        }
                                    }
                                    .kotoCard(palette, cornerRadius: 14, padding: 12)
                                }

                                if !submitted {
                                    Button {
                                        submitted = true
                                        let score = d.questions.enumerated().reduce(0) { acc, pair in
                                            acc + (Int32(answers[pair.offset] ?? -1) == pair.element.correctIndex ? 1 : 0)
                                        }
                                        Task {
                                            await vm.submitReadingScore(
                                                readingId: d.id,
                                                score: Int32(score),
                                                total: Int32(d.questions.count)
                                            )
                                        }
                                    } label: {
                                        Text("Chấm điểm")
                                            .font(.headline)
                                            .foregroundStyle(palette.onPrimary)
                                            .frame(maxWidth: .infinity)
                                            .padding(.vertical, 12)
                                            .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 12))
                                    }
                                    .buttonStyle(.plain)
                                    .disabled(answers.count < d.questions.count)
                                } else {
                                    let score = d.questions.enumerated().reduce(0) { acc, pair in
                                        acc + (Int32(answers[pair.offset] ?? -1) == pair.element.correctIndex ? 1 : 0)
                                    }
                                    HStack {
                                        Text("Kết quả: \(score)/\(d.questions.count)")
                                            .font(.headline.bold())
                                            .foregroundStyle(palette.good.color)
                                        Spacer()
                                        Button("Làm lại") {
                                            answers = [:]
                                            submitted = false
                                        }
                                        .buttonStyle(.bordered)
                                        .controlSize(.small)
                                    }
                                }
                            }
                        }
                        .padding(16)
                    }
                    .background(palette.background.ignoresSafeArea())
                } else {
                    Text("Không tìm thấy bài đọc hiểu.")
                        .foregroundStyle(palette.textMuted)
                }
            }
            .navigationTitle("Đọc hiểu Dokkai")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .task {
                detail = await vm.fetchReadingPassageDetail(id: readingId)
                loading = false
            }
            .sheet(item: $quickLookupTarget) { target in
                QuickLookupSheetView(initialQuery: target.query)
                    .environmentObject(vm)
            }
        }
    }
}
