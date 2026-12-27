import SwiftUI
import UIKit
import WidgetKit

private struct KotoWidgetSnapshot: Codable {
    let dueCount: Int
    let reviewedToday: Int
    let dailyGoal: Int
    let streakDays: Int
    let masteredCount: Int
    let targetLevel: String
    let updatedAtEpoch: TimeInterval

    static let placeholder = KotoWidgetSnapshot(
        dueCount: 12,
        reviewedToday: 8,
        dailyGoal: 20,
        streakDays: 5,
        masteredCount: 140,
        targetLevel: "N5",
        updatedAtEpoch: Date().timeIntervalSince1970
    )

    static func loadFromSharedStore() -> KotoWidgetSnapshot {
        let appGroup = "group.vn.kotojp.shared"
        let fileName = "widget_snapshot.json"

        if let containerURL = FileManager.default.containerURL(forSecurityApplicationGroupIdentifier: appGroup) {
            let fileURL = containerURL.appendingPathComponent(fileName)
            if let data = try? Data(contentsOf: fileURL),
               let decoded = try? JSONDecoder().decode(KotoWidgetSnapshot.self, from: data) {
                return decoded
            }
        }

        if let defaults = UserDefaults(suiteName: appGroup),
           let data = defaults.data(forKey: fileName),
           let decoded = try? JSONDecoder().decode(KotoWidgetSnapshot.self, from: data) {
            return decoded
        }

        return KotoWidgetSnapshot(
            dueCount: 0,
            reviewedToday: 0,
            dailyGoal: 20,
            streakDays: 0,
            masteredCount: 0,
            targetLevel: "N5",
            updatedAtEpoch: Date().timeIntervalSince1970
        )
    }
}

private struct KotoTimelineEntry: TimelineEntry {
    let date: Date
    let snapshot: KotoWidgetSnapshot
}

private struct KotoWidgetProvider: TimelineProvider {
    func placeholder(in context: Context) -> KotoTimelineEntry {
        KotoTimelineEntry(date: Date(), snapshot: .placeholder)
    }

    func getSnapshot(in context: Context, completion: @escaping (KotoTimelineEntry) -> Void) {
        let snap = context.isPreview ? .placeholder : KotoWidgetSnapshot.loadFromSharedStore()
        completion(KotoTimelineEntry(date: Date(), snapshot: snap))
    }

    func getTimeline(in context: Context, completion: @escaping (Timeline<KotoTimelineEntry>) -> Void) {
        let now = Date()
        let snap = KotoWidgetSnapshot.loadFromSharedStore()
        let entry = KotoTimelineEntry(date: now, snapshot: snap)
        let nextRefresh = Calendar.current.date(byAdding: .minute, value: 30, to: now) ?? now.addingTimeInterval(1800)
        completion(Timeline(entries: [entry], policy: .after(nextRefresh)))
    }
}

private struct KotoWidgetEntryView: View {
    let entry: KotoTimelineEntry
    @Environment(\.widgetFamily) private var family

    private var primaryColor: Color { Color(red: 0.263, green: 0.220, blue: 0.792) } // #4338CA

    var body: some View {
        let s = entry.snapshot
        let goal = max(1, s.dailyGoal)
        let progress = min(1.0, Double(s.reviewedToday) / Double(goal))

        switch family {
        case .systemMedium:
            HStack(spacing: 14) {
                VStack(alignment: .leading, spacing: 6) {
                    HStack(spacing: 6) {
                        Text("KotoJP")
                            .font(.caption.bold())
                            .foregroundStyle(primaryColor)
                        Text(s.targetLevel)
                            .font(.caption2.bold())
                            .padding(.horizontal, 6)
                            .padding(.vertical, 2)
                            .background(primaryColor.opacity(0.14), in: Capsule())
                    }
                    Text(s.dueCount > 0 ? "\(s.dueCount) thẻ cần ôn" : "Sẵn sàng học mới")
                        .font(.headline.bold())
                        .lineLimit(1)
                    ProgressView(value: progress)
                        .tint(primaryColor)
                    Text("Hôm nay: \(s.reviewedToday)/\(goal) thẻ")
                        .font(.caption2)
                        .foregroundStyle(.secondary)
                }

                Divider()

                VStack(alignment: .leading, spacing: 8) {
                    Label("\(s.streakDays) ngày", systemImage: "flame.fill")
                        .font(.subheadline.bold())
                        .foregroundStyle(.orange)
                    Label("\(s.masteredCount) thuộc", systemImage: "checkmark.seal.fill")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(.green)
                }
                .frame(minWidth: 92, alignment: .leading)
            }
            .padding(14)
            .widgetBackground()

        default:
            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    Text("KotoJP")
                        .font(.caption.bold())
                        .foregroundStyle(primaryColor)
                    Spacer()
                    Label("\(s.streakDays)", systemImage: "flame.fill")
                        .font(.caption2.bold())
                        .foregroundStyle(.orange)
                }
                Spacer(minLength: 2)
                Text("\(s.dueCount)")
                    .font(.system(size: 32, weight: .bold))
                    .foregroundStyle(.primary)
                Text(s.dueCount > 0 ? "thẻ cần ôn" : "học từ mới")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                ProgressView(value: progress)
                    .tint(primaryColor)
                Text("\(s.reviewedToday)/\(goal) hôm nay")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
            }
            .padding(14)
            .widgetBackground()
        }
    }
}

private extension View {
    @ViewBuilder
    func widgetBackground() -> some View {
        if #available(iOSApplicationExtension 17.0, *) {
            self.containerBackground(.fill.tertiary, for: .widget)
        } else {
            self.background(Color(uiColor: .systemBackground))
        }
    }
}

@main
struct KotoJPWidgetBundle: WidgetBundle {
    var body: some Widget {
        KotoJPDailyWidget()
    }
}

struct KotoJPDailyWidget: Widget {
    let kind: String = "KotoJPDailyWidget"

    var body: some WidgetConfiguration {
        StaticConfiguration(kind: kind, provider: KotoWidgetProvider()) { entry in
            KotoWidgetEntryView(entry: entry)
        }
        .configurationDisplayName("Tiến độ KotoJP")
        .description("Theo dõi số thẻ cần ôn, mục tiêu ngày và chuỗi ngày học tiếng Nhật.")
        .supportedFamilies([.systemSmall, .systemMedium])
    }
}
