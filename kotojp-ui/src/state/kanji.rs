use super::KotoUiState;
use kotojp_core::models::{KanjiCardEntry, ReviewRating};
use std::time::Instant;

impl KotoUiState {
    pub fn reload_kanji_courses(&mut self) {
        let lvl = self.courses_level_filter.unwrap_or("N5").to_string();
        self.kanji_entries = self
            .core
            .list_kanji_by_level(lvl.clone(), 300)
            .unwrap_or_default();
        self.kanji_due_count = self
            .core
            .get_level_progress_summary(lvl)
            .map(|s| s.kanji_due)
            .unwrap_or(0);
        if let Ok(all_lp) = self.core.get_all_level_progress() {
            self.level_progress = all_lp;
        }
    }

    pub fn open_course_kanji(&mut self, entry: KanjiCardEntry) {
        self.kanji_srs_active = false;
        self.active_course_kanji = Some(entry);
        self.kanji_srs_flipped = true;
        self.kanji_srs_shown_at = Instant::now();
        self.kanji_course_show_diagram = false;
        self.kanji_course_stroke_step = None;
        self.reset_kanji_course_draw();
    }

    pub fn start_kanji_srs(&mut self) {
        let lvl = self.courses_level_filter.unwrap_or("N5").to_string();
        let queue = self
            .core
            .get_due_kanji_cards(lvl, 10, 25)
            .unwrap_or_default();
        self.kanji_srs_queue = queue;
        self.kanji_srs_index = 0;
        self.kanji_srs_flipped = false;
        self.kanji_srs_shown_at = Instant::now();
        self.kanji_srs_reviewed = 0;
        self.kanji_srs_good = 0;
        self.kanji_srs_active = true;
        self.active_course_kanji = None;
        self.kanji_course_show_diagram = false;
        self.kanji_course_stroke_step = None;
        self.reset_kanji_course_draw();
    }

    pub fn close_kanji_srs(&mut self) {
        self.kanji_srs_active = false;
        self.kanji_srs_queue.clear();
        self.kanji_srs_index = 0;
        self.kanji_srs_flipped = false;
        self.reset_kanji_course_draw();
        self.reload_kanji_courses();
        self.refresh_daily_plan();
    }

    pub fn reset_kanji_course_draw(&mut self) {
        self.kanji_course_draw_stroke_idx = 0;
        self.kanji_course_draw_active = false;
        self.kanji_course_draw_current_points.clear();
        self.kanji_course_draw_completed_strokes.clear();
        self.kanji_course_draw_feedback = None;
        self.kanji_course_draw_show_hint = false;
        self.kanji_course_stroke_scores.clear();
    }

    pub fn finish_kanji_course_stroke(&mut self) {
        self.kanji_course_draw_active = false;
        let pts = std::mem::take(&mut self.kanji_course_draw_current_points);
        if pts.len() < 2 {
            return;
        }
        let target = if self.kanji_srs_active {
            self.kanji_srs_queue.get(self.kanji_srs_index)
        } else {
            self.active_course_kanji.as_ref()
        };
        let Some(card) = target else {
            return;
        };
        let paths: Vec<&str> = card
            .info
            .stroke_paths
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        let Some(expected) = paths.get(self.kanji_course_draw_stroke_idx) else {
            return;
        };
        let eval = kotojp_core::evaluate_kanji_stroke((*expected).to_string(), pts.clone());
        if eval.accepted {
            self.kanji_course_draw_completed_strokes.push(pts);
            self.kanji_course_draw_stroke_idx += 1;
            self.kanji_course_draw_show_hint = false;
            self.kanji_course_stroke_scores.push(eval.score);
        }
        self.kanji_course_draw_feedback = Some(eval);
    }

    pub fn current_kanji_course_stroke_score(&self) -> i32 {
        if self.kanji_course_stroke_scores.is_empty() {
            return 0;
        }
        let sum: i32 = self.kanji_course_stroke_scores.iter().sum();
        (sum / self.kanji_course_stroke_scores.len() as i32).clamp(0, 100)
    }

    pub fn submit_kanji_srs_rating(&mut self, rating: ReviewRating) {
        let ch = if self.kanji_srs_active {
            self.kanji_srs_queue
                .get(self.kanji_srs_index)
                .map(|c| c.info.character.clone())
        } else {
            self.active_course_kanji
                .as_ref()
                .map(|c| c.info.character.clone())
        };
        let Some(kanji_char) = ch else {
            return;
        };
        let stroke_score = self.current_kanji_course_stroke_score();
        let duration_ms = self.kanji_srs_shown_at.elapsed().as_millis() as i64;
        if let Ok(updated) =
            self.core
                .submit_kanji_review(kanji_char.clone(), rating, stroke_score, duration_ms)
        {
            if let Some(slot) = self
                .kanji_entries
                .iter_mut()
                .find(|k| k.info.character == kanji_char)
            {
                *slot = updated.clone();
            }
            if !self.kanji_srs_active {
                self.active_course_kanji = Some(updated);
            }
            self.kanji_srs_reviewed += 1;
            if matches!(rating, ReviewRating::Good | ReviewRating::Easy) {
                self.kanji_srs_good += 1;
            }
            if self.kanji_srs_active {
                self.kanji_srs_index += 1;
                self.kanji_srs_flipped = false;
                self.kanji_srs_shown_at = Instant::now();
            }
            self.reset_kanji_course_draw();
            self.refresh_stats();
            self.reload_kanji_courses();
        }
    }
}
