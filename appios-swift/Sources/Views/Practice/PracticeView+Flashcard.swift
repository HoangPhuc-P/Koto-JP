import SwiftUI

extension PracticeView {

    @ViewBuilder
    func flashcardContent(palette: KotoPalette) -> some View {
        if let card = vm.currentFlashcard {
            let total = vm.flashcardDeck.count
            let currentNum = min(vm.flashcardIndex + 1, total)

            // Header bar: progress + Undo + Shuffle
            HStack(spacing: 10) {
                Text("Thẻ \(currentNum) / \(total)")
                    .font(.caption.weight(.bold))
                    .foregroundStyle(palette.textMuted)
                Spacer()
                Button {
                    Task { await vm.undoLastFlashcardReview() }
                } label: {
                    Label("Hoàn tác", systemImage: "arrow.uturn.backward")
                        .font(.caption.weight(.semibold))
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
                .disabled(!vm.canUndoReview)

                Button {
                    vm.shuffleRemainingDeck()
                } label: {
                    Label("Trộn", systemImage: "shuffle")
                        .font(.caption.weight(.semibold))
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }

            ProgressView(value: total > 0 ? Double(currentNum) / Double(total) : 0)
                .tint(palette.primary)

            // Main Flashcard
            VStack(spacing: 16) {
                HStack {
                    if !card.level.isEmpty {
                        JlptBadge(level: card.level)
                    }
                    if card.lesson > 0 {
                        Text("Bài \(card.lesson)")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(palette.textMuted)
                    } else if card.lesson == 0 {
                        Text("Từ của tôi")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(palette.primary)
                    }
                    Spacer()
                    Button {
                        Task { await vm.toggleFavoriteCurrentCard() }
                    } label: {
                        Image(systemName: card.isFavorite ? "star.fill" : "star")
                            .font(.title3)
                            .foregroundStyle(card.isFavorite ? palette.favorite : palette.textMuted)
                    }
                    .buttonStyle(.plain)
                }

                Spacer(minLength: 8)

                // Front
                if vm.isCardFlipped {
                    FuriganaTextView(
                        surface: card.kanji.isEmpty ? card.hiragana : card.kanji,
                        reading: card.hiragana,
                        fontSize: 40,
                        alignment: .center
                    )
                } else {
                    Text(card.kanji.isEmpty ? card.hiragana : card.kanji)
                        .font(.system(size: 46, weight: .bold))
                        .foregroundStyle(palette.textPrimary)
                        .multilineTextAlignment(.center)
                }

                // Audio controls
                HStack(spacing: 12) {
                    let speech = card.hiragana.isEmpty ? card.kanji : card.hiragana
                    Button {
                        vm.tts.speak(speech, slow: false)
                    } label: {
                        Label("Nghe", systemImage: "speaker.wave.2.fill")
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

                if vm.isCardFlipped {
                    Divider()
                        .padding(.vertical, 4)

                    VStack(spacing: 8) {
                        if vm.settings.showRomaji && !card.romaji.isEmpty {
                            Text(card.romaji)
                                .font(.subheadline)
                                .foregroundStyle(palette.textMuted)
                        }
                        if !card.hanviet.isEmpty {
                            Text("Hán Việt: \(card.hanviet)")
                                .font(.footnote.weight(.bold))
                                .foregroundStyle(palette.primary)
                        }
                        Text(card.meaning)
                            .font(.title3.bold())
                            .foregroundStyle(palette.textPrimary)
                            .multilineTextAlignment(.center)

                        if !card.wordType.isEmpty {
                            Text(card.wordType)
                                .font(.caption)
                                .foregroundStyle(palette.textMuted)
                        }

                        if !card.exampleJp.isEmpty {
                            VStack(spacing: 4) {
                                Text(card.exampleJp)
                                    .font(.footnote.weight(.medium))
                                    .foregroundStyle(palette.textSecondary)
                                    .multilineTextAlignment(.center)
                                if !card.exampleVi.isEmpty {
                                    Text(card.exampleVi)
                                        .font(.caption)
                                        .foregroundStyle(palette.textMuted)
                                        .multilineTextAlignment(.center)
                                }
                            }
                            .padding(10)
                            .frame(maxWidth: .infinity)
                            .background(palette.background, in: RoundedRectangle(cornerRadius: 10))
                        }

                        if !card.note.isEmpty {
                            Text(card.note)
                                .font(.caption)
                                .foregroundStyle(palette.textMuted)
                                .multilineTextAlignment(.center)
                        }
                    }
                } else {
                    Text("Chạm nút bên dưới để lật thẻ xem nghĩa")
                        .font(.footnote)
                        .foregroundStyle(palette.textMuted)
                        .padding(.top, 12)
                }

                Spacer(minLength: 8)
            }
            .frame(maxWidth: .infinity, minHeight: 330)
            .kotoCard(palette, cornerRadius: 20, padding: 20)
            .onTapGesture {
                if !vm.isCardFlipped {
                    vm.flipCurrentCard()
                }
            }

            // Hide rating buttons until card is flipped!
            if !vm.isCardFlipped {
                Button {
                    withAnimation(.easeInOut(duration: 0.2)) {
                        vm.flipCurrentCard()
                    }
                } label: {
                    Text("Xem đáp án")
                        .font(.headline)
                        .foregroundStyle(palette.onPrimary)
                        .frame(maxWidth: .infinity)
                        .padding(.vertical, 14)
                        .background(palette.primaryButton, in: RoundedRectangle(cornerRadius: 14))
                }
                .buttonStyle(.plain)
            } else {
                let preview = vm.currentSchedulePreview
                HStack(spacing: 8) {
                    ratingButton(
                        title: "Quên",
                        interval: preview?.againLabel ?? "Học lại",
                        colors: palette.again,
                        rating: .again
                    )
                    ratingButton(
                        title: "Khó",
                        interval: preview?.hardLabel ?? "1 ngày",
                        colors: palette.hard,
                        rating: .hard
                    )
                    ratingButton(
                        title: "Tốt",
                        interval: preview?.goodLabel ?? "3 ngày",
                        colors: palette.good,
                        rating: .good
                    )
                    ratingButton(
                        title: "Dễ",
                        interval: preview?.easyLabel ?? "7 ngày",
                        colors: palette.easy,
                        rating: .easy
                    )
                }
            }
        } else {
            VStack(spacing: 14) {
                Image(systemName: "checkmark.circle.fill")
                    .font(.system(size: 48))
                    .foregroundStyle(palette.good.color)
                Text(vm.sessionReviewedCount > 0 ? "Hoàn thành phiên ôn tập!" : "Không có thẻ cần ôn trong bộ lọc này")
                    .font(.headline)
                    .foregroundStyle(palette.textPrimary)
                    .multilineTextAlignment(.center)
                Text("Bạn đã ôn \(vm.sessionReviewedCount) lượt trong phiên này. Hãy chọn bài học khác hoặc tải thêm thẻ mới.")
                    .font(.footnote)
                    .foregroundStyle(palette.textMuted)
                    .multilineTextAlignment(.center)
                HStack(spacing: 10) {
                    if vm.canUndoReview {
                        Button("Hoàn tác thẻ cuối") {
                            Task { await vm.undoLastFlashcardReview() }
                        }
                        .buttonStyle(.bordered)
                    }
                    Button("Tải thêm thẻ") {
                        Task { await vm.loadFlashcardDeck() }
                    }
                    .buttonStyle(.borderedProminent)
                    .tint(palette.primaryButton)
                }
            }
            .frame(maxWidth: .infinity)
            .kotoCard(palette, cornerRadius: 18, padding: 24)
        }
    }

    @ViewBuilder
    func ratingButton(title: String, interval: String, colors: KotoRatingColors, rating: ReviewRating) -> some View {
        Button {
            Task { await vm.submitFlashcardRating(rating) }
        } label: {
            VStack(spacing: 4) {
                Text(title)
                    .font(.subheadline.bold())
                Text(interval)
                    .font(.caption2.weight(.medium))
                    .lineLimit(1)
                    .minimumScaleFactor(0.75)
            }
            .foregroundStyle(colors.onContainer)
            .frame(maxWidth: .infinity)
            .padding(.vertical, 12)
            .background(colors.container, in: RoundedRectangle(cornerRadius: 12, style: .continuous))
            .overlay(
                RoundedRectangle(cornerRadius: 12, style: .continuous)
                    .stroke(colors.color.opacity(0.45), lineWidth: 1)
            )
        }
        .buttonStyle(.plain)
    }

    // MARK: - 4-Mode Quiz Sub-Screen
}
