use super::{AppTab, CoursesSubTab, KotoUiState};
use kotojp_core::models::ReviewRating;
use std::time::Instant;

impl KotoUiState {
    pub fn open_kana_starter(&mut self) {
        self.courses_sub_tab = CoursesSubTab::Kana;
        self.active_tab = AppTab::Courses;
    }

    pub fn set_kana_script(&mut self, script: &str) {
        let next = if script == "katakana" {
            "katakana"
        } else {
            "hiragana"
        };
        self.kana_script = next.to_string();
        self.kana_items = kotojp_core::list_kana_chart(self.kana_script.clone());
        if self.kana_quiz_active {
            self.next_kana_quiz();
        }
    }

    pub fn start_kana_quiz(&mut self) {
        self.kana_quiz_active = true;
        self.kana_quiz_score = 0;
        self.kana_quiz_total = 0;
        self.next_kana_quiz();
    }

    pub fn next_kana_quiz(&mut self) {
        use rand::seq::SliceRandom;
        let items = if self.kana_items.is_empty() {
            kotojp_core::list_kana_chart(self.kana_script.clone())
        } else {
            self.kana_items.clone()
        };
        if items.len() < 4 {
            self.kana_quiz_item = None;
            self.kana_quiz_options.clear();
            self.kana_quiz_chosen = None;
            return;
        }
        let mut rng = rand::thread_rng();
        let Some(target) = items.choose(&mut rng).cloned() else {
            return;
        };
        let mut opts = vec![target.romaji.clone()];
        let mut pool: Vec<String> = items
            .iter()
            .filter(|i| i.romaji != target.romaji)
            .map(|i| i.romaji.clone())
            .collect();
        pool.sort();
        pool.dedup();
        pool.shuffle(&mut rng);
        for r in pool.into_iter().take(3) {
            opts.push(r);
        }
        opts.shuffle(&mut rng);
        self.kana_quiz_item = Some(target);
        self.kana_quiz_options = opts;
        self.kana_quiz_chosen = None;
    }

    pub fn answer_kana_quiz(&mut self, idx: usize) {
        if self.kana_quiz_chosen.is_some() {
            return;
        }
        if let Some(target) = &self.kana_quiz_item
            && let Some(chosen) = self.kana_quiz_options.get(idx)
        {
            self.kana_quiz_chosen = Some(idx);
            self.kana_quiz_total += 1;
            if chosen == &target.romaji {
                self.kana_quiz_score += 1;
            }
        }
    }

    pub fn close_kana_quiz(&mut self) {
        self.kana_quiz_active = false;
        self.kana_quiz_item = None;
        self.kana_quiz_options.clear();
        self.kana_quiz_chosen = None;
    }

    pub fn reload_mastered_grammar(&mut self) {
        self.mastered_grammar_ids = self
            .core
            .list_mastered_grammar_ids()
            .unwrap_or_default()
            .into_iter()
            .collect();
    }

    pub fn toggle_grammar_mastered(&mut self, grammar_id: &str) {
        if let Ok(mastered) = self.core.toggle_grammar_mastered(grammar_id.to_string()) {
            if mastered {
                self.mastered_grammar_ids.insert(grammar_id.to_string());
            } else {
                self.mastered_grammar_ids.remove(grammar_id);
            }
        }
    }

    pub fn start_grammar_quiz(&mut self) {
        let mode = self.grammar_quiz_mode.clone();
        self.start_grammar_quiz_by_mode(&mode);
    }

    pub fn start_grammar_quiz_by_mode(&mut self, mode: &str) {
        let lvl = self.courses_level_filter.unwrap_or("ALL");
        self.grammar_quiz_mode = if mode == "fill_blank" {
            "fill_blank".into()
        } else {
            "meaning".into()
        };
        self.grammar_quiz_questions = self
            .core
            .generate_grammar_quiz_by_mode(lvl.to_string(), self.grammar_quiz_mode.clone(), 10)
            .unwrap_or_default();
        self.grammar_quiz_index = 0;
        self.grammar_quiz_score = 0;
        self.grammar_quiz_chosen_idx = None;
        self.grammar_srs_active = false;
        self.grammar_quiz_active = true;
    }

