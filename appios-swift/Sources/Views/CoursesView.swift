import SwiftUI

struct CoursesView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var selectedLessonSheet: LessonSheetSelection?
    @State private var expandedGrammarId: String?
    @State private var showGrammarQuiz = false
    @State private var showGrammarSrs = false
    @State private var selectedReadingId: ReadingSelection?
    @State private var selectedKana: KanaItem?
    @State private var showKanaQuiz = false

    private let vocabLevelTabs = ["N5", "N4", "N3", "N2", "N1", "CUSTOM"]
    private let grammarLevelTabs = ["ALL", "N5", "N4", "N3", "N2", "N1"]

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 0) {
                Picker("Khóa học", selection: $vm.courseSegment) {
                    ForEach(CourseSegment.allCases) { seg in
                        Text(seg.title).tag(seg)
                    }
                }
                .pickerStyle(.segmented)
                .padding(.horizontal, 16)
                .padding(.vertical, 10)
                .background(palette.surface)

                Divider()

                switch vm.courseSegment {
                case .vocab:
                    vocabCourseView(palette: palette)
                case .grammar:
                    grammarCourseView(palette: palette)
                case .reading:
                    readingCourseView(palette: palette)
                case .kana:
                    kanaCourseView(palette: palette)
                }
            }
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Khóa học")
            .sheet(item: $selectedLessonSheet) { sel in
                LessonWordsSheetView(lesson: sel.lesson, title: sel.title, level: sel.level)
                    .environmentObject(vm)
            }
            .sheet(isPresented: $showGrammarQuiz) {
                GrammarQuizSheetView(level: vm.grammarLevelFilter)
                    .environmentObject(vm)
            }
            .sheet(isPresented: $showGrammarSrs) {
                GrammarSrsSheetView(level: vm.grammarLevelFilter)
                    .environmentObject(vm)
            }
            .sheet(item: $selectedReadingId) { sel in
                ReadingDetailSheetView(readingId: sel.id)
                    .environmentObject(vm)
            }
            .sheet(isPresented: $showKanaQuiz) {
                KanaMiniQuizSheetView(script: vm.kanaScript, items: vm.kanaItems)
                    .environmentObject(vm)
            }
        }
    }

    // MARK: - Segment 1: Vocab Lessons (N5–N1 + Từ của tôi)

    @ViewBuilder
    private func vocabCourseView(palette: KotoPalette) -> some View {
        VStack(spacing: 0) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    ForEach(vocabLevelTabs, id: \.self) { lvl in
                        let selected = vm.courseVocabLevel == lvl
                        Button {
                            vm.courseVocabLevel = lvl
                        } label: {
                            Text(lvl == "CUSTOM" ? "Từ của tôi (\(vm.customVocabCount))" : lvl)
                                .font(.caption.weight(.bold))
                                .foregroundStyle(selected ? palette.onPrimary : palette.textSecondary)
                                .padding(.horizontal, 14)
                                .padding(.vertical, 7)
                                .background(
                                    selected ? palette.primaryButton : palette.surfaceVariant,
                                    in: Capsule()
                                )
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 10)
            }
            .background(palette.surface)

            ScrollView {
                LazyVStack(spacing: 10) {
                    if vm.courseVocabLevel == "CUSTOM" {
                        customVocabCard(palette: palette)
                    } else {
                        let filtered = vm.lessons.filter {
                            $0.lesson > 0 && $0.level.uppercased() == vm.courseVocabLevel
                        }
                        if filtered.isEmpty {
                            Text("Không có bài học ở cấp độ này.")
                                .font(.footnote)
                                .foregroundStyle(palette.textMuted)
                                .padding(.top, 32)
                        } else {
                            ForEach(filtered) { lesson in
                                lessonCard(lesson: lesson, palette: palette)
                            }
                        }
                    }
                }
                .padding(16)
            }
        }
    }

    @ViewBuilder
    private func customVocabCard(palette: KotoPalette) -> some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack {
                Image(systemName: "bookmark.circle.fill")
                    .font(.title2)
                    .foregroundStyle(palette.primary)
                VStack(alignment: .leading, spacing: 2) {
                    Text("Từ của tôi")
                        .font(.headline)
                        .foregroundStyle(palette.textPrimary)
                    Text("\(vm.customVocabCount) từ bạn đã lưu từ mục Tra cứu")
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
                Spacer()
            }

            if vm.customVocabCount == 0 {
                Text("Khi tra từ điển, bấm \"Thêm vào sổ ôn tập\" để lưu từ mới vào đây và ôn cùng lịch nhắc thông minh.")
                    .font(.footnote)
                    .foregroundStyle(palette.textMuted)
            } else {
                HStack(spacing: 10) {
                    Button {
                        selectedLessonSheet = LessonSheetSelection(lesson: 0, title: "Từ của tôi", level: "Tự lưu")
                    } label: {
                        Text("Xem danh sách")
                            .font(.subheadline.weight(.semibold))
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.bordered)

                    Button {
                        Task { await vm.startPracticeForLesson(0, mode: .flashcard) }
                    } label: {
                        Text("Ôn Flashcard")
                            .font(.subheadline.weight(.semibold))
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.borderedProminent)
                }
            }
        }
        .kotoCard(palette)
    }

    @ViewBuilder
    private func lessonCard(lesson: LessonSummary, palette: KotoPalette) -> some View {
        let pct = lesson.total > 0 ? Double(lesson.mastered) / Double(lesson.total) : 0
        Button {
            selectedLessonSheet = LessonSheetSelection(
                lesson: lesson.lesson,
                title: "Bài \(lesson.lesson): \(lesson.title)",
                level: lesson.level
            )
        } label: {
            VStack(alignment: .leading, spacing: 8) {
                HStack {
                    JlptBadge(level: lesson.level)
                    Text("Bài \(lesson.lesson)")
                        .font(.caption.weight(.bold))
                        .foregroundStyle(palette.textMuted)
                    Spacer()
                    if lesson.due > 0 {
                        Text("\(lesson.due) cần ôn")
                            .font(.caption2.weight(.bold))
                            .foregroundStyle(palette.onAccentContainer)
                            .padding(.horizontal, 8)
                            .padding(.vertical, 3)
                            .background(palette.accentContainer, in: Capsule())
                    }
                }

                Text(lesson.title)
                    .font(.subheadline.weight(.bold))
                    .foregroundStyle(palette.textPrimary)
                    .multilineTextAlignment(.leading)

                ProgressView(value: pct)
                    .tint(palette.primary)

                HStack {
                    Text("\(lesson.mastered)/\(lesson.total) từ thuộc")
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                    if lesson.favorites > 0 {
                        Text("· ★ \(lesson.favorites)")
                            .font(.caption)
                            .foregroundStyle(palette.favorite)
                    }
                    Spacer()
                    Text("Chi tiết →")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(palette.primary)
                }
            }
            .kotoCard(palette, cornerRadius: 14, padding: 14)
        }
        .buttonStyle(.plain)
    }

    // MARK: - Segment 2: Grammar (Live Search + Mastered Toggle + Grammar Quiz)

    @ViewBuilder
    private func grammarCourseView(palette: KotoPalette) -> some View {
        VStack(spacing: 0) {
            VStack(spacing: 8) {
                HStack(spacing: 8) {
                    HStack {
                        Image(systemName: "magnifyingglass")
                            .foregroundStyle(palette.textMuted)
                        TextField("Tìm mẫu ngữ pháp hoặc nghĩa...", text: $vm.grammarQuery)
                            .textInputAutocapitalization(.never)
                            .autocorrectionDisabled()
                            .onChange(of: vm.grammarQuery) { _ in
                                vm.scheduleGrammarSearch()
                            }
                        if !vm.grammarQuery.isEmpty {
                            Button {
                                vm.grammarQuery = ""
                                Task { await vm.searchGrammarNow() }
                            } label: {
                                Image(systemName: "xmark.circle.fill")
                                    .foregroundStyle(palette.textMuted)
                            }
                            .buttonStyle(.plain)
                        }
                    }
                    .padding(.horizontal, 12)
                    .padding(.vertical, 8)
                    .background(palette.background, in: RoundedRectangle(cornerRadius: 10))

                    Button {
                        showGrammarQuiz = true
                    } label: {
                        Label("Quiz", systemImage: "questionmark.circle.fill")
                            .font(.caption.weight(.bold))
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.small)
                }
                .padding(.horizontal, 16)

                HStack(spacing: 8) {
                    Button {
                        showGrammarSrs = true
                    } label: {
                        HStack(spacing: 6) {
                            Image(systemName: "rectangle.stack.fill")
                            Text("Ôn Ngữ pháp (SRS)")
                                .fontWeight(.bold)
                            if vm.grammarDueCount > 0 {
                                Text("\(vm.grammarDueCount)")
                                    .font(.caption2.weight(.bold))
                                    .padding(.horizontal, 6)
                                    .padding(.vertical, 2)
                                    .background(palette.onPrimary.opacity(0.22), in: Capsule())
                            }
                        }
                        .font(.caption)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 8)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 10))
                    }
                    .buttonStyle(.plain)
                }
                .padding(.horizontal, 16)

                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 6) {
                        ForEach(grammarLevelTabs, id: \.self) { lvl in
                            let active = vm.grammarLevelFilter == lvl
                            Button {
                                vm.grammarLevelFilter = lvl
                                Task { await vm.searchGrammarNow() }
                            } label: {
                                Text(lvl == "ALL" ? "Tất cả (\(vm.grammarTotalCount))" : lvl)
                                    .font(.caption2.weight(.bold))
                                    .foregroundStyle(active ? palette.onPrimary : palette.textSecondary)
                                    .padding(.horizontal, 11)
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
            }
            .padding(.vertical, 10)
            .background(palette.surface)

            ScrollView {
                LazyVStack(spacing: 10) {
                    HStack {
                        Text("Đã nắm vững \(vm.masteredGrammarIds.count) mẫu ngữ pháp")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(palette.textMuted)
                        Spacer()
                    }

                    if vm.grammarEntries.isEmpty {
                        Text("Không tìm thấy mẫu ngữ pháp phù hợp.")
                            .font(.footnote)
                            .foregroundStyle(palette.textMuted)
                            .padding(.top, 32)
                    } else {
                        ForEach(vm.grammarEntries) { item in
                            grammarCard(item: item, palette: palette)
                        }
                    }
                }
                .padding(16)
            }
        }
    }

    @ViewBuilder
    private func grammarCard(item: GrammarEntry, palette: KotoPalette) -> some View {
        let isExpanded = expandedGrammarId == item.id
        let isMastered = vm.masteredGrammarIds.contains(item.id)

        VStack(alignment: .leading, spacing: 10) {
            HStack(alignment: .top, spacing: 8) {
                VStack(alignment: .leading, spacing: 4) {
                    HStack(spacing: 6) {
                        JlptBadge(level: item.level)
                        if isMastered {
                            Label("Đã thuộc", systemImage: "checkmark.circle.fill")
                                .font(.caption2.weight(.bold))
                                .foregroundStyle(palette.good.color)
                        }
                    }
                    Text(item.pattern)
                        .font(.headline)
                        .foregroundStyle(palette.textPrimary)
                    Text(item.meaningVi)
                        .font(.subheadline)
                        .foregroundStyle(palette.textSecondary)
                }
                Spacer()
                Button {
                    Task { await vm.toggleGrammarMastered(item.id) }
                } label: {
                    Image(systemName: isMastered ? "checkmark.seal.fill" : "checkmark.seal")
                        .font(.title3)
                        .foregroundStyle(isMastered ? palette.good.color : palette.textMuted)
                }
                .buttonStyle(.plain)
            }
            .contentShape(Rectangle())
            .onTapGesture {
                withAnimation(.easeInOut(duration: 0.2)) {
                    expandedGrammarId = isExpanded ? nil : item.id
                }
            }

            if isExpanded {
                Divider()
                if !item.formation.isEmpty {
                    VStack(alignment: .leading, spacing: 2) {
                        Text("Cấu trúc")
                            .font(.caption2.weight(.bold))
                            .foregroundStyle(palette.textMuted)
                        Text(item.formation)
                            .font(.footnote.weight(.semibold))
                            .foregroundStyle(palette.primary)
                    }
                }
                if !item.explanationVi.isEmpty {
                    Text(item.explanationVi)
                        .font(.footnote)
                        .foregroundStyle(palette.textSecondary)
                }
                if !item.exampleJp.isEmpty {
                    grammarExampleRow(jp: item.exampleJp, vi: item.exampleVi, palette: palette)
                }
                if !item.example2Jp.isEmpty {
                    grammarExampleRow(jp: item.example2Jp, vi: item.example2Vi, palette: palette)
                }
            }
        }
        .kotoCard(palette, cornerRadius: 14, padding: 14)
    }

    @ViewBuilder
    private func grammarExampleRow(jp: String, vi: String, palette: KotoPalette) -> some View {
        HStack(alignment: .top, spacing: 8) {
            VStack(alignment: .leading, spacing: 2) {
                Text(jp)
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(palette.textPrimary)
                if !vi.isEmpty {
                    Text(vi)
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
            }
            Spacer()
            Button {
                vm.tts.speak(jp, slow: false)
            } label: {
                Image(systemName: "speaker.wave.2.fill")
                    .font(.caption)
                    .foregroundStyle(palette.primary)
                    .padding(7)
                    .background(palette.primaryContainer, in: Circle())
            }
            .buttonStyle(.plain)
        }
        .padding(10)
        .background(palette.background, in: RoundedRectangle(cornerRadius: 10))
    }

    // MARK: - Segment 3: Reading Comprehension (Dokkai - 50 Passages)

    @ViewBuilder
    private func readingCourseView(palette: KotoPalette) -> some View {
        VStack(spacing: 0) {
            ScrollView(.horizontal, showsIndicators: false) {
                HStack(spacing: 8) {
                    ForEach(grammarLevelTabs, id: \.self) { lvl in
                        let active = vm.readingLevelFilter == lvl
                        Button {
                            vm.readingLevelFilter = lvl
                            Task { await vm.loadReadingPassages() }
                        } label: {
                            Text(lvl == "ALL" ? "Tất cả (\(vm.readingTotalCount))" : lvl)
                                .font(.caption.weight(.bold))
                                .foregroundStyle(active ? palette.onPrimary : palette.textSecondary)
                                .padding(.horizontal, 12)
                                .padding(.vertical, 7)
                                .background(active ? palette.primaryButton : palette.surfaceVariant, in: Capsule())
                        }
                        .buttonStyle(.plain)
                    }
                }
                .padding(.horizontal, 16)
                .padding(.vertical, 10)
            }
            .background(palette.surface)

            ScrollView {
                LazyVStack(spacing: 10) {
                    if vm.readingPassages.isEmpty {
                        Text("Chưa có bài đọc hiểu ở cấp độ này.")
                            .font(.footnote)
                            .foregroundStyle(palette.textMuted)
                            .padding(.top, 32)
                    } else {
                        ForEach(vm.readingPassages) { item in
                            Button {
                                selectedReadingId = ReadingSelection(id: item.id)
                            } label: {
                                VStack(alignment: .leading, spacing: 8) {
                                    HStack {
                                        JlptBadge(level: item.level)
                                        Text("\(item.questionCount) câu hỏi")
                                            .font(.caption.weight(.semibold))
                                            .foregroundStyle(palette.textMuted)
                                        Spacer()
                                        if item.completed {
                                            Label("\(item.bestScore)/\(item.totalQuestions)", systemImage: "checkmark.circle.fill")
                                                .font(.caption2.weight(.bold))
                                                .foregroundStyle(palette.good.color)
                                        }
                                    }
                                    Text(item.titleJp)
                                        .font(.headline)
                                        .foregroundStyle(palette.textPrimary)
                                        .multilineTextAlignment(.leading)
                                    Text(item.titleVi)
                                        .font(.subheadline)
                                        .foregroundStyle(palette.textSecondary)
                                        .multilineTextAlignment(.leading)
                                    HStack {
                                        if item.attempts > 0 {
                                            Text("Đã làm \(item.attempts) lần")
                                                .font(.caption2)
                                                .foregroundStyle(palette.textMuted)
                                        }
                                        Spacer()
                                        Text("Đọc & làm bài →")
                                            .font(.caption.weight(.semibold))
                                            .foregroundStyle(palette.primary)
                                    }
                                }
                                .kotoCard(palette, cornerRadius: 14, padding: 14)
                            }
                            .buttonStyle(.plain)
                        }
                    }
                }
                .padding(16)
            }
        }
        .task {
            if vm.readingPassages.isEmpty {
                await vm.loadReadingPassages()
            }
        }
    }

    // MARK: - Segment 4: Kana Chart (Hiragana / Katakana + Mini-Quiz)

    @ViewBuilder
    private func kanaCourseView(palette: KotoPalette) -> some View {
        let columns = Array(repeating: GridItem(.flexible(), spacing: 8), count: 5)
        let groupNames: [String] = {
            var seen: [String] = []
            for item in vm.kanaItems where !seen.contains(item.groupName) {
                seen.append(item.groupName)
            }
            return seen
        }()

        VStack(spacing: 0) {
            HStack(spacing: 10) {
                Picker("Bảng chữ", selection: Binding(
                    get: { vm.kanaScript },
                    set: {
                        selectedKana = nil
                        vm.loadKanaChart(script: $0)
                    }
                )) {
                    Text("Hiragana").tag("hiragana")
                    Text("Katakana").tag("katakana")
                }
                .pickerStyle(.segmented)

                Button {
                    showKanaQuiz = true
                } label: {
                    Label("Mini-Quiz", systemImage: "gamecontroller.fill")
                        .font(.caption.weight(.bold))
                }
                .buttonStyle(.borderedProminent)
                .controlSize(.small)
            }
            .padding(.horizontal, 16)
            .padding(.vertical, 10)
            .background(palette.surface)

            if let picked = selectedKana {
                HStack(spacing: 14) {
                    Text(picked.kana)
                        .font(.system(size: 40, weight: .bold))
                        .foregroundStyle(palette.onPrimaryContainer)
                        .frame(width: 58, height: 58)
                        .background(palette.primaryContainer, in: RoundedRectangle(cornerRadius: 14))
                    VStack(alignment: .leading, spacing: 3) {
                        HStack(spacing: 8) {
                            Text(picked.romaji.uppercased())
                                .font(.headline.bold())
                                .foregroundStyle(palette.textPrimary)
                            Text(picked.groupName)
                                .font(.caption)
                                .foregroundStyle(palette.textMuted)
                        }
                        if !picked.mnemonicVi.isEmpty {
                            Text("Mẹo nhớ: \(picked.mnemonicVi)")
                                .font(.caption)
                                .foregroundStyle(palette.textSecondary)
                        }
                    }
                    Spacer()
                    Button {
                        vm.tts.speak(picked.kana, slow: false)
                    } label: {
                        Image(systemName: "speaker.wave.2.fill")
                            .font(.title3)
                            .foregroundStyle(palette.primary)
                    }
                    .buttonStyle(.plain)
                }
                .padding(14)
                .background(palette.surface)
                Divider()
            }

            ScrollView {
                LazyVStack(alignment: .leading, spacing: 14) {
                    ForEach(groupNames, id: \.self) { group in
                        let items = vm.kanaItems.filter { $0.groupName == group }
                        VStack(alignment: .leading, spacing: 8) {
                            Text(group)
                                .font(.caption.weight(.bold))
                                .foregroundStyle(palette.textMuted)
                            LazyVGrid(columns: columns, spacing: 8) {
                                ForEach(items) { item in
                                    let isSel = selectedKana == item
                                    Button {
                                        selectedKana = item
                                        vm.tts.speak(item.kana, slow: false)
                                    } label: {
                                        VStack(spacing: 2) {
                                            Text(item.kana)
                                                .font(.title2.bold())
                                                .foregroundStyle(isSel ? palette.onPrimary : palette.textPrimary)
                                            Text(item.romaji)
                                                .font(.caption2.weight(.semibold))
                                                .foregroundStyle(isSel ? palette.onPrimary.opacity(0.9) : palette.textMuted)
                                        }
                                        .frame(maxWidth: .infinity)
                                        .padding(.vertical, 10)
                                        .background(
                                            isSel ? palette.primaryButton : palette.surface,
                                            in: RoundedRectangle(cornerRadius: 12, style: .continuous)
                                        )
                                        .overlay(
                                            RoundedRectangle(cornerRadius: 12, style: .continuous)
                                                .stroke(isSel ? palette.primary : palette.border, lineWidth: 1)
                                        )
                                    }
                                    .buttonStyle(.plain)
                                }
                            }
                        }
                    }
                }
                .padding(16)
            }
        }
    }
}

