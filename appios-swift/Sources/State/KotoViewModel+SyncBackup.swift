import Foundation

extension KotoViewModel {
    // MARK: - True 2-Way iCloud Drive / Files Folder Sync

    func selectCloudFolder(url: URL) {
        do {
            let name = try cloudSyncManager.saveFolderURL(url)
            cloudSyncFolderName = name
            cloudSyncStatus = "Đã liên kết thư mục \"\(name)\". Bấm \"Đồng bộ ngay\" để gộp 2 chiều."
            showToast("Đã chọn thư mục \(name)")
        } catch {
            cloudSyncStatus = "Không thể lưu thư mục: \(error.localizedDescription)"
        }
    }

    func clearCloudFolder() {
        cloudSyncManager.clearSavedFolder()
        cloudSyncFolderName = nil
        cloudSyncStatus = "Đã hủy liên kết thư mục đồng bộ."
    }

    func performCloudSyncNow() async {
        guard let repo = repository, !isCloudSyncing else { return }
        let trimmedPass = cloudSyncPassphrase.trimmingCharacters(in: .whitespacesAndNewlines)
        let passphraseOpt: String? = trimmedPass.isEmpty ? nil : trimmedPass

        isCloudSyncing = true
        cloudSyncStatus = "Đang đọc và gộp tiến độ 2 chiều..."
        defer { isCloudSyncing = false }

        do {
            let outcome = try await cloudSyncManager.performTwoWaySync(passphrase: passphraseOpt) { existing in
                try await repo.mergeCloudBackupAndExport(existingContent: existing, passphrase: passphraseOpt)
            }
            try await repo.setSetting(key: "cloud_sync_encrypted", value: passphraseOpt == nil ? "0" : "1")
            await refreshAllData()
            await loadFlashcardDeck()
            let fileLabel = CloudFolderSyncManager.targetFilename(forPassphrase: passphraseOpt)
            let remoteNote = outcome.hadRemote ? "gộp với bản có sẵn" : "tạo bản mới"
            cloudSyncStatus = "Đồng bộ xong (\(remoteNote) → \(fileLabel)): +\(outcome.cardsMerged) thẻ, cập nhật \(outcome.cardsUpdated), +\(outcome.logsAdded) lượt học, +\(outcome.grammarMerged) ngữ pháp, +\(outcome.readingMerged) bài đọc."
            showToast("Đồng bộ 2 chiều thành công!")
        } catch {
            cloudSyncStatus = "Đồng bộ thất bại: \(error.localizedDescription)"
        }
    }

    func thirdPartyLicenses() -> String {
        KotoRepository.thirdPartyLicenses()
    }

    func privacyPolicyVi() -> String {
        KotoRepository.privacyPolicyVi()
    }


    // MARK: - Settings, Reminders, Sync, Backup

    func updateSetting(key: String, value: String) async {
        guard let repo = repository else { return }
        do {
            try await repo.setSetting(key: key, value: value)
            self.settings = try await repo.loadSettings()
            await repo.persistWidgetSnapshot(stats: stats, settings: settings)
        } catch {
            showToast("Không thể lưu cài đặt.")
        }
    }

    func updateReminder(enabled: Bool, hour: Int, minute: Int) async {
        guard let repo = repository else { return }
        if enabled {
            let scheduled = await ReminderManager.scheduleDailyReminder(
                hour: hour,
                minute: minute,
                dueCount: Int(stats.dueCount)
            )
            if !scheduled {
                showToast("Hãy bật quyền Thông báo cho KotoJP trong Cài đặt iPhone.")
                try? await repo.setSetting(key: "reminders_enabled", value: "0")
                self.settings = (try? await repo.loadSettings()) ?? settings
                return
            }
            try? await repo.setSetting(key: "reminders_enabled", value: "1")
            try? await repo.setSetting(key: "reminder_hour", value: String(hour))
            try? await repo.setSetting(key: "reminder_minute", value: String(minute))
            self.settings = (try? await repo.loadSettings()) ?? settings
            showToast(String(format: "Đã đặt nhắc học hàng ngày lúc %02d:%02d", hour, minute))
        } else {
            ReminderManager.cancelDailyReminder()
            try? await repo.setSetting(key: "reminders_enabled", value: "0")
            self.settings = (try? await repo.loadSettings()) ?? settings
            showToast("Đã tắt nhắc học hàng ngày")
        }
    }

    func handleLanSyncDeepLink(_ rawUri: String) {
        selectedTab = .stats
        showLanSyncSheet = true
        guard let params = LanSyncClient.parseQrUri(rawUri) else {
            pendingLanSyncParams = nil
            lanSyncStatus = LanSyncError.invalidQrUri.localizedDescription
            return
        }
        pendingLanSyncParams = params
        lanSyncStatus = nil
    }

    func cancelPendingLanSync() {
        pendingLanSyncParams = nil
        lanSyncStatus = nil
    }

