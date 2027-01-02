import SwiftUI

extension PracticeView {
    // MARK: - JLPT Mock Exam Sub-Screen

    func startMockExam() async {
        guard let session = await vm.generateMockExam(level: examLevel, preset: examPreset) else { return }
        examSession = session
        examIndex = 0
        examAnswers = Array(repeating: -1, count: session.questions.count)
        examEndDate = Date().addingTimeInterval(TimeInterval(session.durationSecs))
        examRemainingSecs = Int(session.durationSecs)
        examResult = nil
        examAddedWrongToSrs = false
        if let first = session.questions.first, !first.audioText.isEmpty {
            vm.tts.speak(first.audioText, slow: false, rateMultiplier: vm.audioSpeed)
        }
    }

    func finishMockExam() async {
        guard let session = examSession, examResult == nil else { return }
        examEndDate = nil
        examResult = await vm.evaluateMockExam(
            level: session.level,
            preset: session.preset,
            questions: session.questions,
            selectedIndices: examAnswers
        )
    }

    func cancelMockExam() {
        examEndDate = nil
        examSession = nil
        examIndex = 0
        examAnswers = []
        examRemainingSecs = 0
        examResult = nil
        examAddedWrongToSrs = false
    }

    static func formatCountdown(_ secs: Int) -> String {
        String(format: "%02d:%02d", max(0, secs) / 60, max(0, secs) % 60)
    }