// MARK: - Supporting Sheets

private struct LessonSheetSelection: Identifiable {
    let lesson: Int32
    let title: String
    let level: String
    var id: Int32 { lesson }
}

private struct ReadingSelection: Identifiable {
    let id: String
}

private struct QuickLookupSelection: Identifiable {
    let query: String
    var id: String { query }
}

private struct LessonWordsSheetView: View {
    let lesson: Int32
    let title: String
    let level: String

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var words: [VocabEntry] = []
    @State private var loading = true

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 0) {
                HStack(spacing: 10) {
                    Button {
                        dismiss()
                        Task { await vm.startPracticeForLesson(lesson, mode: .flashcard) }
                    } label: {
                        Label("Ôn Flashcard", systemImage: "rectangle.stack.fill")
                            .font(.subheadline.weight(.semibold))
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.borderedProminent)

                    Button {
                        dismiss()
                        Task { await vm.startPracticeForLesson(lesson, mode: .quiz) }
                    } label: {
                        Label("Trắc nghiệm", systemImage: "checkmark.circle.fill")
                            .font(.subheadline.weight(.semibold))
                            .frame(maxWidth: .infinity)
                    }
                    .buttonStyle(.bordered)
                }
                .padding(14)
                .background(palette.surface)
                Divider()

                if loading {
                    ProgressView("Đang tải từ vựng...")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else {
                    List {
                        ForEach(Array(words.enumerated()), id: \.element.id) { idx, word in
                            HStack(alignment: .top, spacing: 10) {
                                VStack(alignment: .leading, spacing: 4) {
                                    HStack(spacing: 6) {
                                        Text(word.kanji.isEmpty ? word.hiragana : word.kanji)
                                            .font(.headline)
                                            .foregroundStyle(palette.textPrimary)
                                        if !word.kanji.isEmpty && word.hiragana != word.kanji {
                                            Text(word.hiragana)
                                                .font(.caption)
                                                .foregroundStyle(palette.accent)
                                        }
                                    }
                                    Text(word.meaning)
                                        .font(.subheadline)
                                        .foregroundStyle(palette.textSecondary)
                                    if !word.hanviet.isEmpty {
                                        Text("HV: \(word.hanviet)")
                                            .font(.caption2.weight(.semibold))
                                            .foregroundStyle(palette.primary)
                                    }
                                }
                                Spacer()
                                HStack(spacing: 10) {
                                    Button {
                                        vm.tts.speak(word.hiragana.isEmpty ? word.kanji : word.hiragana, slow: false)
                                    } label: {
                                        Image(systemName: "speaker.wave.2")
                                            .foregroundStyle(palette.primary)
                                    }
                                    .buttonStyle(.plain)

                                    Button {
                                        Task {
                                            if let fav = await vm.toggleVocabFavorite(word.id) {
                                                words[idx].isFavorite = fav
                                            }
                                        }
                                    } label: {
                                        Image(systemName: word.isFavorite ? "star.fill" : "star")
                                            .foregroundStyle(word.isFavorite ? palette.favorite : palette.textMuted)
                                    }
                                    .buttonStyle(.plain)

                                    Button {
                                        Task {
                                            if let mast = await vm.toggleVocabMastered(word.id) {
                                                words[idx].isMastered = mast
                                            }
                                        }
                                    } label: {
                                        Image(systemName: word.isMastered ? "checkmark.circle.fill" : "checkmark.circle")
                                            .foregroundStyle(word.isMastered ? palette.good.color : palette.textMuted)
                                    }
                                    .buttonStyle(.plain)
                                }
                            }
                            .padding(.vertical, 4)
                        }
                    }
                    .listStyle(.plain)
                }
            }
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .task {
                words = await vm.loadLessonWords(lesson: lesson)
                loading = false
            }
        }
    }
}

