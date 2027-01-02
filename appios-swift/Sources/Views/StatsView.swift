import SwiftUI
import UniformTypeIdentifiers

struct StatsView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var showSettingsSheet = false

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            ScrollView {
                VStack(spacing: 16) {
                    heatmapCard(palette: palette)
                    jlptMasteryMapCard(palette: palette)
                    examHistoryCard(palette: palette)
                    forecastCard(palette: palette)
                    maturityCard(palette: palette)
                    leechListCard(palette: palette)
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 12)
            }
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Thống kê")
            .toolbar {
                ToolbarItem(placement: .topBarTrailing) {
                    Button {
                        showSettingsSheet = true
                    } label: {
                        Image(systemName: "gearshape")
                    }
                    .accessibilityLabel("Cài đặt & Đồng bộ")
                }
            }
            .refreshable {
                await vm.refreshAllData()
            }
            .sheet(isPresented: $showSettingsSheet) {
                SettingsSyncView()
                    .environmentObject(vm)
            }
        }
    }

    private static func dateSlug() -> String {
        let f = DateFormatter()
        f.dateFormat = "yyyyMMdd"
        return f.string(from: Date())
    }

    // MARK: - 30-Day Heatmap

    @ViewBuilder
    private func heatmapCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("Nhịp học 30 ngày qua")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Label("\(vm.stats.streakDays) ngày liên tiếp", systemImage: "flame.fill")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.favorite)
            }
            Heatmap30DaysView(days: vm.stats.heatmap30d)
        }
        .kotoCard(palette)
    }

    // MARK: - JLPT N5 -> N1 Mastery Map

    @ViewBuilder
    private func jlptMasteryMapCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Bản đồ làm chủ JLPT N5 → N1")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Text("5 cấp độ")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(palette.textMuted)
            }

            if vm.allLevelProgress.isEmpty {
                Text("Đang tổng hợp tiến độ các cấp độ JLPT...")
                    .font(.footnote)
                    .foregroundStyle(palette.textMuted)
            } else {
                ForEach(vm.allLevelProgress) { p in
                    let totalItems = max(1, Int(p.vocabTotal + p.kanjiTotal + p.grammarTotal + p.readingTotal))
                    let masteredItems = Int(p.vocabMastered + p.kanjiMastered + p.grammarMastered + p.readingCompleted)
                    let overallPct = min(1.0, Double(masteredItems) / Double(totalItems))

                    VStack(alignment: .leading, spacing: 6) {
                        HStack {
                            JlptBadge(level: p.level)
                            Text("\(Int((overallPct * 100).rounded()))% tổng thể")
                                .font(.caption.weight(.bold))
                                .foregroundStyle(palette.textPrimary)
                            Spacer()
                            if p.mockExamPassedCount > 0 {
                                Label("Đạt \(p.mockExamPassedCount) lần", systemImage: "checkmark.seal.fill")
                                    .font(.caption2.weight(.bold))
                                    .foregroundStyle(palette.good.color)
                            } else if p.bestMockScore > 0 {
                                Text("Cao nhất \(p.bestMockScore)đ")
                                    .font(.caption2.weight(.bold))
                                    .foregroundStyle(palette.primary)
                            }
                        }

                        ProgressView(value: overallPct)
                            .tint(overallPct >= 0.8 ? palette.good.color : palette.primary)

                        HStack(spacing: 10) {
                            Text("Từ: \(p.vocabMastered)/\(p.vocabTotal)")
                            Text("Kanji: \(p.kanjiMastered)/\(p.kanjiTotal)")
                            Text("NP: \(p.grammarMastered)/\(p.grammarTotal)")
                            Text("Đọc: \(p.readingCompleted)/\(p.readingTotal)")
                        }
                        .font(.system(size: 10.5, weight: .medium))
                        .foregroundStyle(palette.textMuted)
                        .lineLimit(1)
                        .minimumScaleFactor(0.75)
                    }
                    .padding(10)
                    .background(palette.background, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                }
            }
        }
        .kotoCard(palette)
    }

    // MARK: - Recent Mock Exam History

    @ViewBuilder
    private func examHistoryCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("Lịch sử Thi thử")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Text("\(vm.examHistory.count) bài")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.primary)
            }

            if vm.examHistory.isEmpty {
                Text("Chưa có bài thi thử nào. Vào tab Luyện tập → Thi thử JLPT để kiểm tra trình độ!")
                    .font(.footnote)
                    .foregroundStyle(palette.textMuted)
            } else {
                ForEach(vm.examHistory.prefix(6)) { record in
                    VStack(alignment: .leading, spacing: 6) {
                        HStack {
                            JlptBadge(level: record.jlptLevel)
                            Text(record.preset == "full" ? "Đề đầy đủ" : "Thi nhanh")
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(palette.textSecondary)
                            Spacer()
                            Text("\(record.totalScore)/100")
                                .font(.subheadline.bold())
                                .foregroundStyle(record.passed ? palette.good.color : palette.again.color)
                            Text(record.passed ? "ĐẠT" : "CHƯA ĐẠT")
                                .font(.system(size: 10, weight: .bold))
                                .foregroundStyle(record.passed ? palette.good.onContainer : palette.again.onContainer)
                                .padding(.horizontal, 7)
                                .padding(.vertical, 2)
                                .background(record.passed ? palette.good.container : palette.again.container, in: Capsule())
                        }

                        if !record.sectionScores.isEmpty {
                            WrappingFlowLayout(horizontalSpacing: 6, verticalSpacing: 4) {
                                ForEach(record.sectionScores) { sec in
                                    Text("\(sec.labelVi): \(sec.correct)/\(sec.total)")
                                        .font(.system(size: 10, weight: .medium))
                                        .foregroundStyle(palette.textMuted)
                                        .padding(.horizontal, 7)
                                        .padding(.vertical, 2)
                                        .background(palette.surfaceVariant, in: Capsule())
                                }
                            }
                        }

                        Text(Self.formatExamTimestamp(record.takenAt))
                            .font(.caption2)
                            .foregroundStyle(palette.textMuted)
                    }
                    .padding(10)
                    .background(palette.background, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
                }
            }
        }
        .kotoCard(palette)
    }

    private static func formatExamTimestamp(_ epoch: Int64) -> String {
        let secs = epoch > 1_000_000_000_000 ? Double(epoch) / 1000.0 : Double(epoch)
        let date = Date(timeIntervalSince1970: secs)
        let f = DateFormatter()
        f.dateFormat = "dd/MM/yyyy HH:mm"
        return f.string(from: date)
    }

    // MARK: - 14-Day Forecast

    @ViewBuilder
    private func forecastCard(palette: KotoPalette) -> some View {
        let maxCount = max(1, vm.forecast14d.map { Int($0.count) }.max() ?? 1)
        let totalUpcoming = vm.forecast14d.reduce(0) { $0 + Int($1.count) }

        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Text("Dự báo lịch ôn 14 ngày tới")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Text("\(totalUpcoming) thẻ")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.primary)
            }

            if vm.forecast14d.isEmpty {
                Text("Bắt đầu ôn tập để xem dự báo khối lượng thẻ trong 2 tuần tới.")
                    .font(.footnote)
                    .foregroundStyle(palette.textMuted)
            } else {
                HStack(alignment: .bottom, spacing: 4) {
                    ForEach(Array(vm.forecast14d.enumerated()), id: \.offset) { idx, item in
                        let ratio = CGFloat(item.count) / CGFloat(maxCount)
                        VStack(spacing: 4) {
                            if item.count > 0 {
                                Text("\(item.count)")
                                    .font(.system(size: 8.5, weight: .semibold))
                                    .foregroundStyle(palette.textMuted)
                                    .lineLimit(1)
                                    .minimumScaleFactor(0.7)
                            }
                            RoundedRectangle(cornerRadius: 4, style: .continuous)
                                .fill(idx == 0 ? palette.accent : palette.primary)
                                .frame(maxWidth: .infinity)
                                .frame(height: max(4, ratio * 76))
                            Text(idx == 0 ? "Nay" : "\(idx + 1)")
                                .font(.system(size: 9))
                                .foregroundStyle(palette.textMuted)
                        }
                    }
                }
                .frame(height: 112, alignment: .bottom)
            }
        }
        .kotoCard(palette)
    }

    // MARK: - Card Maturity Bar

    @ViewBuilder
    private func maturityCard(palette: KotoPalette) -> some View {
        let m = vm.maturityStats
        let total = max(1, Int(m.newCount + m.learningCount + m.youngCount + m.matureCount))

        VStack(alignment: .leading, spacing: 12) {
            Text("Mức độ ghi nhớ từ vựng")
                .font(.headline)
                .foregroundStyle(palette.textPrimary)

            GeometryReader { geo in
                let w = geo.size.width
                HStack(spacing: 2) {
                    maturitySlice(count: Int(m.matureCount), total: total, width: w, color: palette.good.color)
                    maturitySlice(count: Int(m.youngCount), total: total, width: w, color: palette.primary)
                    maturitySlice(count: Int(m.learningCount), total: total, width: w, color: palette.hard.color)
                    maturitySlice(count: Int(m.newCount), total: total, width: w, color: palette.border)
                }
                .clipShape(Capsule())
            }
            .frame(height: 14)

            LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 8) {
                maturityLegend(label: "Thành thục", count: m.matureCount, color: palette.good.color, palette: palette)
                maturityLegend(label: "Đang nhớ tốt", count: m.youngCount, color: palette.primary, palette: palette)
                maturityLegend(label: "Đang học", count: m.learningCount, color: palette.hard.color, palette: palette)
                maturityLegend(label: "Chưa học", count: m.newCount, color: palette.borderStrong, palette: palette)
            }
        }
        .kotoCard(palette)
    }

    @ViewBuilder
    private func maturitySlice(count: Int, total: Int, width: CGFloat, color: Color) -> some View {
        if count > 0 {
            Rectangle()
                .fill(color)
                .frame(width: max(4, width * CGFloat(count) / CGFloat(total)))
        }
    }

    @ViewBuilder
    private func maturityLegend(label: String, count: Int32, color: Color, palette: KotoPalette) -> some View {
        HStack(spacing: 6) {
            Circle()
                .fill(color)
                .frame(width: 9, height: 9)
            Text(label)
                .font(.caption)
                .foregroundStyle(palette.textMuted)
            Spacer()
            Text("\(count)")
                .font(.caption.bold())
                .foregroundStyle(palette.textPrimary)
        }
    }

    // MARK: - Leech List

    @ViewBuilder
    private func leechListCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("Từ hay quên")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Text("\(vm.leechWords.count) từ")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.accent)
            }

            if vm.leechWords.isEmpty {
                Text("Tuyệt vời! Hiện tại bạn chưa có từ nào bị nhầm nhiều lần.")
                    .font(.footnote)
                    .foregroundStyle(palette.textMuted)
            } else {
                ForEach(vm.leechWords.prefix(10)) { word in
                    HStack(spacing: 10) {
                        VStack(alignment: .leading, spacing: 2) {
                            HStack(spacing: 6) {
                                Text(word.kanji.isEmpty ? word.hiragana : word.kanji)
                                    .font(.subheadline.bold())
                                    .foregroundStyle(palette.textPrimary)
                                if !word.kanji.isEmpty && word.hiragana != word.kanji {
                                    Text(word.hiragana)
                                        .font(.caption)
                                        .foregroundStyle(palette.accent)
                                }
                            }
                            Text(word.meaning)
                                .font(.caption)
                                .foregroundStyle(palette.textSecondary)
                                .lineLimit(1)
                        }
                        Spacer()
                        Text("Quên \(word.lapses) lần")
                            .font(.caption2.weight(.bold))
                            .foregroundStyle(palette.again.onContainer)
                            .padding(.horizontal, 8)
                            .padding(.vertical, 3)
                            .background(palette.again.container, in: Capsule())

                        Button {
                            vm.tts.speak(word.hiragana.isEmpty ? word.kanji : word.hiragana, slow: false)
                        } label: {
                            Image(systemName: "speaker.wave.2")
                                .font(.caption)
                                .foregroundStyle(palette.primary)
                        }
                        .buttonStyle(.plain)
                    }
                    .padding(.vertical, 4)
                    if word.id != vm.leechWords.prefix(10).last?.id {
                        Divider()
                    }
                }
            }
        }
        .kotoCard(palette)
    }
}
