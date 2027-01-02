import SwiftUI

struct DictionaryView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var selectedEntry: DictEntry?

    private let jlptFilters = ["ALL", "N5", "N4", "N3", "N2", "N1"]

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 0) {
                filterBar(palette: palette)
                Divider()

                ScrollView {
                    LazyVStack(spacing: 10) {
                        if vm.dictQuery.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty && !vm.dictHistory.isEmpty {
                            historySection(palette: palette)
                        }

                        if !vm.dictResult.deinflections.isEmpty {
                            deinflectionBanner(palette: palette)
                        }

                        if vm.isSearchingDict {
                            ProgressView("Đang tra cứu...")
                                .padding(.top, 32)
                        } else if vm.dictResult.entries.isEmpty {
                            emptyState(palette: palette)
                        } else {
                            ForEach(vm.dictResult.entries) { entry in
                                dictRow(entry: entry, palette: palette)
                                    .onTapGesture {
                                        selectedEntry = entry
                                    }
                            }
                        }
                    }
                    .padding(.horizontal, 16)
                    .padding(.vertical, 12)
                }
                .background(palette.background)
            }
            .navigationTitle("Tra cứu")
            .searchable(
                text: $vm.dictQuery,
                placement: .navigationBarDrawer(displayMode: .always),
                prompt: "Kanji, Hiragana, Romaji, tiếng Việt, Hán Việt..."
            )
            .onChange(of: vm.dictQuery) { _ in
                vm.scheduleDictSearch()
            }
            .onSubmit(of: .search) {
                Task { await vm.performDictSearch(recordHistory: true) }
            }
            .sheet(item: $selectedEntry) { entry in
                DictDetailSheetView(initialEntry: entry)
                    .environmentObject(vm)
            }
        }
    }

    @ViewBuilder
    private func filterBar(palette: KotoPalette) -> some View {
        VStack(spacing: 8) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    ForEach(DictSourceFilter.allCases) { src in
                        let active = vm.dictSourceFilter == src
                        Button {
                            vm.dictSourceFilter = src
                            Task { await vm.performDictSearch(recordHistory: false) }
                        } label: {
                            Text(src.title)
                                .font(.caption.weight(.semibold))
                                .foregroundStyle(active ? palette.onPrimary : palette.textSecondary)
                                .padding(.horizontal, 12)
                                .padding(.vertical, 6)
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

            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 6) {
                    ForEach(jlptFilters, id: \.self) { lvl in
                        let active = vm.dictJlptFilter == lvl
                        Button {
                            vm.dictJlptFilter = lvl
                            Task { await vm.performDictSearch(recordHistory: false) }
                        } label: {
                            Text(lvl == "ALL" ? "Mọi cấp độ" : lvl)
                                .font(.caption2.weight(.bold))
                                .foregroundStyle(active ? palette.onPrimaryContainer : palette.textMuted)
                                .padding(.horizontal, 10)
                                .padding(.vertical, 5)
                                .background(
                                    active ? palette.primaryContainer : palette.surface,
                                    in: Capsule()
                                )
                                .overlay(
                                    Capsule().stroke(active ? palette.primary : palette.border, lineWidth: 1)
                                )
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.horizontal, 16)
            }
        }
        .padding(.vertical, 8)
        .background(palette.surface)
    }

    @ViewBuilder
    private func historySection(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            HStack {
                Text("Tìm kiếm gần đây")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.textMuted)
                Spacer()
                Button("Xóa lịch sử") {
                    Task { await vm.clearSearchHistory() }
                }
                .font(.caption.weight(.semibold))
                .foregroundStyle(palette.accent)
            }
            WrappingFlowLayout(horizontalSpacing: 6, verticalSpacing: 6) {
                ForEach(vm.dictHistory, id: \.self) { item in
                    Button {
                        vm.dictQuery = item
                        Task { await vm.performDictSearch(recordHistory: false) }
                    } label: {
                        HStack(spacing: 4) {
                            Image(systemName: "clock.arrow.circlepath")
                                .font(.caption2)
                            Text(item)
                                .font(.caption)
                        }
                        .foregroundStyle(palette.textSecondary)
                        .padding(.horizontal, 10)
                        .padding(.vertical, 6)
                        .background(palette.surface, in: Capsule())
                        .overlay(Capsule().stroke(palette.border, lineWidth: 1))
                    }
                    .buttonStyle(.plain)
                }
            }
        }
        .padding(.bottom, 4)
    }

    @ViewBuilder
    private func deinflectionBanner(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            Label("Phân tích chia thể động từ / tính từ", systemImage: "wand.and.stars")
                .font(.caption.weight(.bold))
                .foregroundStyle(palette.onPrimaryContainer)
            ForEach(Array(vm.dictResult.deinflections.prefix(3).enumerated()), id: \.offset) { _, m in
                Text("\(m.surface) → \(m.baseForm) (\(m.reason))")
                    .font(.caption)
                    .foregroundStyle(palette.onPrimaryContainer.opacity(0.9))
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(12)
        .background(palette.primaryContainer, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
    }

    @ViewBuilder
    private func dictRow(entry: DictEntry, palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 6) {
            HStack(alignment: .top, spacing: 8) {
                VStack(alignment: .leading, spacing: 2) {
                    HStack(alignment: .firstTextBaseline, spacing: 8) {
                        Text(entry.kanji.isEmpty ? entry.hiragana : entry.kanji)
                            .font(.title3.bold())
                            .foregroundStyle(palette.textPrimary)
                        if !entry.kanji.isEmpty && entry.hiragana != entry.kanji {
                            Text(entry.hiragana)
                                .font(.subheadline)
                                .foregroundStyle(palette.accent)
                        }
                    }
                    if vm.settings.showRomaji && !entry.romaji.isEmpty {
                        Text(entry.romaji)
                            .font(.caption)
                            .foregroundStyle(palette.textMuted)
                    }
                }
                Spacer()
                HStack(spacing: 6) {
                    if !entry.level.isEmpty {
                        JlptBadge(level: entry.level)
                    }
                    if entry.isInSrs {
                        Image(systemName: "bookmark.fill")
                            .font(.caption)
                            .foregroundStyle(palette.primary)
                    }
                    Button {
                        vm.tts.speak(entry.hiragana.isEmpty ? entry.kanji : entry.hiragana, slow: false)
                    } label: {
                        Image(systemName: "speaker.wave.2.fill")
                            .font(.subheadline)
                            .foregroundStyle(palette.primary)
                            .padding(6)
                            .background(palette.primaryContainer, in: Circle())
                    }
                    .buttonStyle(.plain)
                }
            }

            Text(entry.meaningVi)
                .font(.subheadline)
                .foregroundStyle(palette.textSecondary)
                .lineLimit(2)

            HStack(spacing: 8) {
                if !entry.hanviet.isEmpty {
                    Text("HV: \(entry.hanviet)")
                        .font(.caption2.weight(.semibold))
                        .foregroundStyle(palette.onPrimaryContainer)
                        .padding(.horizontal, 7)
                        .padding(.vertical, 2)
                        .background(palette.primaryContainer.opacity(0.7), in: Capsule())
                }
                if !entry.wordType.isEmpty {
                    Text(entry.wordType)
                        .font(.caption2)
                        .foregroundStyle(palette.textMuted)
                }
                if entry.pitchAccent >= 0 {
                    Text("[\(entry.pitchAccent)]")
                        .font(.caption2.monospacedDigit().weight(.semibold))
                        .foregroundStyle(palette.primary)
                }
            }
        }
        .kotoCard(palette, cornerRadius: 14, padding: 14)
    }

    @ViewBuilder
    private func emptyState(palette: KotoPalette) -> some View {
        VStack(spacing: 10) {
            Image(systemName: "text.book.closed")
                .font(.largeTitle)
                .foregroundStyle(palette.textMuted)
            Text("Không tìm thấy kết quả phù hợp")
                .font(.subheadline.weight(.semibold))
                .foregroundStyle(palette.textPrimary)
            Text("Thử tìm bằng Hiragana, Kanji, Romaji, Hán Việt hoặc nghĩa tiếng Việt.")
                .font(.caption)
                .foregroundStyle(palette.textMuted)
                .multilineTextAlignment(.center)
        }
        .padding(.vertical, 40)
    }
}