private struct GrammarQuizSheetView: View {
    let level: String

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var quizMode: GrammarQuizModeOption = .meaning
    @State private var questions: [QuizQuestion] = []
    @State private var index = 0
    @State private var selected: Int?
    @State private var correctCount = 0

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 16) {
                Picker("Chế độ Quiz", selection: $quizMode) {
                    ForEach(GrammarQuizModeOption.allCases) { mode in
                        Text(mode.title).tag(mode)
                    }
                }
                .pickerStyle(.segmented)
                .onChange(of: quizMode) { _ in
                    Task {
                        questions = await vm.generateGrammarQuizQuestions(level: level, mode: quizMode)
                        index = 0
                        selected = nil
                        correctCount = 0
                    }
                }

                if index < questions.count {
                    let q = questions[index]
                    HStack {
                        Text("Câu \(index + 1)/\(questions.count)")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.textMuted)
                        Spacer()
                        Text("Đúng: \(correctCount)")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.good.color)
                    }

                    VStack(spacing: 8) {
                        Text(q.prompt)
                            .font(.title3.bold())
                            .foregroundStyle(palette.textPrimary)
                            .multilineTextAlignment(.center)
                        if !q.subPrompt.isEmpty {
                            Text(q.subPrompt)
                                .font(.footnote)
                                .foregroundStyle(palette.textMuted)
                                .multilineTextAlignment(.center)
                        }
                    }
                    .frame(maxWidth: .infinity)
                    .kotoCard(palette)

                    VStack(spacing: 10) {
                        ForEach(Array(q.options.enumerated()), id: \.offset) { idx, opt in
                            let isSel = selected == idx
                            let isRight = Int32(idx) == q.correctIndex
                            Button {
                                guard selected == nil else { return }
                                selected = idx
                                if isRight { correctCount += 1 }
                            } label: {
                                HStack {
                                    Text(opt)
                                        .font(.subheadline.weight(.medium))
                                        .foregroundStyle(palette.textPrimary)
                                        .multilineTextAlignment(.leading)
                                    Spacer()
                                }
                                .padding(13)
                                .background(
                                    selected == nil ? palette.surface :
                                        (isRight ? palette.good.container : (isSel ? palette.again.container : palette.surface)),
                                    in: RoundedRectangle(cornerRadius: 12)
                                )
                                .overlay(
                                    RoundedRectangle(cornerRadius: 12)
                                        .stroke(selected == nil ? palette.border : (isRight ? palette.good.color : palette.border), lineWidth: 1)
                                )
                            }
                            .buttonStyle(.plain)
                        }
                    }

                    if selected != nil {
                        Button(index + 1 < questions.count ? "Câu tiếp theo →" : "Xem kết quả") {
                            index += 1
                            selected = nil
                        }
                        .buttonStyle(.borderedProminent)
                    }
                    Spacer()
                } else {
                    Spacer()
                    Image(systemName: "rosette")
                        .font(.system(size: 48))
                        .foregroundStyle(palette.primary)
                    Text(questions.isEmpty ? "Chưa đủ mẫu ngữ pháp để tạo đề." : "Hoàn thành! Đúng \(correctCount)/\(questions.count)")
                        .font(.title3.bold())
                        .foregroundStyle(palette.textPrimary)
                    Button("Làm bộ đề mới") {
                        Task {
                            questions = await vm.generateGrammarQuizQuestions(level: level, mode: quizMode)
                            index = 0
                            selected = nil
                            correctCount = 0
                        }
                    }
                    .buttonStyle(.borderedProminent)
                    Spacer()
                }
            }
            .padding(16)
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Trắc nghiệm Ngữ pháp")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .task {
                questions = await vm.generateGrammarQuizQuestions(level: level, mode: quizMode)
            }
        }
    }
}

