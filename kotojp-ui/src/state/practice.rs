use super::{AppTab, KotoUiState, PracticeSubMode};
use crate::platform::PlatformBridge;
use kotojp_core::models::ReviewRating;
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::time::Instant;

impl KotoUiState {
    pub fn update_typing_input(&mut self, raw: String) {
        self.typing_input_kana = kotojp_core::romaji_to_kana(raw.clone());
        self.typing_input_raw = raw;
    }

    pub fn submit_typing_answer(&mut self, platform: &dyn PlatformBridge) {
        if self.typing_submitted {
            return;
        }
        let Some(card) = self.fc_queue.get(self.fc_index).cloned() else {
            return;
        };
        let user_kana = self.typing_input_kana.trim().to_string();
        let user_raw = self.typing_input_raw.trim().to_string();
        if user_kana.is_empty() && user_raw.is_empty() {
            return;
        }
        let target_hira = card.hiragana.trim().split('/').next().unwrap_or("").trim();
        let is_correct =
            user_kana == target_hira || user_raw == card.kanji.trim() || user_raw == target_hira;
        self.typing_submitted = true;
        self.typing_is_correct = is_correct;
        let duration_ms = self.fc_card_shown_at.elapsed().as_millis().min(120_000) as i64;
        let _ = self.core.submit_review(
            card.id,
            if is_correct {
                ReviewRating::Good
            } else {
                ReviewRating::Again
            },
            duration_ms,
        );
        self.fc_session_total += 1;
        if is_correct {
            self.fc_session_correct += 1;
        }
        self.fc_rating_history.push(is_correct);
        self.can_undo_fc = self.core.can_undo_review();
        let speak = if card.hiragana.is_empty() {
            &card.kanji
        } else {
            &card.hiragana
        };
        platform.speak_japanese(speak, 1.0);
        self.refresh_stats();
    }

    pub fn next_typing_card(&mut self) {
        if self.fc_index < self.fc_queue.len() {
            self.fc_index += 1;
        }
        self.typing_input_raw.clear();
        self.typing_input_kana.clear();
        self.typing_submitted = false;
        self.typing_is_correct = false;
        self.fc_card_shown_at = Instant::now();
        self.refresh_fc_preview();
        self.refresh_fc_note();
    }

    pub fn refresh_fc_note(&mut self) {
        self.fc_current_note = self
            .fc_queue
            .get(self.fc_index)
            .and_then(|c| self.core.get_user_note(c.id.clone()).ok())
            .unwrap_or_default();
    }

    pub fn set_practice_level_filter(
        &mut self,
        level: &str,
        platform: Option<&dyn PlatformBridge>,
    ) {
        self.practice_level_filter = level.to_string();
        self.fc_lesson_filter = -1;
        self.quiz_lesson_filter = -1;
        self.start_flashcard_session(-1);
        let qm = self.quiz_mode.clone();
        self.start_quiz_session(&qm, platform);
    }

    pub fn start_flashcard_session(&mut self, lesson_filter: i32) {
        self.fc_lesson_filter = lesson_filter;
        self.fc_lesson_picker_open = false;
        let _ = self.core.clear_review_undo();
        self.fc_queue = self
            .core
            .get_due_cards_by_level(
                self.practice_level_filter.clone(),
                lesson_filter,
                self.new_cards_per_day,
                40,
            )
            .unwrap_or_default();
        self.fc_index = 0;
        self.fc_flipped = false;
        self.typing_input_raw.clear();
        self.typing_input_kana.clear();
        self.typing_submitted = false;
        self.typing_is_correct = false;
        self.fc_card_shown_at = Instant::now();
        self.fc_session_correct = 0;
        self.fc_session_total = 0;
        self.fc_rating_history.clear();
        self.can_undo_fc = false;
        self.refresh_fc_preview();
        self.refresh_fc_note();
    }

    pub fn start_lesson_practice_session(&mut self, lesson: i32) {
        self.fc_lesson_filter = lesson;
        self.fc_lesson_picker_open = false;
        let _ = self.core.clear_review_undo();
        let due = self.core.get_due_cards(lesson, 20, 40).unwrap_or_default();
        self.fc_queue = if due.is_empty() {
            self.core
                .get_lesson_practice_cards(lesson, 40)
                .unwrap_or_default()
        } else {
            due
        };
        self.fc_index = 0;
        self.fc_flipped = false;
        self.typing_input_raw.clear();
        self.typing_input_kana.clear();
        self.typing_submitted = false;
        self.typing_is_correct = false;
        self.fc_card_shown_at = Instant::now();
        self.fc_session_correct = 0;
        self.fc_session_total = 0;
        self.fc_rating_history.clear();
        self.can_undo_fc = false;
        self.refresh_fc_preview();
        self.refresh_fc_note();
        self.practice_mode = PracticeSubMode::Flashcard;
        self.active_tab = AppTab::Practice;
    }

    pub fn start_leech_flashcard_session(&mut self) {
        if self.leeches.is_empty() {
            self.start_flashcard_session(-1);
        } else {
            let _ = self.core.clear_review_undo();
            self.fc_lesson_filter = -1;
            self.fc_lesson_picker_open = false;
            self.fc_queue = self.leeches.clone();
            self.fc_index = 0;
            self.fc_flipped = false;
            self.typing_input_raw.clear();
            self.typing_input_kana.clear();
            self.typing_submitted = false;
            self.typing_is_correct = false;
            self.fc_card_shown_at = Instant::now();
            self.fc_session_correct = 0;
            self.fc_session_total = 0;
            self.fc_rating_history.clear();
            self.can_undo_fc = false;
            self.refresh_fc_preview();
            self.refresh_fc_note();
        }
        self.practice_mode = PracticeSubMode::Flashcard;
        self.active_tab = AppTab::Practice;
    }

