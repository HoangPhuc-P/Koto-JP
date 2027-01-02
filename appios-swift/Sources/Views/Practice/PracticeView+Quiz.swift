import SwiftUI

extension PracticeView {

    @ViewBuilder
    func quizContent(palette: KotoPalette) -> some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(QuizModeOption.allCases) { m in
                    let active = vm.quizMode == m
                    Button {
                        vm.quizMode = m
                        Task { await vm.loadQuiz() }
                    } label: {
                        Text(m.title)
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(active ? palette.onPrimaryContainer : palette.textMuted)
                            .padding(.horizontal, 12)
                            .padding(.vertical, 7)
                            .background(
                                active ? palette.primaryContainer : palette.surface,
                                in: Capsule()
                            )
                            .overlay(Capsule().stroke(active ? palette.primary : palette.border, lineWidth: 1))
                    }
                    .buttonStyle(.plain)
                }
            }
        }

        if vm.quizIndex < vm.quizQuestions.count {
            let q = vm.quizQuestions[vm.quizIndex]
            let total = vm.quizQuestions.count

            HStack {
                Text("Câu \(vm.quizIndex + 1) / \(total)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.textMuted)
                Spacer()
                Text("Đúng: \(vm.quizCorrectCount)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.good.color)
            }

            VStack(spacing: 14) {
                if vm.quizMode == .listening {
                    HStack(spacing: 10) {
                        Button {
                            vm.audioSpeed = (vm.audioSpeed < 0.9) ? 1.0 : 0.75
                        } label: {
                            Text(vm.audioSpeed < 0.9 ? "0.75x" : "1.0x")
                                .font(.caption.weight(.bold))
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.small)

                        Button {
                            vm.quizHideText.toggle()
                        } label: {
                            Label(vm.quizHideText ? "Hiện chữ" : "Ẩn chữ", systemImage: vm.quizHideText ? "eye.fill" : "eye.slash.fill")
                                .font(.caption.weight(.semibold))
                        }
                        .buttonStyle(.bordered)
                        .controlSize(.small)
                    }

                    Button {
                        vm.tts.speak(q.prompt, slow: false, rateMultiplier: vm.audioSpeed)
                    } label: {
                        VStack(spacing: 8) {
                            Image(systemName: "speaker.wave.3.fill")
                                .font(.system(size: 38))
                            Text("Chạm để nghe lại")
                                .font(.caption.weight(.semibold))
                        }
                        .foregroundStyle(palette.primary)
                        .padding(20)
                        .background(palette.primaryContainer, in: Circle())
                    }
                    .buttonStyle(.plain)

                    if !vm.quizHideText || vm.quizSelectedOption != nil {
                        Text(q.prompt)
                            .font(.headline)
                            .foregroundStyle(palette.textSecondary)
                    }
                } else {
                    Text(q.prompt)
                        .font(.system(size: 28, weight: .bold))
                        .foregroundStyle(palette.textPrimary)
                        .multilineTextAlignment(.center)
                }

                if !q.subPrompt.isEmpty {
                    Text(q.subPrompt)
                        .font(.subheadline)
                        .foregroundStyle(palette.textMuted)
                        .multilineTextAlignment(.center)
                }
            }
            .frame(maxWidth: .infinity, minHeight: 150)
            .kotoCard(palette, cornerRadius: 18, padding: 20)

            VStack(spacing: 10) {
                ForEach(Array(q.options.enumerated()), id: \.offset) { idx, option in
                    let isSelected = vm.quizSelectedOption == idx
                    let isCorrect = Int32(idx) == q.correctIndex
                    let bg: Color = {
                        guard vm.quizSelectedOption != nil else { return palette.surface }
                        if isCorrect { return palette.good.container }
                        if isSelected { return palette.again.container }
                        return palette.surface
                    }()
                    let border: Color = {
                        guard vm.quizSelectedOption != nil else { return palette.border }
                        if isCorrect { return palette.good.color }
                        if isSelected { return palette.again.color }
                        return palette.border
                    }()

                    Button {
                        Task { await vm.answerQuizOption(idx) }
                    } label: {
                        HStack {
                            Text(option)
                                .font(.subheadline.weight(.medium))
                                .foregroundStyle(palette.textPrimary)
                                .multilineTextAlignment(.leading)
                            Spacer()
                            if vm.quizSelectedOption != nil {
                                if isCorrect {
                                    Image(systemName: "checkmark.circle.fill")
                                        .foregroundStyle(palette.good.color)
                                } else if isSelected {
                                    Image(systemName: "xmark.circle.fill")
                                        .foregroundStyle(palette.again.color)
                                }
                            }
                        }
                        .padding(14)
                        .frame(maxWidth: .infinity)
                        .background(bg, in: RoundedRectangle(cornerRadius: 12))
                        .overlay(RoundedRectangle(cornerRadius: 12).stroke(border, lineWidth: 1.2))
                    }
                    .buttonStyle(.plain)
                    .disabled(vm.quizSelectedOption != nil)
                }
            }

            if vm.quizSelectedOption != nil {
                if !q.hint.isEmpty {
                    Text("Gợi ý: \(q.hint)")
                        .font(.caption)
                        .foregroundStyle(palette.textMuted)
                }
                Button {
                    vm.nextQuizQuestion()
                } label: {
                    Text(vm.quizIndex + 1 < total ? "Câu tiếp theo →" : "Xem kết quả")
                        .font(.headline)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 13)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 12))
                }
                .buttonStyle(.plain)
            }
        } else {
            VStack(spacing: 14) {
                Image(systemName: "trophy.fill")
                    .font(.system(size: 44))
                    .foregroundStyle(palette.favorite)
                Text(vm.quizQuestions.isEmpty ? "Chưa đủ từ để tạo trắc nghiệm" : "Kết quả: \(vm.quizCorrectCount) / \(vm.quizQuestions.count)")
                    .font(.title3.bold())
                    .foregroundStyle(palette.textPrimary)
                Button("Làm bộ trắc nghiệm mới") {
                    Task { await vm.loadQuiz() }
                }
                .buttonStyle(.borderedProminent)
                .tint(palette.primaryButton)
            }
            .frame(maxWidth: .infinity)
            .kotoCard(palette, cornerRadius: 18, padding: 24)
        }
    }

    // MARK: - Active Recall Typing Sub-Screen
}
