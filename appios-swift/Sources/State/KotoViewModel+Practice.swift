import Foundation

extension KotoViewModel {
    // MARK: - Practice: Flashcards

    func loadFlashcardDeck() async {
        guard let repo = repository else { return }
        flashcardLoadGen &+= 1
        let gen = flashcardLoadGen
        do {
            let jlpt = practiceJlptFilter == "ALL" ? "" : practiceJlptFilter
            var cards = try await repo.getDueCardsByLevel(
                jlptLevel: jlpt,
                lessonFilter: practiceLessonFilter,
                newLimit: Int32(settings.newCardsPerDay),
                totalLimit: 60
            )
            if cards.isEmpty && practiceLessonFilter > 0 {
                cards = try await repo.getLessonPracticeCards(lesson: practiceLessonFilter, limit: 60)
            }
            guard gen == flashcardLoadGen && !Task.isCancelled else { return }
            self.flashcardDeck = cards
            self.flashcardIndex = 0
            self.isCardFlipped = false
            self.cardShownAt = Date()
            let undoable = await repo.canUndoReview()
            guard gen == flashcardLoadGen && !Task.isCancelled else { return }
            self.canUndoReview = undoable
            await refreshCurrentSchedulePreview()
        } catch {
            if gen == flashcardLoadGen && !Task.isCancelled {
                showToast("Không thể tải bộ thẻ: \(error.localizedDescription)")
            }
        }
    }

    func flipCurrentCard() {
        guard let card = currentFlashcard else { return }
        isCardFlipped = true
        if settings.autoSpeakOnFlip {
            let speech = card.hiragana.isEmpty ? card.kanji : card.hiragana
            tts.speak(speech, slow: false)
        }
    }

    func submitFlashcardRating(_ rating: ReviewRating) async {
        guard let repo = repository, let card = currentFlashcard, !isSubmittingFlashcard else { return }
        isSubmittingFlashcard = true
        defer { isSubmittingFlashcard = false }
        let elapsedMs = max(200, Int64(Date().timeIntervalSince(cardShownAt) * 1000))
        do {
            _ = try await repo.submitReview(vocabId: card.id, rating: rating, durationMs: elapsedMs)
            sessionReviewedCount += 1
            if rating == .again && flashcardDeck.count > 1 {
                // Re-queue forgotten card a few positions ahead within the current session
                let reinsertIdx = min(flashcardDeck.count, flashcardIndex + 4)
                flashcardDeck.insert(card, at: reinsertIdx)
                lastRequeuedVocabId = card.id
            } else {
                lastRequeuedVocabId = nil
            }
            flashcardIndex += 1
            isCardFlipped = false
            cardShownAt = Date()
            canUndoReview = await repo.canUndoReview()
            await refreshCurrentSchedulePreview()
            await refreshStatsLight()
        } catch {
            showToast("Không thể lưu kết quả ôn tập.")
        }
    }

    func undoLastFlashcardReview() async {
        guard let repo = repository else { return }
        do {
            guard let undoneId = try await repo.undoLastReview() else {
                canUndoReview = false
                return
            }
            if let restored = try await repo.getVocabById(vocabId: undoneId) {
                let targetIdx = max(0, min(flashcardIndex, flashcardDeck.count))
                if lastRequeuedVocabId == undoneId,
                   let dupIdx = flashcardDeck[targetIdx...].firstIndex(where: { $0.id == undoneId }) {
                    flashcardDeck.remove(at: dupIdx)
                }
                lastRequeuedVocabId = nil
                flashcardDeck.insert(restored, at: targetIdx)
                flashcardIndex = targetIdx
                isCardFlipped = false
                cardShownAt = Date()
            }
            sessionReviewedCount = max(0, sessionReviewedCount - 1)
            canUndoReview = await repo.canUndoReview()
            await refreshCurrentSchedulePreview()
            await refreshStatsLight()
            showToast("Đã hoàn tác thẻ vừa ôn")
        } catch {
            showToast("Không thể hoàn tác.")
        }
    }

    func shuffleRemainingDeck() {
        guard flashcardIndex < flashcardDeck.count else { return }
        var remaining = Array(flashcardDeck[flashcardIndex...])
        remaining.shuffle()
        flashcardDeck.replaceSubrange(flashcardIndex..., with: remaining)
        isCardFlipped = false
        cardShownAt = Date()
        Task { await refreshCurrentSchedulePreview() }
        showToast("Đã trộn ngẫu nhiên các thẻ còn lại")
    }