    @ViewBuilder
    func mockExamContent(palette: KotoPalette) -> some View {
        if let res = examResult {
            VStack(spacing: 14) {
                Image(systemName: res.passed ? "rosette" : "doc.text.magnifyingglass")
                    .font(.system(size: 48))
                    .foregroundStyle(res.passed ? palette.good.color : palette.again.color)
                Text(res.passed ? "ĐẠT JLPT \(res.level)!" : "Chưa đạt JLPT \(res.level)")
                    .font(.title2.bold())
                    .foregroundStyle(res.passed ? palette.good.color : palette.again.color)
                Text("Điểm: \(res.score100)/100 (\(res.totalCorrect)/\(res.totalQuestions) câu đúng)")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)

                VStack(spacing: 8) {
                    ForEach(res.sections) { sec in
                        HStack {
                            Text(sec.labelVi)
                                .font(.subheadline.weight(.semibold))
                                .foregroundStyle(palette.textPrimary)
                            Spacer()
                            Text("\(sec.correct)/\(sec.total) (\(sec.scorePct)%)")
                                .font(.caption.weight(.bold))
                                .foregroundStyle(sec.passedSection ? palette.good.color : palette.again.color)
                            Image(systemName: sec.passedSection ? "checkmark.circle.fill" : "exclamationmark.triangle.fill")
                                .font(.caption)
                                .foregroundStyle(sec.passedSection ? palette.good.color : palette.again.color)
                        }
                        .padding(10)
                        .background(palette.background, in: RoundedRectangle(cornerRadius: 10))
                    }
                }

                let wrongTotal = res.wrongVocabIds.count + res.wrongGrammarIds.count
                if wrongTotal > 0 {
                    Button {
                        guard !examAddedWrongToSrs else { return }
                        examAddedWrongToSrs = true
                        Task {
                            await vm.addWrongExamItemsToSrs(
                                vocabIds: res.wrongVocabIds,
                                grammarIds: res.wrongGrammarIds
                            )
                        }
                    } label: {
                        Label(
                            examAddedWrongToSrs ? "Đã thêm vào SRS" : "+ Thêm \(wrongTotal) câu sai vào SRS",
                            systemImage: examAddedWrongToSrs ? "checkmark.circle.fill" : "plus.circle.fill"
                        )
                        .font(.subheadline.weight(.semibold))
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 10)
                    }
                    .buttonStyle(.bordered)
                    .disabled(examAddedWrongToSrs)
                }

                Button("Thi đề mới") {
                    cancelMockExam()
                }
                .buttonStyle(.borderedProminent)
                .tint(palette.primaryButton)
            }
            .frame(maxWidth: .infinity)
            .kotoCard(palette, cornerRadius: 18, padding: 18)
        } else if let session = examSession, examIndex < session.questions.count {
            let q = session.questions[examIndex]
            let total = session.questions.count

            HStack {
                Text("Câu \(examIndex + 1)/\(total) · \(q.section.uppercased())")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.textMuted)
                Spacer()
                Label(Self.formatCountdown(examRemainingSecs), systemImage: "timer")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(examRemainingSecs < 60 ? palette.again.color : palette.primary)
            }

            HStack(spacing: 10) {
                Button("Hủy bài", role: .destructive) {
                    examShowCancelConfirm = true
                }
                .buttonStyle(.bordered)
                .controlSize(.small)

                Spacer()

                Button("Nộp sớm") {
                    examShowSubmitConfirm = true
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }

            ProgressView(value: Double(examIndex + 1) / Double(max(1, total)))
                .tint(palette.primary)

            VStack(alignment: .leading, spacing: 10) {
                if !q.passageContext.isEmpty {
                    Text(q.passageContext)
                        .font(.footnote)
                        .foregroundStyle(palette.textSecondary)
                        .padding(10)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .background(palette.background, in: RoundedRectangle(cornerRadius: 10))
                }
                if !q.audioText.isEmpty {
                    HStack(spacing: 8) {
                        Button {
                            vm.tts.speak(q.audioText, slow: false, rateMultiplier: vm.audioSpeed)
                        } label: {
                            Label("Nghe Choukai", systemImage: "speaker.wave.3.fill")
                                .font(.caption.weight(.semibold))
                        }
                        .buttonStyle(.borderedProminent)
                        .tint(palette.primaryButton)
                        .controlSize(.small)

                        Button {
                            vm.audioSpeed = (vm.audioSpeed < 0.9) ? 1.0 : 0.75
                        } label: {
                            Text(vm.audioSpeed < 0.9 ? "0.75x" : "1.0x")
                                .font(.caption.weight(.bold))
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.small)
                    }
                }
                Text(q.prompt)
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .kotoCard(palette)

            VStack(spacing: 10) {
                ForEach(Array(q.options.enumerated()), id: \.offset) { idx, opt in
                    let selected = examAnswers.count > examIndex && examAnswers[examIndex] == Int32(idx)
                    Button {
                        if examAnswers.count > examIndex {
                            examAnswers[examIndex] = Int32(idx)
                        }
                    } label: {
                        HStack {
                            Text(opt)
                                .font(.subheadline.weight(.medium))
                                .foregroundStyle(palette.textPrimary)
                                .multilineTextAlignment(.leading)
                            Spacer()
                            if selected {
                                Image(systemName: "checkmark.circle.fill")
                                    .foregroundStyle(palette.primary)
                            }
                        }
                        .padding(13)
                        .background(selected ? palette.primaryContainer : palette.surface, in: RoundedRectangle(cornerRadius: 12))
                        .overlay(RoundedRectangle(cornerRadius: 12).stroke(selected ? palette.primary : palette.border, lineWidth: 1.2))
                    }
                    .buttonStyle(.plain)
                }
            }

            HStack(spacing: 10) {
                Button("← Trước") {
                    examIndex = max(0, examIndex - 1)
                }
                .buttonStyle(.bordered)
                .disabled(examIndex == 0)

                Spacer()

                if examIndex + 1 < total {
                    Button("Câu tiếp →") {
                        examIndex += 1
                        let nextQ = session.questions[examIndex]
                        if !nextQ.audioText.isEmpty {
                            vm.tts.speak(nextQ.audioText, slow: false, rateMultiplier: vm.audioSpeed)
                        }
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(palette.primaryButton)
                } else {
                    Button("Nộp bài") {
                        Task { await finishMockExam() }
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(palette.primaryButton)
                }
            }
        } else {
            VStack(alignment: .leading, spacing: 14) {
                Text("Thi thử JLPT (4 phần)")
                    .font(.title3.bold())
                    .foregroundStyle(palette.textPrimary)
                Text("Gồm Từ vựng/Kanji, Ngữ pháp, Đọc hiểu Dokkai và Nghe hiểu Choukai (AVSpeech). Đạt khi tổng ≥60% và mỗi phần ≥32%.")
                    .font(.footnote)
                    .foregroundStyle(palette.textMuted)

                HStack(spacing: 8) {
                    ForEach(examLevels, id: \.self) { lvl in
                        let active = examLevel == lvl
                        Button {
                            examLevel = lvl
                        } label: {
                            Text(lvl)
                                .font(.caption.weight(.bold))
                                .foregroundStyle(active ? palette.onPrimary : palette.textSecondary)
                                .frame(maxWidth: .infinity)
                                .padding(.vertical, 8)
                                .background(active ? palette.primaryButton : palette.surfaceVariant, in: Capsule())
                        }
                        .buttonStyle(.plain)
                    }
                }

                Picker("Thời lượng", selection: $examPreset) {
                    Text("Nhanh (20 câu · 15p)").tag("quick")
                    Text("Đầy đủ (40 câu · 35p)").tag("full")
                }
                .pickerStyle(.segmented)

                Button {
                    Task { await startMockExam() }
                } label: {
                    Label("Bắt đầu thi thử \(examLevel)", systemImage: "play.fill")
                        .font(.headline)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 13)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 14))
                }
                .buttonStyle(.plain)
            }
            .kotoCard(palette, cornerRadius: 18, padding: 18)
        }
    }
}
