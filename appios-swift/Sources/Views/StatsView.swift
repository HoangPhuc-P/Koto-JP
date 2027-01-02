import SwiftUI
import UniformTypeIdentifiers

struct StatsView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var backupExportDoc: KotoBackupDocument?
    @State private var showBackupExporter = false
    @State private var showBackupImporter = false

    @State private var ankiExportDoc: AnkiTsvDocument?
    @State private var showAnkiExporter = false
    @State private var showCloudFolderPicker = false
    @State private var showAboutLicensesSheet = false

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
                    syncAndBackupCard(palette: palette)
                    friendlySettingsCard(palette: palette)
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 12)
            }
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Thống kê")
            .refreshable {
                await vm.refreshAllData()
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

    // MARK: - Wi-Fi Sync & iCloud Drive Backup / Anki Export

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
                    Label("Sao lưu iCloud", systemImage: "icloud.and.arrow.up")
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

            Button {
                Task {
                    let level = TargetJlptOption(rawValue: vm.settings.targetJlptLevel.uppercased())?.coreLevelFilter ?? ""
                    if let doc = await vm.prepareAnkiDocument(jlptLevel: level, lessonFilter: -1) {
                        ankiExportDoc = doc
                        showAnkiExporter = true
                    }
                }
            } label: {
                Label("Xuất thẻ học sang Anki (Tệp / iCloud Drive)", systemImage: "square.and.arrow.up")
                    .font(.caption.weight(.semibold))
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 10)
            }
            .buttonStyle(.bordered)

            Divider()

            // True 2-Way iCloud Drive / Files Cloud Folder Sync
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

                SecureField("Mật khẩu mã hóa (tùy chọn, để trống nếu không dùng)", text: $vm.cloudSyncPassphrase)
                    .textFieldStyle(.roundedBorder)
                    .font(.caption)

                if vm.settings.cloudSyncEncrypted && vm.cloudSyncPassphrase.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                    Label("Đồng bộ trước đó đã bật mã hóa. Hãy nhập mật khẩu để gộp và tiếp tục mã hóa.", systemImage: "exclamationmark.triangle.fill")
                        .font(.caption2)
                        .foregroundStyle(palette.hard.color)
                }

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

    // MARK: - Friendly Vietnamese Settings (No Tech Jargon)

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

            // Target JLPT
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

            // Daily Goal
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

            // Theme mode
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

            // Collapsible Advanced SRS Settings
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
                Text("KotoJP \(Self.appShortVersion) · Học ngoại tuyến 100%")
                    .font(.caption.weight(.medium))
                    .foregroundStyle(palette.textMuted)
            }
        }
        .kotoCard(palette)
    }

    private static var appShortVersion: String {
        Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? "4.3.0"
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
