import Foundation

enum CloudFolderSyncError: LocalizedError {
    case noFolderSelected
    case bookmarkInvalid
    case securityScopeDenied
    case ioFailure(String)

    var errorDescription: String? {
        switch self {
        case .noFolderSelected:
            return "Chưa chọn thư mục iCloud Drive / Tệp để đồng bộ."
        case .bookmarkInvalid:
            return "Liên kết thư mục đã hết hạn. Vui lòng chọn lại thư mục."
        case .securityScopeDenied:
            return "Không có quyền truy cập thư mục đã chọn."
        case .ioFailure(let msg):
            return "Lỗi đọc/ghi tệp đồng bộ: \(msg)"
        }
    }
}

/// Manages an iOS security-scoped folder bookmark (iCloud Drive / Files app) and performs
/// atomic 2-way read-merge-write sync using `NSFileCoordinator`.
final class CloudFolderSyncManager {
    static let plainBackupFilename = "kotojp-auto-backup.kotojp"
    static let encryptedBackupFilename = "kotojp-auto-backup.kotojp.enc"
    static let maxBackupBytes = 32 * 1024 * 1024
    static let encryptedMagicPrefixes = ["KOTOENC1:", "KOTOENC2:"]
    private static let bookmarkDefaultsKey = "kotojp.cloudSync.folderBookmark"
    private static let folderNameDefaultsKey = "kotojp.cloudSync.folderName"

    static func isEncryptedBackupPayload(_ content: String) -> Bool {
        let trimmed = content.trimmingCharacters(in: .whitespacesAndNewlines)
        return encryptedMagicPrefixes.contains { trimmed.hasPrefix($0) }
    }

    private let defaults: UserDefaults

