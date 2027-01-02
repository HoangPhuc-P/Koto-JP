use super::KotoUiState;
use crate::platform::PlatformBridge;
use crate::theme::ThemeMode;
use kotojp_core::models::{LessonSummary, LevelProgressSummary};

impl KotoUiState {
    pub fn toggle_theme(&mut self) {
        self.theme_mode = match self.theme_mode {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        };
        let val = if self.theme_mode == ThemeMode::Dark {
            "dark"
        } else {
            "light"
        };
        let _ = self.core.set_setting("theme_mode".into(), val.into());
    }

    pub fn set_daily_goal(&mut self, goal: i32) {
        self.daily_goal = goal.max(5);
        self.onboarding_done = true;
        let _ = self
            .core
            .set_setting("daily_goal".into(), self.daily_goal.to_string());
        let _ = self
            .core
            .set_setting("onboarding_done".into(), "true".into());
    }

    pub fn active_level_code(&self) -> &str {
        match self.target_jlpt_level.as_str() {
            "N5" | "N4" | "N3" | "N2" | "N1" => self.target_jlpt_level.as_str(),
            _ => "",
        }
    }

    pub fn active_level_progress(&self) -> Option<&LevelProgressSummary> {
        let code = self.active_level_code();
        if code.is_empty() {
            None
        } else {
            self.level_progress.iter().find(|s| s.level == code)
        }
    }

    pub fn set_target_jlpt_level(&mut self, level: &str) {
        let normalized = match level.trim().to_ascii_uppercase().as_str() {
            "BEGINNER" | "N5" | "N4" | "N3" | "N2" | "N1" | "ALL" => {
                level.trim().to_ascii_uppercase()
            }
            _ => "ALL".to_string(),
        };
        self.target_jlpt_level = normalized.clone();
        let _ = self
            .core
            .set_setting("target_jlpt_level".into(), normalized.clone());
        let is_jlpt = matches!(normalized.as_str(), "N5" | "N4" | "N3" | "N2" | "N1");
        self.practice_level_filter = if is_jlpt {
            normalized.clone()
        } else {
            String::new()
        };
        if is_jlpt {
            self.exam_level = normalized.clone();
            self.courses_level_filter = match normalized.as_str() {
                "N5" => Some("N5"),
                "N4" => Some("N4"),
                "N3" => Some("N3"),
                "N2" => Some("N2"),
                "N1" => Some("N1"),
                _ => None,
            };
        }
        self.refresh_daily_plan();
        self.reload_kanji_courses();
    }

    pub fn set_audio_online_fallback(&mut self, enabled: bool, platform: &dyn PlatformBridge) {
        self.audio_online_fallback = enabled;
        let _ = self.core.set_setting(
            "audio_online_fallback".into(),
            if enabled { "1" } else { "0" }.into(),
        );
        platform.set_online_tts_fallback(enabled);
    }

    pub fn toggle_show_romaji(&mut self) {
        self.show_romaji = !self.show_romaji;
        let _ = self.core.set_setting(
            "show_romaji".into(),
            if self.show_romaji { "true" } else { "false" }.into(),
        );
    }

    pub fn reload_synced_settings(&mut self) {
        self.daily_goal = self
            .core
            .get_setting("daily_goal".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i32>().ok())
            .filter(|&g| g > 0)
            .unwrap_or(20);
        self.onboarding_done = self
            .core
            .get_setting("onboarding_done".into())
            .ok()
            .flatten()
            .map(|v| v == "true")
            .unwrap_or(false);
        self.show_romaji = self
            .core
            .get_setting("show_romaji".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);
        self.fsrs_retention = self
            .core
            .get_setting("fsrs_retention".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<f64>().ok())
            .filter(|&r| (0.75..=0.97).contains(&r))
            .unwrap_or(0.90);
        self.new_cards_per_day = self
            .core
            .get_setting("new_cards_per_day".into())
            .ok()
            .flatten()
            .and_then(|s| s.parse::<i32>().ok())
            .filter(|&n| n > 0)
            .unwrap_or(20);
        self.auto_speak_on_flip = self
            .core
            .get_setting("auto_speak_on_flip".into())
            .ok()
            .flatten()
            .map(|v| v != "false")
            .unwrap_or(true);
        self.target_jlpt_level = self
            .core
            .get_setting("target_jlpt_level".into())
            .ok()
            .flatten()
            .filter(|v| {
                matches!(
                    v.as_str(),
                    "BEGINNER" | "N5" | "N4" | "N3" | "N2" | "N1" | "ALL"
                )
            })
            .unwrap_or_else(|| "ALL".into());
        self.audio_online_fallback = self
            .core
            .get_setting("audio_online_fallback".into())
            .ok()
            .flatten()
            .map(|v| matches!(v.as_str(), "true" | "1"))
            .unwrap_or(false);
        self.cloud_sync_encrypt = self
            .core
            .get_setting("cloud_sync_encrypted".into())
            .ok()
            .flatten()
            .map(|v| matches!(v.as_str(), "true" | "1"))
            .unwrap_or(false);
        self.advanced_srs_expanded = self
            .core
            .get_setting("advanced_srs_expanded".into())
            .ok()
            .flatten()
            .map(|v| matches!(v.as_str(), "true" | "1"))
            .unwrap_or(false);
        self.reload_mastered_grammar();
        self.refresh_daily_plan();
    }

