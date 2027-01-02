import SwiftUI
import UniformTypeIdentifiers

struct SettingsSyncView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme
    @Environment(\.dismiss) private var dismiss

    @State private var backupExportDoc: KotoBackupDocument?
    @State private var showBackupExporter = false
    @State private var showBackupImporter = false

    @State private var ankiExportDoc: AnkiTsvDocument?
    @State private var showAnkiExporter = false
    @State private var showAnkiImporter = false
    @State private var showCloudFolderPicker = false
    @State private var showAboutLicensesSheet = false

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            ScrollView {
                VStack(spacing: 16) {
                    updateCard(palette: palette)
                    syncAndBackupCard(palette: palette)
                    friendlySettingsCard(palette: palette)
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 12)
            }
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Cài đặt & Đồng bộ")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Xong") { dismiss() }
                }
            }
            .fileExporter(
                isPresented: $showBackupExporter,
                document: backupExportDoc,
                contentType: .kotojpBackup,
                defaultFilename: "kotojp-backup-\(Self.dateSlug())"
            ) { result in
                switch result {
                case .success:
                    vm.showToast("Đã lưu tệp sao lưu thành công!")
                case .failure(let err):
                    vm.showToast("Không thể lưu tệp sao lưu: \(err.localizedDescription)")
                }
            }
            .fileImporter(
                isPresented: $showBackupImporter,
                allowedContentTypes: [.kotojpBackup, .json],
                allowsMultipleSelection: false
            ) { result in
                switch result {
                case .success(let urls):
                    if let url = urls.first {
                        Task { await vm.restoreBackup(from: url) }
                    }
                case .failure(let err):
                    vm.showToast("Không thể mở tệp sao lưu: \(err.localizedDescription)")
                }
            }
            .fileExporter(
                isPresented: $showAnkiExporter,
                document: ankiExportDoc,
                contentType: .tabSeparatedText,
                defaultFilename: "kotojp-anki-\(Self.dateSlug())"
            ) { result in
                switch result {
                case .success:
                    vm.showToast("Đã xuất bộ thẻ Anki thành công!")
                case .failure(let err):
                    vm.showToast("Không thể xuất tệp Anki: \(err.localizedDescription)")
                }
            }
            .fileImporter(
                isPresented: $showAnkiImporter,
                allowedContentTypes: [.tabSeparatedText, .plainText],
                allowsMultipleSelection: false
            ) { result in
                switch result {
                case .success(let urls):
                    if let url = urls.first {
                        Task { await vm.importAnkiTsv(from: url) }
                    }
                case .failure(let err):
                    vm.showToast("Không thể mở tệp Anki: \(err.localizedDescription)")
                }
            }
            .fileImporter(
                isPresented: $showCloudFolderPicker,
                allowedContentTypes: [.folder],
                allowsMultipleSelection: false
            ) { result in
                switch result {
                case .success(let urls):
                    if let url = urls.first {
                        vm.selectCloudFolder(url: url)
                    }
                case .failure(let err):
                    vm.showToast("Không thể chọn thư mục: \(err.localizedDescription)")
                }
            }
            .sheet(isPresented: $vm.showLanSyncSheet) {
                LanSyncSheet(
                    isSyncing: vm.isSyncingLan,
                    statusMessage: vm.lanSyncStatus,
                    pendingConfirmation: vm.pendingLanSyncParams,
                    onConfirmPending: {
                        Task { await vm.confirmPendingLanSync() }
                    },
                    onCancelPending: {
                        vm.cancelPendingLanSync()
                    },
                    onScannedUri: { uri in
                        Task { await vm.syncWithLanQrUri(uri) }
                    },
                    onDismiss: {
                        vm.showLanSyncSheet = false
                        vm.cancelPendingLanSync()
                    }
                )
            }
            .sheet(isPresented: $showAboutLicensesSheet) {
                AboutLicensesSheetView(
                    licensesText: vm.thirdPartyLicenses(),
                    privacyText: vm.privacyPolicyVi()
                )
            }
        }
    }

    // MARK: - Signed Ed25519 iOS Update Card

    @ViewBuilder
    private func updateCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text("Cập nhật ứng dụng")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Text("v\(GithubAppUpdater.currentVersion)")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(palette.textMuted)
            }

            switch vm.updateState {
            case .idle:
                Text("Kiểm tra bản phát hành mới có chữ ký số Ed25519 từ GitHub.")
                    .font(.caption)
                    .foregroundStyle(palette.textMuted)
            case .checking:
                HStack(spacing: 8) {
                    ProgressView()
                    Text("Đang kiểm tra phiên bản mới...")
                        .font(.caption)
                        .foregroundStyle(palette.textSecondary)
                }
            case .upToDate(let v):
                Label("Bạn đang dùng phiên bản mới nhất (v\(v)).", systemImage: "checkmark.circle.fill")
                    .font(.caption.weight(.medium))
                    .foregroundStyle(palette.good.color)
            case .error(let msg):
                Label(msg, systemImage: "exclamationmark.triangle.fill")
                    .font(.caption)
                    .foregroundStyle(palette.again.color)
            case .available(let info):
                VStack(alignment: .leading, spacing: 8) {
                    Label("Đã có KotoJP v\(info.versionName)!", systemImage: "arrow.down.circle.fill")
                        .font(.subheadline.weight(.bold))
                        .foregroundStyle(palette.primary)
                    if !info.releaseNotes.isEmpty {
                        Text(info.releaseNotes.prefix(320))
                            .font(.caption)
                            .foregroundStyle(palette.textSecondary)
                    }
                    HStack(spacing: 8) {
                        if let alt = info.altStoreUrl {
                            Link("AltStore", destination: alt)
                                .font(.caption.weight(.semibold))
                                .buttonStyle(.borderedProminent)
                                .tint(palette.primaryButton)
                        }
                        if let side = info.sideStoreUrl {
                            Link("SideStore", destination: side)
                                .font(.caption.weight(.semibold))
                                .buttonStyle(.bordered)
                        }
                        if let rel = info.releaseUrl {
                            Link("GitHub", destination: rel)
                                .font(.caption.weight(.semibold))
                                .buttonStyle(.bordered)
                        }
                    }
                }
            }

            Button {
                Task { await vm.checkForIosUpdate(passive: false) }
            } label: {
                Label("Kiểm tra cập nhật", systemImage: "arrow.clockwise")
                    .font(.caption.weight(.semibold))
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 8)
            }
            .buttonStyle(.bordered)
        }
        .kotoCard(palette)
    }

    // MARK: - Wi-Fi Sync & iCloud Drive Backup / Anki Import & Export

    @ViewBuilder
    private func syncAndBackupCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Đồng bộ & Sao lưu")
                .font(.headline)
                .foregroundStyle(palette.textPrimary)

            Button {
                vm.lanSyncStatus = nil
                vm.showLanSyncSheet = true
            } label: {
                HStack(spacing: 12) {
                    Image(systemName: "qrcode.viewfinder")
                        .font(.title3)
                        .foregroundStyle(palette.onPrimary)
                        .frame(width: 36, height: 36)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 10))
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Đồng bộ với máy tính qua Wi-Fi")
                            .font(.subheadline.weight(.semibold))
                            .foregroundStyle(palette.textPrimary)
                        Text("Quét mã QR trên KotoJP PC để gộp tiến độ học hai chiều")
                            .font(.caption)
                            .foregroundStyle(palette.textMuted)
                    }
                    Spacer()
                    Image(systemName: "chevron.right")
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
            }
            .buttonStyle(.plain)

            Divider()

            HStack(spacing: 10) {
                Button {
                    Task {
                        if let doc = await vm.prepareBackupDocument() {
                            backupExportDoc = doc
                            showBackupExporter = true
                        }
                    }
                } label: {
                    Label("Sao lưu", systemImage: "icloud.and.arrow.up")
                        .font(.caption.weight(.semibold))
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 10)
                }
                .buttonStyle(.bordered)

                Button {
                    showBackupImporter = true
                } label: {
                    Label("Khôi phục", systemImage: "icloud.and.arrow.down")
                        .font(.caption.weight(.semibold))
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 10)
                }
                .buttonStyle(.bordered)
            }

            HStack(spacing: 10) {
                Button {
                    Task {
                        let level = TargetJlptOption(rawValue: vm.settings.targetJlptLevel.uppercased())?.coreLevelFilter ?? ""
                        if let doc = await vm.prepareAnkiDocument(jlptLevel: level, lessonFilter: -1) {
                            ankiExportDoc = doc
                            showAnkiExporter = true
                        }
                    }
                } label: {
                    Label("Xuất Anki", systemImage: "square.and.arrow.up")
                        .font(.caption.weight(.semibold))
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 10)
                }
                .buttonStyle(.bordered)

                Button {
                    showAnkiImporter = true
                } label: {
                    Label("Nhập Anki", systemImage: "square.and.arrow.down")
                        .font(.caption.weight(.semibold))
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 10)
                }
                .buttonStyle(.bordered)
            }

            Divider()

            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    Label("Đồng bộ 2 chiều iCloud Drive / Tệp", systemImage: "folder.badge.gearshape")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(palette.textPrimary)
                    Spacer()
                    if vm.cloudSyncFolderName != nil {
                        Button("Bỏ liên kết") {
                            vm.clearCloudFolder()
                        }
                        .font(.caption)
                        .foregroundStyle(palette.again.color)
                    }
                }

                Text(vm.cloudSyncFolderName.map { "Thư mục đã chọn: \($0)" } ?? "Chọn một thư mục trên iCloud Drive hoặc Tệp để tự động gộp 2 chiều (.kotojp / .kotojp.enc).")
                    .font(.caption)
                    .foregroundStyle(palette.textMuted)

                SecureField("Mật khẩu mã hóa (tùy chọn)", text: $vm.cloudSyncPassphrase)
                    .textFieldStyle(.roundedBorder)
                    .font(.caption)

                HStack(spacing: 8) {
                    Button {
                        showCloudFolderPicker = true
                    } label: {
                        Label(vm.cloudSyncFolderName == nil ? "Chọn thư mục" : "Đổi thư mục", systemImage: "folder")
                            .font(.caption.weight(.semibold))
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 8)
                    }
                    .buttonStyle(.bordered)

                    Button {
                        Task { await vm.performCloudSyncNow() }
                    } label: {
                        Label(vm.isCloudSyncing ? "Đang đồng bộ..." : "Đồng bộ ngay", systemImage: "arrow.triangle.2.circlepath")
                            .font(.caption.weight(.semibold))
                            .frame(maxWidth: .infinity)
                            .padding(.vertical, 8)
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(palette.primaryButton)
                    .disabled(vm.cloudSyncFolderName == nil || vm.isCloudSyncing)
                }

                if let status = vm.cloudSyncStatus {
                    Text(status)
                        .font(.caption2)
                        .foregroundStyle(palette.textSecondary)
                }
            }
        }
        .kotoCard(palette)
    }

    // MARK: - Friendly Vietnamese Settings

    @ViewBuilder
    private func friendlySettingsCard(palette: KotoPalette) -> some View {
        let reminderDateBinding = Binding<Date>(
            get: {
                var comps = DateComponents()
                comps.hour = vm.settings.reminderHour
                comps.minute = vm.settings.reminderMinute
                return Calendar.current.date(from: comps) ?? Date()
            },
            set: { newDate in
                let comps = Calendar.current.dateComponents([.hour, .minute], from: newDate)
                let h = comps.hour ?? 20
                let m = comps.minute ?? 0
                Task { await vm.updateReminder(enabled: true, hour: h, minute: m) }
            }
        )

        VStack(alignment: .leading, spacing: 14) {
            Text("Cài đặt học tập")
                .font(.headline)
                .foregroundStyle(palette.textPrimary)

            HStack {
                Text("Trình độ mục tiêu")
                    .font(.subheadline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Picker("Trình độ mục tiêu", selection: Binding(
                    get: { TargetJlptOption(rawValue: vm.settings.targetJlptLevel.uppercased()) ?? .n5 },
                    set: { opt in
                        Task { await vm.updateSetting(key: "target_jlpt_level", value: opt.rawValue) }
                    }
                )) {
                    ForEach(TargetJlptOption.allCases) { opt in
                        Text(opt.shortLabel).tag(opt)
                    }
                }
                .pickerStyle(.menu)
            }

            Divider()

            HStack {
                Text("Mục tiêu mỗi ngày")
                    .font(.subheadline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Picker("Mục tiêu", selection: Binding(
                    get: { vm.settings.dailyGoal },
                    set: { val in
                        Task { await vm.updateSetting(key: "daily_goal", value: String(val)) }
                    }
                )) {
                    ForEach([10, 20, 30, 50], id: \.self) { g in
                        Text("\(g) thẻ").tag(g)
                    }
                }
                .pickerStyle(.menu)
            }

            Divider()

            HStack {
                Text("Giao diện")
                    .font(.subheadline)
                    .foregroundStyle(palette.textPrimary)
                Spacer()
                Picker("Giao diện", selection: Binding(
                    get: { vm.settings.themeMode },
                    set: { mode in
                        Task { await vm.updateSetting(key: "theme_mode", value: mode.rawValue) }
                    }
                )) {
                    ForEach(AppThemeMode.allCases) { m in
                        Text(m.label).tag(m)
                    }
                }
                .pickerStyle(.menu)
            }

            Divider()

            Toggle("Hiển thị phiên âm Romaji", isOn: Binding(
                get: { vm.settings.showRomaji },
                set: { val in
                    Task { await vm.updateSetting(key: "show_romaji", value: val ? "1" : "0") }
                }
            ))
            .font(.subheadline)

            Toggle("Tự động đọc khi lật thẻ", isOn: Binding(
                get: { vm.settings.autoSpeakOnFlip },
                set: { val in
                    Task { await vm.updateSetting(key: "auto_speak_on_flip", value: val ? "1" : "0") }
                }
            ))
            .font(.subheadline)

            Divider()

            Toggle("Nhắc học mỗi ngày", isOn: Binding(
                get: { vm.settings.remindersEnabled },
                set: { enabled in
                    Task {
                        await vm.updateReminder(
                            enabled: enabled,
                            hour: vm.settings.reminderHour,
                            minute: vm.settings.reminderMinute
                        )
                    }
                }
            ))
            .font(.subheadline)

            if vm.settings.remindersEnabled {
                DatePicker(
                    "Giờ nhắc học",
                    selection: reminderDateBinding,
                    displayedComponents: .hourAndMinute
                )
                .font(.subheadline)
            }

            Divider()

            DisclosureGroup(
                "Cài đặt SRS nâng cao",
                isExpanded: Binding(
                    get: { vm.settings.advancedSrsExpanded },
                    set: { val in
                        Task { await vm.updateSetting(key: "advanced_srs_expanded", value: val ? "1" : "0") }
                    }
                )
            ) {
                VStack(alignment: .leading, spacing: 10) {
                    HStack {
                        Text("Từ mới tối đa mỗi ngày")
                            .font(.subheadline)
                            .foregroundStyle(palette.textPrimary)
                        Spacer()
                        Picker("Từ mới", selection: Binding(
                            get: { vm.settings.newCardsPerDay },
                            set: { val in
                                Task { await vm.updateSetting(key: "new_cards_per_day", value: String(val)) }
                            }
                        )) {
                            ForEach([5, 10, 20, 30], id: \.self) { n in
                                Text("\(n) từ").tag(n)
                            }
                        }
                        .pickerStyle(.menu)
                    }

                    HStack {
                        Text("Nhịp nhắc lại thông minh")
                            .font(.subheadline)
                            .foregroundStyle(palette.textPrimary)
                        Spacer()
                        Picker("Nhịp nhắc lại", selection: Binding<Double>(
                            get: {
                                if vm.settings.fsrsRetention <= 0.87 { return 0.85 }
                                if vm.settings.fsrsRetention >= 0.93 { return 0.94 }
                                return 0.90
                            },
                            set: { (val: Double) in
                                Task { await vm.updateSetting(key: "fsrs_retention", value: String(format: "%.2f", val)) }
                            }
                        )) {
                            Text("Thư giãn (85%)").tag(0.85)
                            Text("Cân bằng (90%)").tag(0.90)
                            Text("Chắc chắn (94%)").tag(0.94)
                        }
                        .pickerStyle(.menu)
                    }
                }
                .padding(.top, 8)
            }
            .font(.subheadline.weight(.semibold))

            Divider()

            Button {
                showAboutLicensesSheet = true
            } label: {
                HStack {
                    Label("Giới thiệu, Giấy phép & Quyền riêng tư", systemImage: "info.circle")
                        .font(.subheadline.weight(.medium))
                        .foregroundStyle(palette.textPrimary)
                    Spacer()
                    Image(systemName: "chevron.right")
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
            }
            .buttonStyle(.plain)

            Divider()

            HStack {
                Text("Phiên bản ứng dụng")
                    .font(.caption)
                    .foregroundStyle(palette.textMuted)
                Spacer()
                Text("KotoJP \(GithubAppUpdater.currentVersion) · Học ngoại tuyến 100%")
                    .font(.caption.weight(.medium))
                    .foregroundStyle(palette.textMuted)
            }
        }
        .kotoCard(palette)
    }

    private static func dateSlug() -> String {
        let f = DateFormatter()
        f.dateFormat = "yyyyMMdd"
        return f.string(from: Date())
    }
}

private struct AboutLicensesSheetView: View {
    let licensesText: String
    let privacyText: String

    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme
    @State private var tab = 0

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 0) {
                Picker("Thông tin", selection: $tab) {
                    Text("Quyền riêng tư").tag(0)
                    Text("Giấy phép bên thứ 3").tag(1)
                }
                .pickerStyle(.segmented)
                .padding(14)
                .background(palette.surface)

                Divider()

                ScrollView {
                    Text(tab == 0 ? privacyText : licensesText)
                        .font(.footnote)
                        .foregroundStyle(palette.textSecondary)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(16)
                        .textSelection(.enabled)
                }
                .background(palette.background)
            }
            .navigationTitle("Giới thiệu & Pháp lý")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
        }
    }
}