    init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
    }

    var savedFolderName: String? {
        defaults.string(forKey: Self.folderNameDefaultsKey)
    }

    var hasSavedFolder: Bool {
        defaults.data(forKey: Self.bookmarkDefaultsKey) != nil
    }

    /// Saves a security-scoped folder URL chosen via SwiftUI `.fileImporter(allowedContentTypes: [.folder])`.
    /// Note: iOS uses empty bookmark options (`[]`), unlike macOS `.withSecurityScope`.
    func saveFolderURL(_ url: URL) throws -> String {
        let accessed = url.startAccessingSecurityScopedResource()
        defer {
            if accessed { url.stopAccessingSecurityScopedResource() }
        }
        let bookmark = try url.bookmarkData(
            options: [],
            includingResourceValuesForKeys: nil,
            relativeTo: nil
        )
        let displayName = url.lastPathComponent.isEmpty ? "iCloud Drive" : url.lastPathComponent
        defaults.set(bookmark, forKey: Self.bookmarkDefaultsKey)
        defaults.set(displayName, forKey: Self.folderNameDefaultsKey)
        return displayName
    }

    func clearSavedFolder() {
        defaults.removeObject(forKey: Self.bookmarkDefaultsKey)
        defaults.removeObject(forKey: Self.folderNameDefaultsKey)
    }

    func resolveFolderURL() throws -> URL {
        guard let bookmark = defaults.data(forKey: Self.bookmarkDefaultsKey) else {
            throw CloudFolderSyncError.noFolderSelected
        }
        var isStale = false
        let url = try URL(
            resolvingBookmarkData: bookmark,
            options: [],
            relativeTo: nil,
            bookmarkDataIsStale: &isStale
        )
        if isStale {
            guard url.startAccessingSecurityScopedResource() else {
                throw CloudFolderSyncError.securityScopeDenied
            }
            defer {
                url.stopAccessingSecurityScopedResource()
            }
            let refreshed = try url.bookmarkData(
                options: [],
                includingResourceValuesForKeys: nil,
                relativeTo: nil
            )
            defaults.set(refreshed, forKey: Self.bookmarkDefaultsKey)
        }
        return url
    }

    /// Selects which existing remote file to read (encrypted takes priority when present).
    static func targetFilename(forPassphrase passphrase: String?) -> String {
        let trimmed = passphrase?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        return trimmed.isEmpty ? plainBackupFilename : encryptedBackupFilename
    }

    /// Performs true 2-way sync:
    /// 1. Reads existing `.kotojp.enc` or `.kotojp` from the folder off `@MainActor` (coordinated, <= 32 MB).
    /// 2. Calls `merge` closure (which invokes `KotoJpCore.mergeCloudBackupAndExport`).
    /// 3. Atomically writes the merged payload back via a `.tmp` file + move/replace off `@MainActor`,
    ///    and coordinates deletion of plaintext backup when encryption is enabled.
    func performTwoWaySync(
        passphrase: String?,
        merge: (String?) async throws -> CloudSyncOutcome
    ) async throws -> CloudSyncOutcome {
        let folderURL = try resolveFolderURL()
        guard folderURL.startAccessingSecurityScopedResource() else {
            throw CloudFolderSyncError.securityScopeDenied
        }
        defer { folderURL.stopAccessingSecurityScopedResource() }

        let existingContent = try await Task.detached(priority: .userInitiated) {
            try Self.readExistingBackup(in: folderURL)
        }.value

        let trimmedPass = passphrase?.trimmingCharacters(in: .whitespacesAndNewlines) ?? ""
        if let existing = existingContent,
           Self.isEncryptedBackupPayload(existing),
           trimmedPass.isEmpty {
            throw CloudFolderSyncError.ioFailure("Bản sao lưu trên thư mục đang được mã hóa. Vui lòng nhập mật khẩu để đồng bộ.")
        }

        let outcome = try await merge(existingContent)
        let destName = Self.targetFilename(forPassphrase: passphrase)
        let destURL = folderURL.appendingPathComponent(destName)
        let mergedContent = outcome.mergedContent
        let plainURL = folderURL.appendingPathComponent(Self.plainBackupFilename)
        let shouldDeletePlaintext = (destName == Self.encryptedBackupFilename)

        try await Task.detached(priority: .userInitiated) {
            try Self.writeAtomically(content: mergedContent, to: destURL)
            if shouldDeletePlaintext {
                Self.deleteFileCoordinatedIfExists(at: plainURL)
            }
        }.value

        return outcome
    }

    static func readExistingBackup(in folderURL: URL) throws -> String? {
        let fm = FileManager.default
        let encURL = folderURL.appendingPathComponent(encryptedBackupFilename)
        let plainURL = folderURL.appendingPathComponent(plainBackupFilename)
        let encPlaceholder = folderURL.appendingPathComponent(".\(encryptedBackupFilename).icloud")
        let plainPlaceholder = folderURL.appendingPathComponent(".\(plainBackupFilename).icloud")

        let sourceURL: URL
        if fm.fileExists(atPath: encURL.path) {
            sourceURL = encURL
        } else if fm.fileExists(atPath: encPlaceholder.path) {
            try? fm.startDownloadingUbiquitousItem(at: encURL)
            throw CloudFolderSyncError.ioFailure("Bản sao lưu mã hóa trên iCloud chưa tải về thiết bị. Vui lòng đợi vài giây rồi thử lại.")
        } else if fm.fileExists(atPath: plainURL.path) {
            sourceURL = plainURL
        } else if fm.fileExists(atPath: plainPlaceholder.path) {
            try? fm.startDownloadingUbiquitousItem(at: plainURL)
            throw CloudFolderSyncError.ioFailure("Bản sao lưu trên iCloud chưa tải về thiết bị. Vui lòng đợi vài giây rồi thử lại.")
        } else {
            return nil
        }

        var coordinatorError: NSError?
        var readResult: Result<String?, Error> = .success(nil)
        let coordinator = NSFileCoordinator(filePresenter: nil)
        coordinator.coordinate(readingItemAt: sourceURL, options: [], error: &coordinatorError) { url in
            do {
                let resourceValues = try url.resourceValues(forKeys: [.fileSizeKey])
                if let fileSize = resourceValues.fileSize, fileSize > maxBackupBytes {
                    readResult = .failure(CloudFolderSyncError.ioFailure("Tệp sao lưu vượt quá giới hạn an toàn (32 MB)."))
                    return
                }
                let data = try Data(contentsOf: url)
                guard data.count <= maxBackupBytes else {
                    readResult = .failure(CloudFolderSyncError.ioFailure("Tệp sao lưu vượt quá giới hạn an toàn (32 MB)."))
                    return
                }
                guard let text = String(data: data, encoding: .utf8) else {
                    readResult = .failure(CloudFolderSyncError.ioFailure("Tệp sao lưu không phải UTF-8 hợp lệ."))
                    return
                }
                readResult = .success(text)
            } catch {
                readResult = .failure(error)
            }
        }
        if let coordinatorError {
            throw CloudFolderSyncError.ioFailure(coordinatorError.localizedDescription)
        }
        return try readResult.get()
    }

    static func writeAtomically(content: String, to destinationURL: URL) throws {
        let data = Data(content.utf8)
        var coordinatorError: NSError?
        var writeResult: Result<Void, Error> = .success(())
        let coordinator = NSFileCoordinator(filePresenter: nil)
        coordinator.coordinate(writingItemAt: destinationURL, options: .forReplacing, error: &coordinatorError) { targetURL in
            let fm = FileManager.default
            let tmpURL = targetURL.deletingLastPathComponent()
                .appendingPathComponent(".\(targetURL.lastPathComponent).tmp-\(UUID().uuidString)")
            do {
                try data.write(to: tmpURL, options: .atomic)
                if fm.fileExists(atPath: targetURL.path) {
                    _ = try fm.replaceItemAt(targetURL, withItemAt: tmpURL)
                } else {
                    try fm.moveItem(at: tmpURL, to: targetURL)
                }
            } catch {
                try? fm.removeItem(at: tmpURL)
                writeResult = .failure(error)
            }
        }
        if let coordinatorError {
            throw CloudFolderSyncError.ioFailure(coordinatorError.localizedDescription)
        }
        try writeResult.get()
    }

    static func deleteFileCoordinatedIfExists(at fileURL: URL) {
        let fm = FileManager.default
        guard fm.fileExists(atPath: fileURL.path) else { return }
        var coordinatorError: NSError?
        let coordinator = NSFileCoordinator(filePresenter: nil)
        coordinator.coordinate(writingItemAt: fileURL, options: .forDeleting, error: &coordinatorError) { targetURL in
            if fm.fileExists(atPath: targetURL.path) {
                try? fm.removeItem(at: targetURL)
            }
        }
    }
}
