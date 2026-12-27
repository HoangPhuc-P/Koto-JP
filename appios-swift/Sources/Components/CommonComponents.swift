import SwiftUI

struct JlptBadge: View {
    let level: String
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)
        let colors = palette.jlptColors(for: level)
        let display = level.isEmpty ? "Khác" : level.uppercased()

        Text(display)
            .font(.caption2.weight(.bold))
            .foregroundStyle(colors.onContainer)
            .padding(.horizontal, 8)
            .padding(.vertical, 3)
            .background(colors.container, in: Capsule())
    }
}

struct Heatmap30DaysView: View {
    let days: [DailyStat]
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)
        if days.isEmpty {
            Text("Chưa có dữ liệu hoạt động 30 ngày.")
                .font(.footnote)
                .foregroundStyle(palette.textMuted)
        } else {
            let activeDays = days.filter { $0.count > 0 }.count
            let firstRow = Array(days.prefix(15))
            let secondRow = Array(days.dropFirst(15).prefix(15))

            VStack(alignment: .leading, spacing: 6) {
                heatmapRow(firstRow, palette: palette)
                if !secondRow.isEmpty {
                    heatmapRow(secondRow, palette: palette)
                }
                HStack {
                    Text("Hoạt động \(activeDays)/\(days.count) ngày")
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                    Spacer()
                    HStack(spacing: 4) {
                        Text("Ít")
                            .font(.caption2)
                            .foregroundStyle(palette.textMuted)
                        ForEach(0..<palette.heatmap.count, id: \.self) { idx in
                            RoundedRectangle(cornerRadius: 2.5)
                                .fill(palette.heatmap[idx])
                                .frame(width: 11, height: 11)
                        }
                        Text("Nhiều")
                            .font(.caption2)
                            .foregroundStyle(palette.textMuted)
                    }
                }
                .padding(.top, 4)
            }
        }
    }

    @ViewBuilder
    private func heatmapRow(_ items: [DailyStat], palette: KotoPalette) -> some View {
        HStack(spacing: 4) {
            ForEach(items, id: \.date) { day in
                RoundedRectangle(cornerRadius: 4)
                    .fill(palette.heatmapColor(count: day.count))
                    .frame(maxWidth: .infinity)
                    .frame(height: 18)
                    .accessibilityLabel("\(day.date): \(day.count) lượt ôn")
            }
            if items.count < 15 {
                ForEach(0..<(15 - items.count), id: \.self) { _ in
                    Color.clear
                        .frame(maxWidth: .infinity)
                        .frame(height: 18)
                }
            }
        }
    }
}

/// Grouped Lesson Picker (`Tất cả bài học`, `Từ của tôi`, and lessons grouped by JLPT `N5`..`N1`).
struct LessonPickerSheet: View {
    let lessons: [LessonSummary]
    let customVocabCount: Int32
    let selectedLesson: Int32
    let onSelect: (Int32) -> Void
    let onDismiss: () -> Void

    @State private var searchText: String = ""
    @Environment(\.colorScheme) private var colorScheme

    private let levelOrder = ["N5", "N4", "N3", "N2", "N1"]

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)
        let query = searchText.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()

        NavigationStack {
            List {
                Section {
                    Button {
                        onSelect(-1)
                        onDismiss()
                    } label: {
                        HStack {
                            Text("Tất cả bài học")
                                .fontWeight(selectedLesson == -1 ? .bold : .regular)
                                .foregroundStyle(palette.textPrimary)
                            Spacer()
                            if selectedLesson == -1 {
                                Image(systemName: "checkmark")
                                    .foregroundStyle(palette.primary)
                            }
                        }
                    }

                    if customVocabCount > 0 {
                        Button {
                            onSelect(0)
                            onDismiss()
                        } label: {
                            HStack {
                                VStack(alignment: .leading, spacing: 2) {
                                    Text("Từ của tôi (Đã lưu từ từ điển)")
                                        .fontWeight(selectedLesson == 0 ? .bold : .regular)
                                        .foregroundStyle(palette.textPrimary)
                                    Text("\(customVocabCount) từ")
                                        .font(.caption)
                                        .foregroundStyle(palette.textMuted)
                                }
                                Spacer()
                                if selectedLesson == 0 {
                                    Image(systemName: "checkmark")
                                        .foregroundStyle(palette.primary)
                                }
                            }
                        }
                    }
                }

                ForEach(levelOrder, id: \.self) { level in
                    let group = lessons.filter {
                        $0.lesson > 0 && $0.level.uppercased() == level && (
                            query.isEmpty ||
                            $0.title.lowercased().contains(query) ||
                            "bài \($0.lesson)".contains(query) ||
                            "\($0.lesson)" == query
                        )
                    }
                    if !group.isEmpty {
                        Section("Trình độ \(level) (\(group.count) bài)") {
                            ForEach(group) { summary in
                                Button {
                                    onSelect(summary.lesson)
                                    onDismiss()
                                } label: {
                                    HStack(spacing: 10) {
                                        VStack(alignment: .leading, spacing: 2) {
                                            Text("Bài \(summary.lesson): \(summary.title)")
                                                .font(.subheadline.weight(selectedLesson == summary.lesson ? .bold : .medium))
                                                .foregroundStyle(palette.textPrimary)
                                            Text("\(summary.mastered)/\(summary.total) thuộc · \(summary.due) đến hạn")
                                                .font(.caption)
                                                .foregroundStyle(palette.textMuted)
                                        }
                                        Spacer()
                                        if selectedLesson == summary.lesson {
                                            Image(systemName: "checkmark")
                                                .foregroundStyle(palette.primary)
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            .searchable(text: $searchText, prompt: "Tìm bài học theo tên hoặc số bài...")
            .navigationTitle("Chọn bài học")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { onDismiss() }
                }
            }
        }
    }
}

struct ToastBannerView: View {
    let message: String
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)
        Text(message)
            .font(.footnote.weight(.semibold))
            .foregroundStyle(palette.onPrimary)
            .padding(.horizontal, 16)
            .padding(.vertical, 10)
            .background(palette.primaryHover.opacity(0.95), in: Capsule())
            .shadow(color: Color.black.opacity(0.22), radius: 8, y: 4)
    }
}
