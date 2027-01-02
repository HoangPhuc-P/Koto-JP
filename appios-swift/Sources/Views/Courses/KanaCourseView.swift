import SwiftUI

struct KanaCourseView: View {
    @EnvironmentObject private var vm: KotoViewModel
    @Environment(\.colorScheme) private var colorScheme

    @State private var selectedKana: KanaItem?
    @State private var showKanaQuiz = false

    var body: some View {
        let palette = KotoPalette.forScheme(colorScheme)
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
                .tint(palette.primaryButton)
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
        .sheet(isPresented: $showKanaQuiz) {
            KanaMiniQuizSheetView(script: vm.kanaScript, items: vm.kanaItems)
                .environmentObject(vm)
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
                        .tint(palette.primaryButton)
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
                    .tint(palette.primaryButton)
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