    func confirmPendingLanSync() async {
        guard let params = pendingLanSyncParams else { return }
        pendingLanSyncParams = nil
        await syncWithLanParams(params)
    }

    func syncWithLanQrUri(_ rawUri: String) async {
        guard let params = LanSyncClient.parseQrUri(rawUri) else {
            lanSyncStatus = LanSyncError.invalidQrUri.localizedDescription
            return
        }
        await syncWithLanParams(params)
    }

    func syncWithLanParams(_ params: SyncQrParams) async {
        guard let repo = repository else {
            lanSyncStatus = "Ứng dụng đang khởi tạo dữ liệu. Vui lòng thử lại sau giây lát."
            return
        }
        guard !isSyncingLan else { return }

        isSyncingLan = true
        lanSyncStatus = "Đang kết nối an toàn với máy tính \(params.host.isEmpty ? params.ips.first ?? "" : params.host)..."
        defer { isSyncingLan = false }

        do {
            let localJson = try await repo.exportBackupJson()
            let mergedJson = try await LanSyncClient.syncWithHost(params: params, localBackupJson: localJson)
            let result = try await repo.importBackupJson(jsonStr: mergedJson)
            await refreshAllData()
            await loadFlashcardDeck()
            lanSyncStatus = "Đồng bộ thành công! Đã gộp \(result.cardsMerged) thẻ, cập nhật \(result.cardsUpdated) thẻ và \(result.logsAdded) lượt học."
            showToast("Đồng bộ với máy tính thành công!")
        } catch {
            lanSyncStatus = error.localizedDescription
        }
    }

    func prepareBackupDocument() async -> KotoBackupDocument? {
        guard let repo = repository else { return nil }
        do {
            let json = try await repo.exportBackupJson()
            return KotoBackupDocument(jsonText: json)
        } catch {
            showToast("Không thể tạo bản sao lưu.")
            return nil
        }
    }

    func restoreBackup(from url: URL) async {
        guard let repo = repository else { return }
        let maxBytes = CloudFolderSyncManager.maxBackupBytes
        let accessed = url.startAccessingSecurityScopedResource()
        defer {
            if accessed { url.stopAccessingSecurityScopedResource() }
        }
        do {
            let data = try await Task.detached(priority: .userInitiated) { () throws -> Data in
                let values = try url.resourceValues(forKeys: [.fileSizeKey])
                if let size = values.fileSize, size > maxBytes {
                    throw CloudFolderSyncError.ioFailure("Tệp sao lưu vượt quá giới hạn an toàn (32 MB).")
                }
                let raw = try Data(contentsOf: url)
                guard raw.count <= maxBytes else {
                    throw CloudFolderSyncError.ioFailure("Tệp sao lưu vượt quá giới hạn an toàn (32 MB).")
                }
                return raw
            }.value
            guard let jsonStr = String(data: data, encoding: .utf8) else {
                showToast("Tệp sao lưu không hợp lệ.")
                return
            }
            let res = try await repo.importBackupJson(jsonStr: jsonStr)
            await refreshAllData()
            await loadFlashcardDeck()
            showToast("Khôi phục xong: gộp \(res.cardsMerged) thẻ, \(res.logsAdded) lượt học")
        } catch {
            showToast("Lỗi khôi phục sao lưu: \(error.localizedDescription)")
        }
    }

    func prepareAnkiDocument(jlptLevel: String = "", lessonFilter: Int32 = -1) async -> AnkiTsvDocument? {
        guard let repo = repository else { return nil }
        do {
            let tsv = try await repo.exportAnkiTsv(jlptLevel: jlptLevel, lessonFilter: lessonFilter)
            return AnkiTsvDocument(tsvText: tsv)
        } catch {
            showToast("Không thể xuất tệp Anki.")
            return nil
        }
    }

    func importAnkiTsv(from url: URL) async {
        guard let repo = repository else { return }
        let maxBytes = 16 * 1024 * 1024
        let accessed = url.startAccessingSecurityScopedResource()
        defer {
            if accessed { url.stopAccessingSecurityScopedResource() }
        }
        do {
            let text = try await Task.detached(priority: .userInitiated) { () throws -> String in
                let raw = try Data(contentsOf: url)
                guard raw.count <= maxBytes, let s = String(data: raw, encoding: .utf8) else {
                    throw CloudFolderSyncError.ioFailure("Tệp Anki TSV không hợp lệ hoặc vượt quá 16 MB.")
                }
                return s
            }.value
            let res = try await repo.importAnkiTsv(tsvContent: text)
            await refreshAllData()
            showToast("Đã nhập \(res.cardsUpdated)/\(res.cardsMerged) từ Anki vào Từ của tôi!")
        } catch {
            showToast("Lỗi nhập tệp Anki: \(error.localizedDescription)")
        }
    }
}
