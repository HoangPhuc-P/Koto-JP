import SwiftUI

struct KanjiCourseView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var selectedKanjiDeck: KanjiPracticeSession?

    private let levelTabs = ["N5", "N4", "N3", "N2", "N1"]
    private let columns = Array(repeating: GridItem(.flexible(), spacing: 8), count: 4)

    private var levelSummary: LevelProgressSummary? {
        vm.allLevelProgress.first(where: { $0.level.uppercased() == vm.kanjiLevelFilter.uppercased() })
    }

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)
        let masteredCount = levelSummary.map { Int($0.kanjiMastered) } ?? vm.kanjiEntries.filter(\.isMastered).count
        let totalCount = levelSummary.map { Int($0.kanjiTotal) } ?? vm.kanjiEntries.count
        let dueCount = levelSummary.map { Int($0.kanjiDue) } ?? 0
        let pct = totalCount > 0 ? min(1.0, Double(masteredCount) / Double(totalCount)) : 0

        VStack(spacing: 0) {
            VStack(spacing: 10) {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        ForEach(levelTabs, id: \.self) { lvl in
                            let active = vm.kanjiLevelFilter == lvl
                            Button {
                                vm.kanjiLevelFilter = lvl
                                Task { await vm.loadKanjiByLevel() }
                            } label: {
                                Text(lvl)
                                    .font(.caption.weight(.bold))
                                    .foregroundStyle(active ? palette.onPrimary : palette.textSecondary)
                                    .padding(.horizontal, 14)
                                    .padding(.vertical, 7)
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

                VStack(spacing: 8) {
                    HStack {
                        Text("Kanji \(vm.kanjiLevelFilter): \(masteredCount) / \(totalCount) đã thuộc")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.textPrimary)
                        Spacer()
                        Text("\(Int(pct * 100))%")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.primary)
                    }
                    ProgressView(value: pct)
                        .tint(palette.primary)

                    Button {
                        Task {
                            let due = await vm.loadDueKanjiCards(level: vm.kanjiLevelFilter)
                            if due.isEmpty {
                                vm.showToast("Chưa có chữ Kanji đến hạn ở cấp \(vm.kanjiLevelFilter).")
                            } else {
                                selectedKanjiDeck = KanjiPracticeSession(
                                    title: "Ôn Kanji \(vm.kanjiLevelFilter) (FSRS)",
                                    cards: due
                                )
                            }
                        }
                    } label: {
                        HStack(spacing: 6) {
                            Image(systemName: "pencil.and.outline")
                            Text(dueCount > 0 ? "Ôn Kanji đến hạn (\(dueCount))" : "Luyện viết & ôn Kanji \(vm.kanjiLevelFilter)")
                                .fontWeight(.bold)
                        }
                        .font(.caption)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 9)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 10, style: .continuous))
                    }
                    .buttonStyle(.plain)
                }
                .padding(.horizontal, 16)
            }
            .padding(.vertical, 10)
            .background(palette.surface)

            ScrollView {
                if vm.isLoadingKanji {
                    ProgressView("Đang tải danh sách Kanji...")
                        .padding(.top, 40)
                } else if vm.kanjiEntries.isEmpty {
                    Text("Chưa có dữ liệu Kanji cho cấp độ \(vm.kanjiLevelFilter).")
                        .font(.footnote)
                        .foregroundStyle(palette.textMuted)
                        .padding(.top, 36)
                } else {
                    LazyVGrid(columns: columns, spacing: 10) {
                        ForEach(vm.kanjiEntries) { entry in
                            kanjiTile(entry: entry, palette: palette)
                        }
                    }
                    .padding(16)
                }
            }
        }
        .task {
            if vm.kanjiEntries.isEmpty {
                await vm.loadKanjiByLevel()
            }
        }
        .sheet(item: $selectedKanjiDeck) { session in
            KanjiPracticeSheetView(title: session.title, initialCards: session.cards)
                .environmentObject(vm)
        }
    }

    @ViewBuilder
    private func kanjiTile(entry: KanjiCardEntry, palette: KotoPalette) -> some View {
        let k = entry.info
        let isNew = entry.reps == 0

        Button {
            selectedKanjiDeck = KanjiPracticeSession(
                title: "Kanji \(k.character) · \(k.hanviet)",
                cards: [entry]
            )
        } label: {
            VStack(spacing: 4) {
                HStack {
                    if entry.isMastered {
                        Image(systemName: "checkmark.circle.fill")
                            .font(.system(size: 10))
                            .foregroundStyle(palette.good.color)
                    } else if !isNew {
                        Circle()
                            .fill(palette.primary)
                            .frame(width: 7, height: 7)
                    } else {
                        Color.clear.frame(width: 7, height: 7)
                    }
                    Spacer()
                    Text("\(k.strokeCount)n")
                        .font(.system(size: 9, weight: .semibold))
                        .foregroundStyle(palette.textMuted)
                }

                Text(k.character)
                    .font(.system(size: 30, weight: .bold))
                    .foregroundStyle(palette.textPrimary)

                Text(k.hanviet.isEmpty ? k.meaningVi : k.hanviet)
                    .font(.system(size: 10, weight: .semibold))
                    .foregroundStyle(palette.textSecondary)
                    .lineLimit(1)
                    .minimumScaleFactor(0.75)

                if entry.bestStrokeScore > 0 {
                    Text("\(entry.bestStrokeScore)đ")
                        .font(.system(size: 9, weight: .bold))
                        .foregroundStyle(palette.primary)
                }
            }
            .padding(8)
            .frame(maxWidth: .infinity, minHeight: 96)
            .background(
                entry.isMastered ? palette.good.container.opacity(0.45) : palette.surface,
                in: RoundedRectangle(cornerRadius: 12, style: .continuous)
            )
            .overlay(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .stroke(entry.isMastered ? palette.good.color.opacity(0.55) : palette.border, lineWidth: 1)
            )
        }
        .buttonStyle(.plain)
    }
}

