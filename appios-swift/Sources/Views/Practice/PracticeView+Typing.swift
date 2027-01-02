import SwiftUI

extension PracticeView {

    @ViewBuilder
    func typingContent(palette: KotoPalette) -> some View {
        if let card = vm.currentTypingCard {
            let total = vm.typingCards.count
            let liveKana = romajiToKana(input: vm.typingInput)

            HStack {
                Text("Câu \(vm.typingIndex + 1) / \(total)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.textMuted)
                Spacer()
                Text("Đúng: \(vm.typingCorrectCount)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.good.color)
            }

            VStack(spacing: 12) {
                if !card.level.isEmpty {
                    JlptBadge(level: card.level)
                }
                Text("Gõ cách đọc tiếng Nhật cho từ sau:")
                    .font(.caption)
                    .foregroundStyle(palette.textMuted)
                Text(card.meaning)
                    .font(.title2.bold())
                    .foregroundStyle(palette.textPrimary)
                    .multilineTextAlignment(.center)
                if !card.hanviet.isEmpty {
                    Text("Gợi ý Hán Việt: \(card.hanviet)")
                        .font(.caption.weight(.semibold))
                        .foregroundStyle(palette.primary)
                }
                if !card.kanji.isEmpty && card.kanji != card.hiragana {
                    Text(card.kanji)
                        .font(.title.bold())
                        .foregroundStyle(palette.textSecondary)
                }
            }
            .frame(maxWidth: .infinity, minHeight: 170)
            .kotoCard(palette, cornerRadius: 18, padding: 20)

            VStack(alignment: .leading, spacing: 8) {
                TextField("Nhập Romaji hoặc Hiragana (vd: taberu)...", text: $vm.typingInput)
                    .textInputAutocapitalization(.never)
                    .autocorrectionDisabled()
                    .padding(12)
                    .background(palette.surface, in: RoundedRectangle(cornerRadius: 12))
                    .overlay(RoundedRectangle(cornerRadius: 12).stroke(palette.borderStrong, lineWidth: 1))
                    .disabled(vm.typingSubmitted)
                    .onSubmit {
                        Task { await vm.submitTypingAnswer() }
                    }

                if !vm.typingInput.isEmpty {
                    HStack(spacing: 6) {
                        Text("Chuyển sang Kana:")
                            .font(.caption)
                            .foregroundStyle(palette.textMuted)
                        Text(liveKana)
                            .font(.subheadline.bold())
                            .foregroundStyle(palette.primary)
                    }
                }
            }

            if !vm.typingSubmitted {
                Button {
                    Task { await vm.submitTypingAnswer() }
                } label: {
                    Text("Kiểm tra")
                        .font(.headline)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 13)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 12))
                }
                .buttonStyle(.plain)
                .disabled(vm.typingInput.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
            } else {
                let resultColors = vm.typingWasCorrect ? palette.good : palette.again
                VStack(alignment: .leading, spacing: 6) {
                    HStack {
                        Image(systemName: vm.typingWasCorrect ? "checkmark.circle.fill" : "xmark.circle.fill")
                        Text(vm.typingWasCorrect ? "Chính xác!" : "Chưa chính xác")
                            .fontWeight(.bold)
                        Spacer()
                        Button {
                            vm.tts.speak(card.hiragana.isEmpty ? card.kanji : card.hiragana, slow: false)
                        } label: {
                            Image(systemName: "speaker.wave.2.fill")
                        }
                    }
                    .foregroundStyle(resultColors.onContainer)

                    Text("Đáp án: \(card.kanji.isEmpty ? card.hiragana : "\(card.kanji) (\(card.hiragana))")")
                        .font(.subheadline.weight(.semibold))
                        .foregroundStyle(resultColors.onContainer)
                    if !card.romaji.isEmpty {
                        Text("Romaji: \(card.romaji)")
                            .font(.caption)
                            .foregroundStyle(resultColors.onContainer.opacity(0.85))
                    }
                }
                .padding(14)
                .frame(maxWidth: .infinity, alignment: .leading)
                .background(resultColors.container, in: RoundedRectangle(cornerRadius: 12))

                Button {
                    vm.nextTypingCard()
                } label: {
                    Text(vm.typingIndex + 1 < total ? "Từ tiếp theo →" : "Xem tổng kết")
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
                Image(systemName: "keyboard.badge.ellipsis")
                    .font(.system(size: 44))
                    .foregroundStyle(palette.primary)
                Text(vm.typingCards.isEmpty ? "Chưa có thẻ luyện gõ trong bộ lọc này" : "Hoàn thành! Đúng \(vm.typingCorrectCount)/\(vm.typingCards.count)")
                    .font(.title3.bold())
                    .foregroundStyle(palette.textPrimary)
                Button("Luyện bộ gõ mới") {
                    Task { await vm.loadTypingDeck() }
                }
                .buttonStyle(.borderedProminent)
                .tint(palette.primaryButton)
            }
            .frame(maxWidth: .infinity)
            .kotoCard(palette, cornerRadius: 18, padding: 24)
        }
    }

}