    pub fn start_grammar_srs(&mut self) {
        let lvl = self.courses_level_filter.unwrap_or("");
        self.grammar_srs_queue = self
            .core
            .get_due_grammar_cards(lvl.to_string(), 15, 30)
            .unwrap_or_default();
        self.grammar_srs_index = 0;
        self.grammar_srs_flipped = false;
        self.grammar_srs_correct = 0;
        self.grammar_srs_total = 0;
        self.grammar_srs_shown_at = Instant::now();
        self.grammar_quiz_active = false;
        self.grammar_srs_active = true;
        self.refresh_grammar_srs_preview();
    }

    pub fn refresh_grammar_srs_preview(&mut self) {
        self.grammar_srs_preview = self
            .grammar_srs_queue
            .get(self.grammar_srs_index)
            .and_then(|c| self.core.preview_grammar_schedule(c.entry.id.clone()).ok());
    }

    pub fn submit_grammar_srs_rating(&mut self, rating: ReviewRating) {
        let Some(card) = self.grammar_srs_queue.get(self.grammar_srs_index).cloned() else {
            return;
        };
        let duration_ms = self.grammar_srs_shown_at.elapsed().as_millis().min(120_000) as i64;
        if self
            .core
            .submit_grammar_review(card.entry.id, rating, duration_ms)
            .is_ok()
        {
            self.grammar_srs_total += 1;
            if rating != ReviewRating::Again {
                self.grammar_srs_correct += 1;
            }
            self.grammar_srs_index += 1;
            self.grammar_srs_flipped = false;
            self.grammar_srs_shown_at = Instant::now();
            self.refresh_grammar_srs_preview();
            self.refresh_stats();
        }
    }

    pub fn close_grammar_srs(&mut self) {
        self.grammar_srs_active = false;
        self.grammar_srs_flipped = false;
        self.reload_grammar();
    }

    pub fn start_placement_test(&mut self) {
        let qs = self.core.generate_placement_test().unwrap_or_default();
        let len = qs.len();
        self.placement_questions = qs;
        self.placement_index = 0;
        self.placement_answers = vec![-1; len];
        self.placement_result = None;
        self.placement_open = true;
    }

    pub fn answer_placement_question(&mut self, option_idx: usize) {
        if self.placement_result.is_some() {
            return;
        }
        if let Some(slot) = self.placement_answers.get_mut(self.placement_index) {
            *slot = option_idx as i32;
        }
    }

    pub fn finish_placement_test(&mut self) {
        if self.placement_questions.is_empty() {
            return;
        }
        let res = self.core.evaluate_placement_test(
            self.placement_questions.clone(),
            self.placement_answers.clone(),
        );
        self.set_target_jlpt_level(&res.recommended_level);
        self.onboarding_done = true;
        let _ = self
            .core
            .set_setting("onboarding_done".into(), "true".into());
        self.placement_result = Some(res);
        self.refresh_stats();
    }

    pub fn close_placement_test(&mut self) {
        self.placement_open = false;
    }

    pub fn toggle_advanced_srs_expanded(&mut self) {
        self.advanced_srs_expanded = !self.advanced_srs_expanded;
        let _ = self.core.set_setting(
            "advanced_srs_expanded".into(),
            if self.advanced_srs_expanded { "1" } else { "0" }.into(),
        );
    }

    pub fn answer_grammar_quiz(&mut self, idx: usize) {
        if self.grammar_quiz_chosen_idx.is_some() {
            return;
        }
        if let Some(q) = self.grammar_quiz_questions.get(self.grammar_quiz_index)
            && idx < q.options.len()
        {
            self.grammar_quiz_chosen_idx = Some(idx);
            if idx as i32 == q.correct_index {
                self.grammar_quiz_score += 1;
            }
        }
    }

    pub fn next_grammar_quiz(&mut self) {
        if self.grammar_quiz_index < self.grammar_quiz_questions.len() {
            self.grammar_quiz_index += 1;
            self.grammar_quiz_chosen_idx = None;
        }
    }

    pub fn close_grammar_quiz(&mut self) {
        self.grammar_quiz_active = false;
        self.grammar_quiz_chosen_idx = None;
    }
}