private struct GrammarSrsSheetView: View {
    let level: String

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var deck: [GrammarCardEntry] = []
    @State private var index = 0
    @State private var isFlipped = false
    @State private var preview: SchedulePreview?
    @State private var reviewed = 0
    @State private var cardShownAt = Date()
    @State private var loading = true
    @State private var isSubmitting = false

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 16) {
                if loading {
                    Spacer()
                    ProgressView("Đang tải thẻ ngữ pháp...")
                    Spacer()
                } else if index < deck.count {
                    let card = deck[index]
                    let entry = card.entry

                    HStack {
                        Text("Mẫu \(index + 1) / \(deck.count)")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.textMuted)
                        Spacer()
                        JlptBadge(level: entry.level)
                    }

                    VStack(spacing: 12) {
                        Text(entry.pattern)
                            .font(.title.bold())
                            .foregroundStyle(palette.textPrimary)
                            .multilineTextAlignment(.center)
                        if !entry.blankPromptJp.isEmpty && !isFlipped {
                            Text(entry.blankPromptJp)
                                .font(.subheadline)
                                .foregroundStyle(palette.textSecondary)
                                .multilineTextAlignment(.center)
                        }

                        if isFlipped {
                            Divider()
                            Text(entry.meaningVi)
                                .font(.headline)
                                .foregroundStyle(palette.primary)
                                .multilineTextAlignment(.center)
                            if !entry.formation.isEmpty {
                                Text(entry.formation)
                                    .font(.caption.weight(.semibold))
                                    .foregroundStyle(palette.textSecondary)
                            }
                            if !entry.explanationVi.isEmpty {
                                Text(entry.explanationVi)
                                    .font(.footnote)
                                    .foregroundStyle(palette.textMuted)
                                    .multilineTextAlignment(.center)
                            }
                            if !entry.exampleJp.isEmpty {
                                VStack(spacing: 3) {
                                    Text(entry.exampleJp)
                                        .font(.footnote.weight(.semibold))
                                        .foregroundStyle(palette.textPrimary)
                                    if !entry.exampleVi.isEmpty {
                                        Text(entry.exampleVi)
                                            .font(.caption)
                                            .foregroundStyle(palette.textMuted)
                                    }
                                }
                                .padding(10)
                                .frame(maxWidth: .infinity)
                                .background(palette.background, in: RoundedRectangle(cornerRadius: 10))
                            }
                        } else {
                            Text("Chạm \"Xem đáp án\" để lật thẻ ngữ pháp")
                                .font(.footnote)
                                .foregroundStyle(palette.textMuted)
                                .padding(.top, 8)
                        }
                    }
                    .frame(maxWidth: .infinity, minHeight: 240)
                    .kotoCard(palette, cornerRadius: 18, padding: 20)

                    if !isFlipped {
                        Button {
                            withAnimation(.easeInOut(duration: 0.2)) { isFlipped = true }
                            if vm.settings.autoSpeakOnFlip && !entry.exampleJp.isEmpty {
                                vm.tts.speak(entry.exampleJp, slow: false)
                            }
                        } label: {
                            Text("Xem đáp án")
                                .font(.headline)
                                .foregroundStyle(palette.onPrimary)
                                .frame(maxWidth: .infinity)
                                .padding(.vertical, 13)
                                .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 14))
                        }
                        .buttonStyle(.plain)
                    } else {
                        HStack(spacing: 8) {
                            grammarRateButton("Quên", preview?.againLabel ?? "Học lại", palette.again, .again, entry.id)
                            grammarRateButton("Khó", preview?.hardLabel ?? "1 ngày", palette.hard, .hard, entry.id)
                            grammarRateButton("Tốt", preview?.goodLabel ?? "3 ngày", palette.good, .good, entry.id)
                            grammarRateButton("Dễ", preview?.easyLabel ?? "7 ngày", palette.easy, .easy, entry.id)
                        }
                    }
                    Spacer()
                } else {
                    Spacer()
                    Image(systemName: "checkmark.seal.fill")
                        .font(.system(size: 50))
                        .foregroundStyle(palette.good.color)
                    Text(reviewed > 0 ? "Hoàn thành! Đã ôn \(reviewed) mẫu ngữ pháp" : "Không có mẫu ngữ pháp đến hạn.")
                        .font(.headline)
                        .foregroundStyle(palette.textPrimary)
                        .multilineTextAlignment(.center)
                    Button("Tải lại") {
                        Task { await loadDeck() }
                    }
                    .buttonStyle(.borderedProminent)
                    Spacer()
                }
            }
            .padding(16)
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Ôn Ngữ pháp (FSRS v5)")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .task { await loadDeck() }
        }
    }

    @ViewBuilder
    private func grammarRateButton(
        _ title: String,
        _ interval: String,
        _ colors: KotoRatingColors,
        _ rating: ReviewRating,
        _ grammarId: String
    ) -> some View {
        Button {
            guard !isSubmitting, index < deck.count else { return }
            isSubmitting = true
            let currentCard = deck[index]
            Task {
                defer { isSubmitting = false }
                let elapsed = max(200, Int64(Date().timeIntervalSince(cardShownAt) * 1000))
                await vm.submitGrammarReview(grammarId: grammarId, rating: rating, durationMs: elapsed)
                reviewed += 1
                if rating == .again && deck.count > 1 {
                    let reinsert = min(deck.count, index + 3)
                    deck.insert(currentCard, at: reinsert)
                }
                index += 1
                isFlipped = false
                cardShownAt = Date()
                await refreshPreview()
            }
        } label: {
            VStack(spacing: 3) {
                Text(title).font(.subheadline.bold())
                Text(interval).font(.caption2).lineLimit(1).minimumScaleFactor(0.75)
            }
            .foregroundStyle(colors.onContainer)
            .frame(maxWidth: .infinity)
            .padding(.vertical, 11)
            .background(colors.container, in: RoundedRectangle(cornerRadius: 12))
            .overlay(RoundedRectangle(cornerRadius: 12).stroke(colors.color.opacity(0.45), lineWidth: 1))
        }
        .buttonStyle(.plain)
    }

    private func loadDeck() async {
        loading = true
        deck = await vm.loadDueGrammarCards(level: level)
        index = 0
        isFlipped = false
        reviewed = 0
        cardShownAt = Date()
        await refreshPreview()
        loading = false
    }

    private func refreshPreview() async {
        guard index < deck.count else {
            preview = nil
            return
        }
        preview = await vm.previewGrammarSchedule(grammarId: deck[index].entry.id)
    }
}

