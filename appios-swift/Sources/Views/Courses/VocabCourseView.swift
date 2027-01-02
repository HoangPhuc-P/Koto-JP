import SwiftUI

struct VocabCourseView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var selectedLessonSheet: LessonSheetSelection?

    private let vocabLevelTabs = ["N5", "N4", "N3", "N2", "N1", "CUSTOM"]

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)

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
        .sheet(item: $selectedLessonSheet) { sel in
            LessonWordsSheetView(lesson: sel.lesson, title: sel.title, level: sel.level)
                .environmentObject(vm)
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
                    .tint(palette.primaryButton)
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
}

private struct LessonSheetSelection: Identifiable {
    let lesson: Int32
    let title: String
    let level: String
    var id: Int32 { lesson }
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
                    .tint(palette.primaryButton)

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