    func toggleFavoriteCurrentCard() async {
        guard let repo = repository, let card = currentFlashcard else { return }
        do {
            let isFav = try await repo.toggleFavorite(vocabId: card.id)
            if flashcardIndex < flashcardDeck.count {
                var updated = flashcardDeck[flashcardIndex]
                updated.isFavorite = isFav
                flashcardDeck[flashcardIndex] = updated
            }
            await refreshStatsLight()
        } catch {
            showToast("Không thể cập nhật yêu thích.")
        }
    }

    func refreshCurrentSchedulePreview() async {
        guard let repo = repository, let card = currentFlashcard else {
            currentSchedulePreview = nil
            return
        }
        currentSchedulePreview = try? await repo.previewCardSchedule(vocabId: card.id)
    }

    func refreshStatsLight() async {
        guard let repo = repository else { return }
        let levelFilter = activeTargetLevelOption.coreLevelFilter
        if let newStats = try? await repo.getDashboardStats() {
            self.stats = newStats
            await repo.persistWidgetSnapshot(stats: newStats, settings: settings)
        }
        if let newPlan = try? await repo.getDailyPlanStatusForLevel(jlptLevel: levelFilter) {
            self.dailyPlan = newPlan
            self.grammarDueCount = newPlan.grammarDue
        }
        if let newProgress = try? await repo.getAllLevelProgress() {
            self.allLevelProgress = newProgress
        }
        if let newLessons = try? await repo.getLessonSummaries() {
            self.lessons = newLessons
        }
    }

    // MARK: - Practice: Quiz

    func loadQuiz() async {
        guard let repo = repository else { return }
        quizLoadGen &+= 1
        let gen = quizLoadGen
        do {
            let jlpt = practiceJlptFilter == "ALL" ? "" : practiceJlptFilter
            let qs = try await repo.generateQuizByLevel(
                jlptLevel: jlpt,
                lessonFilter: practiceLessonFilter,
                mode: quizMode.rawValue,
                count: 10
            )
            guard gen == quizLoadGen && !Task.isCancelled else { return }
            self.quizQuestions = qs
            self.quizIndex = 0
            self.quizSelectedOption = nil
            self.quizCorrectCount = 0
            if quizMode == .listening, let first = qs.first {
                tts.speak(first.prompt, slow: false, rateMultiplier: audioSpeed)
            }
        } catch {
            if gen == quizLoadGen && !Task.isCancelled {
                showToast("Không thể tạo bài trắc nghiệm.")
            }
        }
    }

    func answerQuizOption(_ idx: Int) async {
        guard quizSelectedOption == nil,
              quizIndex >= 0 && quizIndex < quizQuestions.count else { return }
        let q = quizQuestions[quizIndex]
        quizSelectedOption = idx
        let isCorrect = (Int32(idx) == q.correctIndex)
        if isCorrect { quizCorrectCount += 1 }
        if let repo = repository {
            _ = try? await repo.submitQuizAnswer(vocabId: q.vocabId, isCorrect: isCorrect, durationMs: 2500)
            await refreshStatsLight()
        }
    }

    func nextQuizQuestion() {
        quizIndex += 1
        quizSelectedOption = nil
        if quizMode == .listening, quizIndex < quizQuestions.count {
            tts.speak(quizQuestions[quizIndex].prompt, slow: false, rateMultiplier: audioSpeed)
        }
    }

    // MARK: - Practice: Active Recall Typing

    func loadTypingDeck() async {
        guard let repo = repository else { return }
        typingLoadGen &+= 1
        let gen = typingLoadGen
        do {
            let jlpt = practiceJlptFilter == "ALL" ? "" : practiceJlptFilter
            var cards = try await repo.getDueCardsByLevel(
                jlptLevel: jlpt,
                lessonFilter: practiceLessonFilter,
                newLimit: 15,
                totalLimit: 20
            )
            if cards.isEmpty && practiceLessonFilter > 0 {
                cards = try await repo.getLessonPracticeCards(lesson: practiceLessonFilter, limit: 20)
            }
            guard gen == typingLoadGen && !Task.isCancelled else { return }
            self.typingCards = cards
            self.typingIndex = 0
            self.typingInput = ""
            self.typingSubmitted = false
            self.typingWasCorrect = false
            self.typingCorrectCount = 0
        } catch {
            if gen == typingLoadGen && !Task.isCancelled {
                showToast("Không thể tải bài luyện gõ.")
            }
        }
    }