private struct ReadingDetailSheetView: View {
    let readingId: String

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    @State private var detail: ReadingPassageDetail?
    @State private var loading = true
    @State private var showFurigana = true
    @State private var showTranslation = false
    @State private var answers: [Int: Int] = [:]
    @State private var submitted = false
    @State private var quickLookupTarget: QuickLookupSelection?

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            Group {
                if loading {
                    ProgressView("Đang tải bài đọc...")
                        .frame(maxWidth: .infinity, maxHeight: .infinity)
                } else if let d = detail {
                    ScrollView {
                        VStack(alignment: .leading, spacing: 14) {
                            HStack {
                                JlptBadge(level: d.level)
                                Spacer()
                                if !d.passageFurigana.isEmpty {
                                    Toggle("Furigana", isOn: $showFurigana)
                                        .toggleStyle(.button)
                                        .controlSize(.small)
                                }
                                Toggle("Dịch nghĩa", isOn: $showTranslation)
                                    .toggleStyle(.button)
                                    .controlSize(.small)
                            }

                            VStack(alignment: .leading, spacing: 6) {
                                Text(d.titleJp)
                                    .font(.title3.bold())
                                    .foregroundStyle(palette.textPrimary)
                                Text(d.titleVi)
                                    .font(.subheadline)
                                    .foregroundStyle(palette.textMuted)
                            }

                            VStack(alignment: .leading, spacing: 10) {
                                Text(showFurigana && !d.passageFurigana.isEmpty ? d.passageFurigana : d.passageJp)
                                    .font(.body)
                                    .lineSpacing(6)
                                    .foregroundStyle(palette.textPrimary)

                                HStack {
                                    Button {
                                        vm.tts.speak(d.passageJp, slow: false, rateMultiplier: vm.audioSpeed)
                                    } label: {
                                        Label("Nghe bài đọc", systemImage: "speaker.wave.2.fill")
                                            .font(.caption.weight(.semibold))
                                    }
                                    .buttonStyle(.bordered)
                                    .controlSize(.small)

                                    Spacer()
                                }

                                if showTranslation && !d.translationVi.isEmpty {
                                    Divider()
                                    Text(d.translationVi)
                                        .font(.footnote)
                                        .foregroundStyle(palette.textSecondary)
                                }
                            }
                            .kotoCard(palette)

                            if !d.keyVocab.isEmpty {
                                VStack(alignment: .leading, spacing: 8) {
                                    Text("Từ vựng trọng tâm")
                                        .font(.subheadline.weight(.bold))
                                        .foregroundStyle(palette.textPrimary)
                                    WrappingFlowLayout(horizontalSpacing: 8, verticalSpacing: 8) {
                                        ForEach(d.keyVocab, id: \.self) { word in
                                            Button {
                                                quickLookupTarget = QuickLookupSelection(query: word)
                                            } label: {
                                                Text(word)
                                                    .font(.caption.weight(.semibold))
                                                    .foregroundStyle(palette.onPrimaryContainer)
                                                    .padding(.horizontal, 10)
                                                    .padding(.vertical, 6)
                                                    .background(palette.primaryContainer, in: Capsule())
                                            }
                                            .buttonStyle(.plain)
                                        }
                                    }
                                }
                            }

                            VStack(alignment: .leading, spacing: 12) {
                                Text("Câu hỏi đọc hiểu (\(d.questions.count))")
                                    .font(.headline)
                                    .foregroundStyle(palette.textPrimary)

                                ForEach(Array(d.questions.enumerated()), id: \.offset) { qIdx, q in
                                    VStack(alignment: .leading, spacing: 8) {
                                        Text("\(qIdx + 1). \(q.questionJp)")
                                            .font(.subheadline.weight(.bold))
                                            .foregroundStyle(palette.textPrimary)
                                        if !q.questionVi.isEmpty {
                                            Text(q.questionVi)
                                                .font(.caption)
                                                .foregroundStyle(palette.textMuted)
                                        }
                                        ForEach(Array(q.options.enumerated()), id: \.offset) { oIdx, opt in
                                            let isChosen = answers[qIdx] == oIdx
                                            let isCorrect = Int32(oIdx) == q.correctIndex
                                            let bg: Color = {
                                                if submitted {
                                                    if isCorrect { return palette.good.container }
                                                    if isChosen { return palette.again.container }
                                                }
                                                return isChosen ? palette.primaryContainer : palette.background
                                            }()
                                            Button {
                                                guard !submitted else { return }
                                                answers[qIdx] = oIdx
                                            } label: {
                                                HStack {
                                                    Text(opt)
                                                        .font(.footnote.weight(.medium))
                                                        .foregroundStyle(palette.textPrimary)
                                                        .multilineTextAlignment(.leading)
                                                    Spacer()
                                                    if submitted && isCorrect {
                                                        Image(systemName: "checkmark.circle.fill")
                                                            .foregroundStyle(palette.good.color)
                                                    } else if submitted && isChosen && !isCorrect {
                                                        Image(systemName: "xmark.circle.fill")
                                                            .foregroundStyle(palette.again.color)
                                                    }
                                                }
                                                .padding(10)
                                                .background(bg, in: RoundedRectangle(cornerRadius: 10))
                                            }
                                            .buttonStyle(.plain)
                                        }
                                        if submitted && !q.explanationVi.isEmpty {
                                            Text("Giải thích: \(q.explanationVi)")
                                                .font(.caption)
                                                .foregroundStyle(palette.textSecondary)
                                                .padding(.top, 2)
                                        }
                                    }
                                    .kotoCard(palette, cornerRadius: 14, padding: 12)
                                }

                                if !submitted {
                                    Button {
                                        submitted = true
                                        let score = d.questions.enumerated().reduce(0) { acc, pair in
                                            acc + (Int32(answers[pair.offset] ?? -1) == pair.element.correctIndex ? 1 : 0)
                                        }
                                        Task {
                                            await vm.submitReadingScore(
                                                readingId: d.id,
                                                score: Int32(score),
                                                total: Int32(d.questions.count)
                                            )
                                        }
                                    } label: {
                                        Text("Chấm điểm")
                                            .font(.headline)
                                            .foregroundStyle(palette.onPrimary)
                                            .frame(maxWidth: .infinity)
                                            .padding(.vertical, 12)
                                            .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 12))
                                    }
                                    .buttonStyle(.plain)
                                    .disabled(answers.count < d.questions.count)
                                } else {
                                    let score = d.questions.enumerated().reduce(0) { acc, pair in
                                        acc + (Int32(answers[pair.offset] ?? -1) == pair.element.correctIndex ? 1 : 0)
                                    }
                                    HStack {
                                        Text("Kết quả: \(score)/\(d.questions.count)")
                                            .font(.headline.bold())
                                            .foregroundStyle(palette.good.color)
                                        Spacer()
                                        Button("Làm lại") {
                                            answers = [:]
                                            submitted = false
                                        }
                                        .buttonStyle(.bordered)
                                        .controlSize(.small)
                                    }
                                }
                            }
                        }
                        .padding(16)
                    }
                    .background(palette.background.ignoresSafeArea())
                } else {
                    Text("Không tìm thấy bài đọc hiểu.")
                        .foregroundStyle(palette.textMuted)
                }
            }
            .navigationTitle("Đọc hiểu Dokkai")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .task {
                detail = await vm.fetchReadingPassageDetail(id: readingId)
                loading = false
            }
            .sheet(item: $quickLookupTarget) { target in
                QuickLookupSheetView(initialQuery: target.query)
                    .environmentObject(vm)
            }
        }
    }
}

