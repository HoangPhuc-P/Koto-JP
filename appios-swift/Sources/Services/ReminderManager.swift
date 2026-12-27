import Foundation
import UserNotifications

/// Daily study reminder scheduler backed by `UNUserNotificationCenter`.
enum ReminderManager {
    private static let dailyReminderIdentifier = "vn.kotojp.daily.reminder"

    static func scheduleDailyReminder(hour: Int, minute: Int, dueCount: Int) async -> Bool {
        let center = UNUserNotificationCenter.current()
        let granted: Bool
        do {
            granted = try await center.requestAuthorization(options: [.alert, .sound, .badge])
        } catch {
            return false
        }
        guard granted else { return false }

        center.removePendingNotificationRequests(withIdentifiers: [dailyReminderIdentifier])

        let content = UNMutableNotificationContent()
        content.title = "Đến giờ ôn tiếng Nhật cùng KotoJP"
        if dueCount > 0 {
            content.body = "Bạn có \(dueCount) thẻ đang chờ ôn tập. Chỉ 5 phút mỗi ngày để giữ vững chuỗi học!"
        } else {
            content.body = "Dành 5 phút học từ mới hôm nay để duy trì thói quen tiếng Nhật nhé!"
        }
        content.sound = .default

        var components = DateComponents()
        components.hour = max(0, min(23, hour))
        components.minute = max(0, min(59, minute))

        let trigger = UNCalendarNotificationTrigger(dateMatching: components, repeats: true)
        let request = UNNotificationRequest(
            identifier: dailyReminderIdentifier,
            content: content,
            trigger: trigger
        )
        do {
            try await center.add(request)
            return true
        } catch {
            return false
        }
    }

    static func cancelDailyReminder() {
        UNUserNotificationCenter.current()
            .removePendingNotificationRequests(withIdentifiers: [dailyReminderIdentifier])
    }
}