    func submitTypingAnswer() async {
        guard let card = currentTypingCard, !typingSubmitted else { return }
        let raw = typingInput.trimmingCharacters(in: .whitespacesAndNewlines)
        let kana = romajiToKana(input: raw).trimmingCharacters(in: .whitespacesAndNewlines)
        let targetHira = card.hiragana.trimmingCharacters(in: .whitespacesAndNewlines)
        let targetKanji = card.kanji.trimmingCharacters(in: .whitespacesAndNewlines)
        let targetRomaji = card.romaji.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()

        let matched = (!raw.isEmpty) && (
            checkTypingAnswer(userInput: kana, expectedKanji: targetKanji, expectedHiragana: targetHira) ||
            checkTypingAnswer(userInput: raw, expectedKanji: targetKanji, expectedHiragana: targetHira) ||
            (!targetRomaji.isEmpty && raw.lowercased() == targetRomaji)
        )
        typingSubmitted = true
        typingWasCorrect = matched
        if matched { typingCorrectCount += 1 }
        tts.speak(targetHira.isEmpty ? targetKanji : targetHira, slow: false)

        if let repo = repository {
            _ = try? await repo.submitQuizAnswer(vocabId: card.id, isCorrect: matched, durationMs: 3000)
            await refreshStatsLight()
        }
    }

    func nextTypingCard() {
        typingIndex += 1
        typingInput = ""
        typingSubmitted = false
        typingWasCorrect = false
    }


    // MARK: - JLPT Mock Exam & Placement Test

    func generateMockExam(level: String, preset: String) async -> ExamSession? {
        guard let repo = repository else { return nil }
        do {
            return try await repo.generateJlptMockExam(jlptLevel: level, preset: preset)
        } catch {
            showToast("Không thể tạo đề thi thử: \(error.localizedDescription)")
            return nil
        }
    }

    func evaluateMockExam(level: String, preset: String = "quick", questions: [ExamQuestion], selectedIndices: [Int32]) async -> ExamResult? {
        guard let repo = repository else { return nil }
        do {
            let result = try await repo.gradeJlptMockExam(
                level: level,
                preset: preset,
                questions: questions,
                selectedIndices: selectedIndices
            )
            if let hist = try? await repo.getExamHistory(jlptLevel: "", limit: 20) {
                self.examHistory = hist
            }
            if let progress = try? await repo.getAllLevelProgress() {
                self.allLevelProgress = progress
            }
            return result
        } catch {
            showToast("Không thể chấm và lưu kết quả thi thử: \(error.localizedDescription)")
            return await repo.evaluateJlptMockExam(level: level, questions: questions, selectedIndices: selectedIndices)
        }
    }

    func generatePlacementTestQuestions() async -> [ExamQuestion] {
        guard let repo = repository else { return [] }
        do {
            return try await repo.generatePlacementTest()
        } catch {
            showToast("Không thể tạo bài kiểm tra đầu vào.")
            return []
        }
    }

    func evaluatePlacement(questions: [ExamQuestion], selectedIndices: [Int32]) async -> PlacementResult? {
        guard let repo = repository else { return nil }
        return await repo.evaluatePlacementTest(questions: questions, selectedIndices: selectedIndices)
    }

    func applyPlacementResult(_ result: PlacementResult) async {
        guard let repo = repository else { return }
        try? await repo.setSetting(key: "target_jlpt_level", value: result.recommendedLevel)
        try? await repo.setSetting(key: "onboarding_done", value: "1")
        await refreshAllData()
        let opt = TargetJlptOption(rawValue: result.recommendedLevel.uppercased()) ?? .n5
        practiceJlptFilter = opt.coreLevelFilter.isEmpty ? "ALL" : opt.coreLevelFilter
        showToast("Đã cập nhật lộ trình gợi ý: \(result.recommendedLevel)")
    }

    func addWrongExamItemsToSrs(vocabIds: [String], grammarIds: [String]) async {
        guard let repo = repository else { return }
        var added = 0
        for id in Set(vocabIds) where !id.isEmpty {
            if (try? await repo.submitReview(vocabId: id, rating: .again, durationMs: 500)) != nil {
                added += 1
            }
        }
        for id in Set(grammarIds) where !id.isEmpty {
            if (try? await repo.submitGrammarReview(grammarId: id, rating: .again, durationMs: 500)) != nil {
                added += 1
            }
        }
        await refreshStatsLight()
        showToast(added > 0 ? "Đã thêm \(added) mục cần ôn lại vào SRS!" : "Không có mục mới để thêm.")
    }

}