// MARK: - Rich Word Detail Sheet (Pitch Accent, Kanji Strokes, 10-form Conjugation, Mine-to-SRS, Notes)

struct DictDetailSheetView: View {
    let initialEntry: DictEntry

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var currentEntry: DictEntry
    @State private var detail: DictDetailBundle?
    @State private var expandedKanji: String?
    @State private var noteText: String = ""
    @State private var isMining: Bool = false

    init(initialEntry: DictEntry) {
        self.initialEntry = initialEntry
        _currentEntry = State(initialValue: initialEntry)
    }

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            ScrollView {
                VStack(alignment: .leading, spacing: 16) {
                    headerCard(palette: palette)

                    if currentEntry.pitchAccent >= 0 && !currentEntry.hiragana.isEmpty {
                        PitchAccentView(reading: currentEntry.hiragana, pitchAccent: currentEntry.pitchAccent)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .kotoCard(palette)
                    }

                    meaningAndExamplesCard(palette: palette)

                    if let bundle = detail, !bundle.kanjiBreakdown.isEmpty {
                        kanjiBreakdownSection(bundle: bundle, palette: palette)
                    }

                    if let bundle = detail, !bundle.conjugations.isEmpty {
                        conjugationSection(rows: bundle.conjugations, palette: palette)
                    }

                    if currentEntry.isInSrs {
                        personalNotesCard(palette: palette)
                    }
                }
                .padding(16)
            }
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Chi tiết từ vựng")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .task(id: currentEntry.id) {
                let loaded = await vm.loadDictDetail(for: currentEntry)
                guard !Task.isCancelled else { return }
                detail = loaded
                noteText = loaded.userNote
                expandedKanji = loaded.kanjiBreakdown.first?.character
            }
        }
    }

    @ViewBuilder
    private func headerCard(palette: KotoPalette) -> some View {
        let speech = currentEntry.hiragana.isEmpty ? currentEntry.kanji : currentEntry.hiragana
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                if !currentEntry.level.isEmpty {
                    JlptBadge(level: currentEntry.level)
                }
                if !currentEntry.wordType.isEmpty {
                    Text(currentEntry.wordType)
                        .font(.caption.weight(.medium))
                        .foregroundStyle(palette.textMuted)
                }
                Spacer()
                Button {
                    vm.tts.speak(speech, slow: false)
                } label: {
                    Label("Đọc", systemImage: "speaker.wave.2.fill")
                        .font(.caption.weight(.semibold))
                }
                .buttonStyle(.bordered)
                .controlSize(.small)

                Button {
                    vm.tts.speak(speech, slow: true)
                } label: {
                    Label("Chậm", systemImage: "tortoise.fill")
                        .font(.caption.weight(.semibold))
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }

            FuriganaTextView(
                surface: currentEntry.kanji.isEmpty ? currentEntry.hiragana : currentEntry.kanji,
                reading: currentEntry.hiragana,
                fontSize: 34,
                alignment: .leading
            )

            HStack(spacing: 12) {
                if vm.settings.showRomaji && !currentEntry.romaji.isEmpty {
                    Text(currentEntry.romaji)
                        .font(.subheadline)
                        .foregroundStyle(palette.textMuted)
                }
                if !currentEntry.hanviet.isEmpty {
                    Text("Hán Việt: \(currentEntry.hanviet)")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(palette.primary)
                }
            }

            if !currentEntry.gairaigoOrigin.isEmpty {
                Text("Nguồn gốc ngoại lai: \(currentEntry.gairaigoOrigin)")
                    .font(.caption)
                    .foregroundStyle(palette.textMuted)
            }

            Divider()

            if currentEntry.isInSrs {
                HStack(spacing: 8) {
                    Image(systemName: "checkmark.circle.fill")
                        .foregroundStyle(palette.good.color)
                    Text("Từ này đã có trong sổ ôn tập của bạn")
                        .font(.footnote.weight(.semibold))
                        .foregroundStyle(palette.good.onContainer)
                }
                .padding(.horizontal, 12)
                .padding(.vertical, 8)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(palette.good.container, in: RoundedRectangle(cornerRadius: 10))
            } else {
                Button {
                    guard !isMining else { return }
                    isMining = true
                    Task {
                        if let updated = await vm.mineEntryToSrs(currentEntry) {
                            currentEntry = updated
                        }
                        isMining = false
                    }
                } label: {
                    HStack {
                        if isMining {
                            ProgressView().tint(palette.onPrimary)
                        } else {
                            Image(systemName: "plus.circle.fill")
                        }
                        Text("Thêm vào sổ ôn tập")
                            .fontWeight(.semibold)
                    }
                    .foregroundStyle(palette.onPrimary)
                    .frame(maxWidth: .infinity)
                    .padding(.vertical, 11)
                    .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 12))
                }
                .buttonStyle(.plain)
            }
        }
        .kotoCard(palette)
    }

    @ViewBuilder
    private func meaningAndExamplesCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Nghĩa tiếng Việt")
                .font(.caption.weight(.bold))
                .foregroundStyle(palette.textMuted)
            Text(currentEntry.meaningVi)
                .font(.body.weight(.semibold))
                .foregroundStyle(palette.textPrimary)

            if !currentEntry.exampleJp.isEmpty {
                Divider()
                HStack(alignment: .top) {
                    VStack(alignment: .leading, spacing: 4) {
                        Text("Câu ví dụ")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.textMuted)
                        Text(currentEntry.exampleJp)
                            .font(.subheadline.weight(.medium))
                            .foregroundStyle(palette.textPrimary)
                        if !currentEntry.exampleVi.isEmpty {
                            Text(currentEntry.exampleVi)
                                .font(.footnote)
                                .foregroundStyle(palette.textMuted)
                        }
                        let exKanji = currentEntry.exampleJp.unicodeScalars.compactMap { scalar -> String? in
                            let v = scalar.value
                            let isKanji = (0x4E00...0x9FFF).contains(v) || (0x3400...0x4DBF).contains(v)
                            guard isKanji else { return nil }
                            let s = String(scalar)
                            return currentEntry.kanji.contains(s) ? nil : s
                        }
                        let uniqueExKanji = Array(NSOrderedSet(array: exKanji).array.compactMap { $0 as? String }.prefix(8))
                        if !uniqueExKanji.isEmpty {
                            WrappingFlowLayout(horizontalSpacing: 6, verticalSpacing: 4) {
                                Text("Kanji trong câu:")
                                    .font(.caption2)
                                    .foregroundStyle(palette.textMuted)
                                ForEach(uniqueExKanji, id: \.self) { kch in
                                    Button(kch) {
                                        vm.dictQuery = kch
                                        Task { await vm.performDictSearch(recordHistory: true) }
                                    }
                                    .font(.caption.weight(.semibold))
                                    .padding(.horizontal, 8)
                                    .padding(.vertical, 3)
                                    .background(palette.surfaceVariant, in: Capsule())
                                    .foregroundStyle(palette.textPrimary)
                                }
                            }
                            .padding(.top, 2)
                        }
                    }
                    Spacer()
                    Button {
                        vm.tts.speak(currentEntry.exampleJp, slow: false)
                    } label: {
                        Image(systemName: "speaker.wave.2")
                            .foregroundStyle(palette.primary)
                            .padding(8)
                            .background(palette.primaryContainer, in: Circle())
                    }
                    .buttonStyle(.plain)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .kotoCard(palette)
    }

    @ViewBuilder
    private func kanjiBreakdownSection(bundle: DictDetailBundle, palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            Text("Phân tích Hán tự & Thứ tự nét")
                .font(.headline)
                .foregroundStyle(palette.textPrimary)

            ForEach(bundle.kanjiBreakdown) { kanji in
                let isExpanded = expandedKanji == kanji.character
                VStack(alignment: .leading, spacing: 10) {
                    Button {
                        withAnimation(.easeInOut(duration: 0.2)) {
                            expandedKanji = isExpanded ? nil : kanji.character
                        }
                    } label: {
                        HStack(spacing: 12) {
                            Text(kanji.character)
                                .font(.system(size: 36, weight: .bold))
                                .foregroundStyle(palette.textPrimary)
                                .frame(width: 52, height: 52)
                                .background(palette.surfaceVariant, in: RoundedRectangle(cornerRadius: 12))

                            VStack(alignment: .leading, spacing: 3) {
                                HStack(spacing: 6) {
                                    Text(kanji.hanviet)
                                        .font(.subheadline.bold())
                                        .foregroundStyle(palette.primary)
                                    if !kanji.jlpt.isEmpty {
                                        JlptBadge(level: kanji.jlpt)
                                    }
                                    Text("\(kanji.strokeCount) nét")
                                        .font(.caption2)
                                        .foregroundStyle(palette.textMuted)
                                }
                                Text(kanji.meaningVi)
                                    .font(.caption)
                                    .foregroundStyle(palette.textSecondary)
                                    .lineLimit(2)
                                if !kanji.onReadings.isEmpty || !kanji.kunReadings.isEmpty {
                                    Text("On: \(kanji.onReadings) · Kun: \(kanji.kunReadings)")
                                        .font(.caption2)
                                        .foregroundStyle(palette.textMuted)
                                        .lineLimit(1)
                                }
                            }
                            Spacer()
                            Image(systemName: isExpanded ? "chevron.up" : "chevron.down")
                                .font(.caption)
                                .foregroundStyle(palette.textMuted)
                        }
                    }
                    .buttonStyle(.plain)

                    if isExpanded {
                        if !kanji.strokePaths.isEmpty {
                            KanjiStrokeView(strokePaths: kanji.strokePaths)
                        }

                        if let compounds = bundle.compoundsByKanji[kanji.character], !compounds.isEmpty {
                            VStack(alignment: .leading, spacing: 6) {
                                Text("Từ ghép chứa 「\(kanji.character)」")
                                    .font(.caption.weight(.bold))
                                    .foregroundStyle(palette.textMuted)
                                WrappingFlowLayout(horizontalSpacing: 6, verticalSpacing: 6) {
                                    ForEach(compounds.prefix(6)) { comp in
                                        Button {
                                            expandedKanji = nil
                                            currentEntry = comp
                                        } label: {
                                            Text("\(comp.kanji.isEmpty ? comp.hiragana : comp.kanji) (\(comp.meaningVi.prefix(20)))")
                                                .font(.caption2.weight(.medium))
                                                .foregroundStyle(palette.textPrimary)
                                                .padding(.horizontal, 8)
                                                .padding(.vertical, 5)
                                                .background(palette.surfaceVariant, in: Capsule())
                                        }
                                        .buttonStyle(.plain)
                                    }
                                }
                            }
                        }
                    }
                }
                .kotoCard(palette, cornerRadius: 14, padding: 12)
            }
        }
    }

    @ViewBuilder
    private func conjugationSection(rows: [ConjugationRow], palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 10) {
            Text("Bảng chia thể (\(rows.count) dạng)")
                .font(.headline)
                .foregroundStyle(palette.textPrimary)

            VStack(spacing: 0) {
                ForEach(Array(rows.enumerated()), id: \.offset) { idx, row in
                    HStack(alignment: .center, spacing: 10) {
                        Text(row.formName)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(palette.textMuted)
                            .frame(width: 112, alignment: .leading)
                        VStack(alignment: .leading, spacing: 1) {
                            Text(row.japanese)
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(palette.textPrimary)
                            if !row.reading.isEmpty && row.reading != row.japanese {
                                Text(row.reading)
                                    .font(.caption2)
                                    .foregroundStyle(palette.accent)
                            }
                        }
                        Spacer()
                        Button {
                            vm.tts.speak(row.reading.isEmpty ? row.japanese : row.reading, slow: false)
                        } label: {
                            Image(systemName: "speaker.wave.1")
                                .font(.caption)
                                .foregroundStyle(palette.primary)
                        }
                        .buttonStyle(.plain)
                    }
                    .padding(.vertical, 8)
                    if idx < rows.count - 1 {
                        Divider()
                    }
                }
            }
            .kotoCard(palette, cornerRadius: 14, padding: 12)
        }
    }

    @ViewBuilder
    private func personalNotesCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 8) {
            Text("Ghi chú cá nhân")
                .font(.subheadline.weight(.bold))
                .foregroundStyle(palette.textPrimary)

            TextEditor(text: $noteText)
                .font(.subheadline)
                .frame(minHeight: 80)
                .padding(8)
                .background(palette.background, in: RoundedRectangle(cornerRadius: 10))
                .overlay(
                    RoundedRectangle(cornerRadius: 10).stroke(palette.border, lineWidth: 1)
                )

            HStack {
                Spacer()
                Button("Lưu ghi chú") {
                    let targetId = currentEntry.vocabId ?? currentEntry.id
                    Task { await vm.saveUserNote(vocabId: targetId, note: noteText) }
                }
                .buttonStyle(.borderedProminent)
                .tint(palette.primaryButton)
                .controlSize(.small)
            }
        }
        .kotoCard(palette)
    }
}

