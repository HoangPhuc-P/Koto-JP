import Foundation

extension KotoViewModel {
    // MARK: - Courses: Kanji FSRS (N5–N1)

    func loadKanjiByLevel() async {
        guard let repo = repository else { return }
        kanjiLoadGen &+= 1
        let gen = kanjiLoadGen
        let level = kanjiLevelFilter.uppercased()
        isLoadingKanji = true
        defer {
            if gen == kanjiLoadGen {
                isLoadingKanji = false
            }
        }
        let items = (try? await repo.listKanjiByLevel(jlptLevel: level, limit: 1500)) ?? []
        guard gen == kanjiLoadGen && !Task.isCancelled else { return }
        self.kanjiEntries = items
    }

    func loadDueKanjiCards(level: String) async -> [KanjiCardEntry] {
        guard let repo = repository else { return [] }
        let filter = level == "ALL" ? "" : level.uppercased()
        return (try? await repo.getDueKanjiCards(jlptLevel: filter, newLimit: 15, totalLimit: 40)) ?? []
    }

    func submitKanjiReview(
        kanjiChar: String,
        rating: ReviewRating,
        strokeScore: Int32,
        durationMs: Int64
    ) async -> KanjiCardEntry? {
        guard let repo = repository else { return nil }
        do {
            let updated = try await repo.submitKanjiReview(
                kanjiChar: kanjiChar,
                rating: rating,
                strokeScore: strokeScore,
                durationMs: durationMs
            )
            if let idx = kanjiEntries.firstIndex(where: { $0.info.character == kanjiChar }) {
                kanjiEntries[idx] = updated
            }
            await refreshStatsLight()
            return updated
        } catch {
            showToast("Không thể lưu kết quả ôn Kanji.")
            return nil
        }
    }

    // MARK: - Courses: Vocab, Grammar, Kana

    func loadLessonWords(lesson: Int32) async -> [VocabEntry] {
        guard let repo = repository else { return [] }
        if lesson == 0 {
            return (try? await repo.getCustomVocabCards(limit: 300)) ?? []
        }
        return (try? await repo.searchVocab(query: "", lessonFilter: lesson, statusFilter: 0, limit: 300)) ?? []
    }

    func toggleVocabFavorite(_ vocabId: String) async -> Bool? {
        guard let repo = repository else { return nil }
        let result = try? await repo.toggleFavorite(vocabId: vocabId)
        await refreshStatsLight()
        return result
    }

    func toggleVocabMastered(_ vocabId: String) async -> Bool? {
        guard let repo = repository else { return nil }
        let result = try? await repo.toggleMastered(vocabId: vocabId)
        await refreshStatsLight()
        return result
    }

    func scheduleGrammarSearch() {
        grammarSearchTask?.cancel()
        grammarSearchTask = Task {
            try? await Task.sleep(nanoseconds: 160_000_000)
            guard !Task.isCancelled else { return }
            await searchGrammarNow()
        }
    }

    func searchGrammarNow() async {
        guard let repo = repository else { return }
        grammarSearchTask?.cancel()
        grammarSearchGen &+= 1
        let gen = grammarSearchGen
        let lvl = grammarLevelFilter == "ALL" ? "" : grammarLevelFilter
        let list = (try? await repo.searchGrammar(query: grammarQuery, levelFilter: lvl, limit: 500)) ?? []
        guard gen == grammarSearchGen && !Task.isCancelled else { return }
        self.grammarEntries = list
    }

    func toggleGrammarMastered(_ grammarId: String) async {
        guard let repo = repository else { return }
        if let mastered = try? await repo.toggleGrammarMastered(grammarId: grammarId) {
            if mastered {
                masteredGrammarIds.insert(grammarId)
            } else {
                masteredGrammarIds.remove(grammarId)
            }
        }
    }

    func generateGrammarQuizQuestions(level: String, mode: GrammarQuizModeOption = .meaning) async -> [QuizQuestion] {
        guard let repo = repository else { return [] }
        let filter = level == "ALL" ? "" : level
        return (try? await repo.generateGrammarQuizByMode(jlptLevel: filter, mode: mode.rawValue, count: 10)) ?? []
    }

    // MARK: - Grammar FSRS v5 SRS

    func loadDueGrammarCards(level: String) async -> [GrammarCardEntry] {
        guard let repo = repository else { return [] }
        let filter = level == "ALL" ? "" : level
        return (try? await repo.getDueGrammarCards(jlptLevel: filter, newLimit: 10, totalLimit: 30)) ?? []
    }

    func previewGrammarSchedule(grammarId: String) async -> SchedulePreview? {
        guard let repo = repository else { return nil }
        return try? await repo.previewGrammarSchedule(grammarId: grammarId)
    }

    func submitGrammarReview(grammarId: String, rating: ReviewRating, durationMs: Int64) async {
        guard let repo = repository else { return }
        do {
            _ = try await repo.submitGrammarReview(grammarId: grammarId, rating: rating, durationMs: durationMs)
            if let masteredIds = try? await repo.listMasteredGrammarIds() {
                masteredGrammarIds = Set(masteredIds)
            }
            await refreshStatsLight()
        } catch {
            showToast("Không thể lưu kết quả ôn ngữ pháp.")
        }
    }

    // MARK: - Reading Comprehension (Dokkai)

    func loadReadingPassages() async {
        guard let repo = repository else { return }
        readingLoadGen &+= 1
        let gen = readingLoadGen
        let lvl = readingLevelFilter == "ALL" ? "" : readingLevelFilter
        let items = (try? await repo.listReadingPassages(jlptLevel: lvl, limit: 200)) ?? []
        guard gen == readingLoadGen && !Task.isCancelled else { return }
        self.readingPassages = items
    }

    func fetchReadingPassageDetail(id: String) async -> ReadingPassageDetail? {
        guard let repo = repository else { return nil }
        return try? await repo.getReadingPassage(readingId: id)
    }

    func submitReadingScore(readingId: String, score: Int32, total: Int32) async {
        guard let repo = repository else { return }
        do {
            try await repo.submitReadingResult(readingId: readingId, score: score, total: total)
            await loadReadingPassages()
            await refreshStatsLight()
        } catch {
            showToast("Không thể lưu kết quả đọc hiểu.")
        }
    }


    func loadKanaChart(script: String) {
        kanaScript = script
        kanaItems = listKanaChart(script: script)
    }

}