    pub fn flip_flashcard(&mut self, platform: &dyn PlatformBridge) {
        if self.fc_index >= self.fc_queue.len() {
            return;
        }
        self.fc_flipped = !self.fc_flipped;
        if self.fc_flipped
            && self.auto_speak_on_flip
            && let Some(c) = self.fc_queue.get(self.fc_index)
        {
            let s = if c.hiragana.is_empty() {
                &c.kanji
            } else {
                &c.hiragana
            };
            platform.speak_japanese(s, 1.0);
        }
    }

    pub fn shuffle_flashcards(&mut self) {
        if self.fc_index < self.fc_queue.len() {
            self.fc_queue[self.fc_index..].shuffle(&mut thread_rng());
            self.fc_flipped = false;
            self.typing_input_raw.clear();
            self.typing_input_kana.clear();
            self.typing_submitted = false;
            self.typing_is_correct = false;
            self.fc_card_shown_at = Instant::now();
            self.refresh_fc_preview();
            self.refresh_fc_note();
        }
    }

    pub fn toggle_current_fc_favorite(&mut self) {
        if let Some(card) = self.fc_queue.get_mut(self.fc_index)
            && let Ok(fav) = self.core.toggle_favorite(card.id.clone())
        {
            card.is_favorite = fav;
            self.refresh_stats();
        }
    }

    pub fn submit_flashcard_rating(&mut self, rating: ReviewRating) {
        let Some(card) = self.fc_queue.get(self.fc_index).cloned() else {
            return;
        };
        let duration_ms = self.fc_card_shown_at.elapsed().as_millis().min(120_000) as i64;
        if self
            .core
            .submit_review(card.id, rating, duration_ms)
            .is_ok()
        {
            let passed = rating != ReviewRating::Again;
            self.fc_rating_history.push(passed);
            self.fc_session_total += 1;
            if passed {
                self.fc_session_correct += 1;
            }
            self.fc_index += 1;
            self.fc_flipped = false;
            self.fc_card_shown_at = Instant::now();
            self.can_undo_fc = self.core.can_undo_review();
            self.refresh_fc_preview();
            self.refresh_fc_note();
            self.refresh_stats();
        }
    }

    pub fn undo_flashcard(&mut self) {
        if self.fc_index == 0 || !self.can_undo_fc {
            return;
        }
        if let Ok(Some(_)) = self.core.undo_last_review() {
            self.fc_index = self.fc_index.saturating_sub(1);
            self.fc_session_total = self.fc_session_total.saturating_sub(1);
            if let Some(passed) = self.fc_rating_history.pop()
                && passed
            {
                self.fc_session_correct = self.fc_session_correct.saturating_sub(1);
            }
            self.fc_flipped = true;
            self.typing_input_raw.clear();
            self.typing_input_kana.clear();
            self.typing_submitted = false;
            self.typing_is_correct = false;
            self.fc_card_shown_at = Instant::now();
            self.can_undo_fc = self.core.can_undo_review();
            self.refresh_fc_preview();
            self.refresh_fc_note();
            self.refresh_stats();
        }
    }

    pub fn refresh_fc_preview(&mut self) {
        self.fc_preview = self
            .fc_queue
            .get(self.fc_index)
            .and_then(|c| self.core.preview_card_schedule(c.id.clone()).ok());
    }

    pub fn start_quiz_session(&mut self, mode: &str, platform: Option<&dyn PlatformBridge>) {
        self.quiz_mode = mode.to_string();
        self.quiz_lesson_picker_open = false;
        self.quiz_questions = self
            .core
            .generate_quiz_by_level(
                self.practice_level_filter.clone(),
                self.quiz_lesson_filter,
                mode.to_string(),
                10,
            )
            .unwrap_or_default();
        self.quiz_index = 0;
        self.quiz_score = 0;
        self.quiz_chosen_idx = None;
        self.quiz_question_shown_at = Instant::now();
        if mode == "listening"
            && let Some(p) = platform
            && let Some(first) = self.quiz_questions.first()
        {
            p.speak_japanese(&first.prompt, 1.0);
        }
    }

    pub fn answer_quiz(&mut self, idx: usize) {
        if self.quiz_chosen_idx.is_some() {
            return;
        }
        if let Some(q) = self.quiz_questions.get(self.quiz_index).cloned()
            && idx < q.options.len()
        {
            self.quiz_chosen_idx = Some(idx);
            let is_correct = idx as i32 == q.correct_index;
            if is_correct {
                self.quiz_score += 1;
            }
            let duration_ms = self
                .quiz_question_shown_at
                .elapsed()
                .as_millis()
                .min(120_000) as i64;
            let _ = self
                .core
                .submit_quiz_answer(q.vocab_id, is_correct, duration_ms);
            self.refresh_stats();
        }
    }

    pub fn next_quiz_question(&mut self, platform: Option<&dyn PlatformBridge>) {
        if self.quiz_index < self.quiz_questions.len() {
            self.quiz_index += 1;
            self.quiz_chosen_idx = None;
            self.quiz_question_shown_at = Instant::now();
            if self.quiz_mode == "listening"
                && let Some(p) = platform
                && let Some(q) = self.quiz_questions.get(self.quiz_index)
            {
                p.speak_japanese(&q.prompt, 1.0);
            }
        }
    }
}