// MARK: - Quick Lookup Modal Sheet

struct QuickLookupSheetView: View {
    let initialQuery: String

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var query: String = ""
    @State private var result = QuickLookupResult(query: "", deinflections: [], entries: [])
    @State private var selectedEntry: DictEntry?

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            List {
                if !result.deinflections.isEmpty {
                    Section("Phân tích dạng gốc") {
                        ForEach(Array(result.deinflections.prefix(3).enumerated()), id: \.offset) { _, m in
                            Text("\(m.surface) → \(m.baseForm) (\(m.reason))")
                                .font(.caption)
                        }
                    }
                }

                Section(result.entries.isEmpty ? "Kết quả" : "Kết quả (\(result.entries.count))") {
                    if result.entries.isEmpty {
                        Text(query.isEmpty ? "Nhập từ tiếng Nhật, Romaji hoặc tiếng Việt để tra nhanh." : "Không tìm thấy kết quả.")
                            .font(.footnote)
                            .foregroundStyle(palette.textMuted)
                    } else {
                        ForEach(result.entries) { entry in
                            Button {
                                selectedEntry = entry
                            } label: {
                                VStack(alignment: .leading, spacing: 4) {
                                    HStack {
                                        Text(entry.kanji.isEmpty ? entry.hiragana : entry.kanji)
                                            .font(.headline)
                                            .foregroundStyle(palette.textPrimary)
                                        if !entry.kanji.isEmpty && entry.hiragana != entry.kanji {
                                            Text(entry.hiragana)
                                                .font(.caption)
                                                .foregroundStyle(palette.accent)
                                        }
                                        Spacer()
                                        if !entry.level.isEmpty {
                                            JlptBadge(level: entry.level)
                                        }
                                    }
                                    Text(entry.meaningVi)
                                        .font(.caption)
                                        .foregroundStyle(palette.textSecondary)
                                        .lineLimit(2)
                                }
                            }
                        }
                    }
                }
            }
            .searchable(text: $query, prompt: "Tra nhanh 23.000 mục từ...")
            .navigationTitle("Tra cứu nhanh")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .onAppear {
                query = initialQuery
            }
            .task(id: query) {
                try? await Task.sleep(nanoseconds: 140_000_000)
                guard !Task.isCancelled else { return }
                let found = await vm.quickLookupEntries(for: query)
                guard !Task.isCancelled else { return }
                result = found
            }
            .sheet(item: $selectedEntry) { entry in
                DictDetailSheetView(initialEntry: entry)
                    .environmentObject(vm)
            }
        }
    }
}