private struct KanjiPracticeSession: Identifiable {
    let id = UUID()
    let title: String
    let cards: [KanjiCardEntry]
}

private struct KanjiPracticeSheetView: View {
    let title: String
    let initialCards: [KanjiCardEntry]

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var deck: [KanjiCardEntry] = []
    @State private var index: Int = 0
    @State private var sessionStrokeScore: Int32 = 0
    @State private var reviewed: Int = 0
    @State private var cardShownAt: Date = Date()
    @State private var isSubmitting: Bool = false

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            ScrollView {
                VStack(spacing: 16) {
                    if index < deck.count {
                        let card = deck[index]
                        let k = card.info

                        HStack {
                            Text(deck.count > 1 ? "Chữ \(index + 1) / \(deck.count)" : "Luyện viết & đánh giá FSRS")
                                .font(.caption.weight(.bold))
                                .foregroundStyle(palette.textMuted)
                            Spacer()
                            JlptBadge(level: k.jlpt)
                        }

                        VStack(alignment: .leading, spacing: 12) {
                            HStack(alignment: .top, spacing: 14) {
                                Text(k.character)
                                    .font(.system(size: 54, weight: .bold))
                                    .foregroundStyle(palette.onPrimaryContainer)
                                    .frame(width: 78, height: 78)
                                    .background(palette.primaryContainer, in: RoundedRectangle(cornerRadius: 16, style: .continuous))

                                VStack(alignment: .leading, spacing: 4) {
                                    if !k.hanviet.isEmpty {
                                        Text(k.hanviet.uppercased())
                                            .font(.headline.bold())
                                            .foregroundStyle(palette.primary)
                                    }
                                    Text(k.meaningVi.isEmpty ? k.meaningEn : k.meaningVi)
                                        .font(.subheadline.weight(.semibold))
                                        .foregroundStyle(palette.textPrimary)
                                    if !k.onReadings.isEmpty {
                                        Text("Âm On: \(k.onReadings)")
                                            .font(.caption)
                                            .foregroundStyle(palette.textSecondary)
                                    }
                                    if !k.kunReadings.isEmpty {
                                        Text("Âm Kun: \(k.kunReadings)")
                                            .font(.caption)
                                            .foregroundStyle(palette.textSecondary)
                                    }
                                    HStack(spacing: 8) {
                                        if !k.radical.isEmpty {
                                            Text("Bộ: \(k.radical)")
                                        }
                                        Text("\(k.strokeCount) nét")
                                        if max(card.bestStrokeScore, sessionStrokeScore) > 0 {
                                            Text("Cao nhất: \(max(card.bestStrokeScore, sessionStrokeScore))đ")
                                                .foregroundStyle(palette.good.color)
                                        }
                                    }
                                    .font(.caption2.weight(.semibold))
                                    .foregroundStyle(palette.textMuted)
                                }
                                Spacer()
                            }

                            if !k.strokePaths.isEmpty {
                                Divider()
                                KanjiStrokeView(
                                    strokePaths: k.strokePaths,
                                    diagramSize: 160,
                                    onStrokeEvaluated: { score in
                                        sessionStrokeScore = max(sessionStrokeScore, score)
                                    }
                                )
                            } else {
                                Text("Chữ Kanji này chưa có dữ liệu nét KanjiVG.")
                                    .font(.caption)
                                    .foregroundStyle(palette.textMuted)
                            }
                        }
                        .kotoCard(palette, cornerRadius: 16, padding: 14)

                        VStack(alignment: .leading, spacing: 8) {
                            Text("Mức độ nhớ chữ Kanji này:")
                                .font(.caption.weight(.bold))
                                .foregroundStyle(palette.textSecondary)

                            HStack(spacing: 8) {
                                kanjiRateButton("Quên", palette.again, .again, card.info.character)
                                kanjiRateButton("Khó", palette.hard, .hard, card.info.character)
                                kanjiRateButton("Tốt", palette.good, .good, card.info.character)
                                kanjiRateButton("Dễ", palette.easy, .easy, card.info.character)
                            }
                        }
                    } else {
                        VStack(spacing: 12) {
                            Image(systemName: "checkmark.seal.fill")
                                .font(.system(size: 50))
                                .foregroundStyle(palette.good.color)
                            Text("Hoàn thành! Đã lưu \(reviewed) lượt ôn Kanji.")
                                .font(.headline)
                                .foregroundStyle(palette.textPrimary)
                                .multilineTextAlignment(.center)
                            Button("Đóng") { dismiss() }
                                .buttonStyle(.borderedProminent)
                                .tint(palette.primaryButton)
                        }
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 48)
                    }
                }
                .padding(16)
            }
            .background(palette.background.ignoresSafeArea())
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .onAppear {
                deck = initialCards
                index = 0
                sessionStrokeScore = 0
                reviewed = 0
                cardShownAt = Date()
            }
        }
    }

    @ViewBuilder
    private func kanjiRateButton(
        _ label: String,
        _ colors: KotoRatingColors,
        _ rating: ReviewRating,
        _ kanjiChar: String
    ) -> some View {
        Button {
            guard !isSubmitting, index < deck.count else { return }
            isSubmitting = true
            let currentCard = deck[index]
            let score = sessionStrokeScore
            Task {
                defer { isSubmitting = false }
                let elapsed = max(200, Int64(Date().timeIntervalSince(cardShownAt) * 1000))
                if let updated = await vm.submitKanjiReview(
                    kanjiChar: kanjiChar,
                    rating: rating,
                    strokeScore: score,
                    durationMs: elapsed
                ) {
                    deck[index] = updated
                    reviewed += 1
                    if rating == .again && deck.count > 1 {
                        let reinsert = min(deck.count, index + 3)
                        deck.insert(updated, at: reinsert)
                    } else if rating == .again && deck.count == 1 {
                        vm.showToast("Đã ghi nhận 'Quên' cho \(currentCard.info.character)")
                    }
                }
                index += 1
                sessionStrokeScore = 0
                cardShownAt = Date()
            }
        } label: {
            Text(label)
                .font(.subheadline.bold())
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
        .disabled(isSubmitting)
    }
}