    pub fn refresh_daily_plan(&mut self) {
        let lvl = self.active_level_code().to_string();
        if let Ok(dp) = self.core.get_daily_plan_status_for_level(lvl) {
            self.daily_plan = dp;
        }
        if let Ok(gd) = self
            .core
            .grammar_due_count(self.courses_level_filter.unwrap_or("").to_string())
        {
            self.grammar_due_count = gd;
        }
    }

    pub fn refresh_stats(&mut self) {
        if let Ok(s) = self.core.get_dashboard_stats() {
            self.stats = s;
        }
        if let Ok(l) = self.core.get_lesson_summaries() {
            self.lessons = l;
        }
        if let Ok(lw) = self.core.get_leech_words(30) {
            self.leeches = lw;
        }
        if let Ok(c) = self.core.custom_vocab_count() {
            self.custom_vocab_count = c;
        }
        if let Ok(f) = self.core.get_review_forecast(14) {
            self.forecast_14d = f;
        }
        if let Ok(m) = self.core.get_card_maturity_stats() {
            self.maturity = m;
        }
        if let Ok(lp) = self.core.get_all_level_progress() {
            self.level_progress = lp;
        }
        if let Ok(hist) = self.core.get_exam_history(String::new(), 8) {
            self.exam_history = hist;
        }
        self.refresh_daily_plan();
    }

    pub fn set_fsrs_retention(&mut self, retention: f64) {
        self.fsrs_retention = retention.clamp(0.75, 0.97);
        let _ = self.core.set_setting(
            "fsrs_retention".into(),
            format!("{:.2}", self.fsrs_retention),
        );
        self.refresh_fc_preview();
    }

    pub fn set_new_cards_per_day(&mut self, n: i32) {
        self.new_cards_per_day = n.clamp(5, 100);
        let _ = self.core.set_setting(
            "new_cards_per_day".into(),
            self.new_cards_per_day.to_string(),
        );
    }

    pub fn toggle_auto_speak_on_flip(&mut self) {
        self.auto_speak_on_flip = !self.auto_speak_on_flip;
        let _ = self.core.set_setting(
            "auto_speak_on_flip".into(),
            if self.auto_speak_on_flip {
                "true"
            } else {
                "false"
            }
            .into(),
        );
    }

    pub fn toggle_global_hotkey(&mut self, platform: &dyn PlatformBridge) {
        self.global_hotkey_enabled = !self.global_hotkey_enabled;
        let _ = self.core.set_setting(
            "global_hotkey_enabled".into(),
            if self.global_hotkey_enabled {
                "true"
            } else {
                "false"
            }
            .into(),
        );
        platform.set_global_hotkey_enabled(self.global_hotkey_enabled);
    }

    /// Smart lesson suggestions scoped to target_jlpt_level (prioritizes due, then in-progress, then order).
    pub fn suggested_lessons(&self, count: usize) -> Vec<LessonSummary> {
        let mut sorted: Vec<LessonSummary> = match self.target_jlpt_level.as_str() {
            "N5" | "N4" | "N3" | "N2" | "N1" => self
                .lessons
                .iter()
                .filter(|l| l.level == self.target_jlpt_level)
                .cloned()
                .collect(),
            "BEGINNER" => self
                .lessons
                .iter()
                .filter(|l| l.level == "N5")
                .cloned()
                .collect(),
            _ => self.lessons.clone(),
        };
        if sorted.is_empty() {
            sorted = self.lessons.clone();
        }
        sorted.sort_by(|a, b| {
            let a_incomplete = a.mastered < a.total;
            let b_incomplete = b.mastered < b.total;
            b.due
                .cmp(&a.due)
                .then_with(|| b_incomplete.cmp(&a_incomplete))
                .then_with(|| b.mastered.cmp(&a.mastered))
                .then_with(|| a.lesson.cmp(&b.lesson))
        });
        sorted.truncate(count);
        sorted
    }
}