private struct KanaMiniQuizSheetView: View {
    let script: String
    let items: [KanaItem]

    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.dismiss) private var dismiss
    @Environment(\.colorScheme) private var colorScheme

    private struct KanaQuestion {
        let target: KanaItem
        let options: [String]
    }

    @State private var questions: [KanaQuestion] = []
    @State private var index = 0
    @State private var selected: String?
    @State private var score = 0

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

        NavigationStack {
            VStack(spacing: 18) {
                if index < questions.count {
                    let q = questions[index]
                    HStack {
                        Text("Câu \(index + 1)/\(questions.count)")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.textMuted)
                        Spacer()
                        Text("Đúng: \(score)")
                            .font(.caption.weight(.bold))
                            .foregroundStyle(palette.good.color)
                    }

                    VStack(spacing: 10) {
                        Text(q.target.kana)
                            .font(.system(size: 64, weight: .bold))
                            .foregroundStyle(palette.textPrimary)
                        Button {
                            vm.tts.speak(q.target.kana, slow: false)
                        } label: {
                            Label("Nghe phát âm", systemImage: "speaker.wave.2.fill")
                                .font(.caption.weight(.semibold))
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.small)
                    }
                    .frame(maxWidth: .infinity)
                    .kotoCard(palette, cornerRadius: 18, padding: 24)

                    LazyVGrid(columns: [GridItem(.flexible()), GridItem(.flexible())], spacing: 10) {
                        ForEach(q.options, id: \.self) { opt in
                            let isRight = opt == q.target.romaji
                            let isSel = selected == opt
                            Button {
                                guard selected == nil else { return }
                                selected = opt
                                if isRight { score += 1 }
                                vm.tts.speak(q.target.kana, slow: false)
                            } label: {
                                Text(opt)
                                    .font(.title3.bold())
                                    .foregroundStyle(palette.textPrimary)
                                    .frame(maxWidth: .infinity)
                                    .padding(.vertical, 16)
                                    .background(
                                        selected == nil ? palette.surface :
                                            (isRight ? palette.good.container : (isSel ? palette.again.container : palette.surface)),
                                        in: RoundedRectangle(cornerRadius: 14)
                                    )
                                    .overlay(
                                        RoundedRectangle(cornerRadius: 14)
                                            .stroke(selected == nil ? palette.border : (isRight ? palette.good.color : palette.border), lineWidth: 1.2)
                                    )
                            }
                            .buttonStyle(.plain)
                        }
                    }

                    if selected != nil {
                        Button(index + 1 < questions.count ? "Chữ tiếp theo →" : "Xem kết quả") {
                            index += 1
                            selected = nil
                        }
                        .buttonStyle(.borderedProminent)
                    }
                    Spacer()
                } else {
                    Spacer()
                    Image(systemName: "star.circle.fill")
                        .font(.system(size: 52))
                        .foregroundStyle(palette.favorite)
                    Text("Hoàn thành Mini-Quiz! Đúng \(score)/\(questions.count)")
                        .font(.title3.bold())
                        .foregroundStyle(palette.textPrimary)
                    Button("Chơi lại") {
                        buildQuiz()
                    }
                    .buttonStyle(.borderedProminent)
                    Spacer()
                }
            }
            .padding(16)
            .background(palette.background.ignoresSafeArea())
            .navigationTitle("Mini-Quiz \(script == "katakana" ? "Katakana" : "Hiragana")")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) {
                    Button("Đóng") { dismiss() }
                }
            }
            .onAppear {
                buildQuiz()
            }
        }
    }

    private func buildQuiz() {
        let pool = items.shuffled()
        let picked = Array(pool.prefix(10))
        let allRomaji = Array(Set(items.map(\.romaji)))
        questions = picked.map { target in
            let distractors = allRomaji.filter { $0 != target.romaji }.shuffled().prefix(3)
            var opts = Array(distractors)
            opts.append(target.romaji)
            opts.shuffle()
            return KanaQuestion(target: target, options: opts)
        }
        index = 0
        selected = nil
        score = 0
    }
}
