use super::{AppTab, KotoUiState, VocabDetailCache};
use kotojp_core::models::{DictEntry, KanjiInfo, QuickLookupResult, VocabEntry};

impl KotoUiState {
    pub fn reload_dict_lookup(&mut self) {
        self.dict_search_seq = self.dict_search_seq.wrapping_add(1);
        if let Ok(res) = self.core.quick_lookup_with_level(
            self.search_query.clone(),
            self.dict_source_filter,
            self.lesson_filter,
            self.dict_level_filter.clone(),
            self.dict_limit,
            0,
        ) {
            self.apply_dict_lookup_result(res);
        }
    }

    pub fn apply_dict_lookup_result(&mut self, res: QuickLookupResult) {
        self.dict_deinflections = res.deinflections;
        self.dict_entries = res.entries;
        if let Some(cur) = &self.selected_dict_entry {
            if let Some(updated) = self.dict_entries.iter().find(|e| e.id == cur.id) {
                self.selected_dict_entry = Some(updated.clone());
            } else {
                self.selected_dict_entry = self.dict_entries.first().cloned();
            }
        } else {
            self.selected_dict_entry = self.dict_entries.first().cloned();
        }
        self.sync_selected_vocab_from_dict();
        self.rebuild_dict_detail();
    }

    fn sync_selected_vocab_from_dict(&mut self) {
        if let Some(vid) = self
            .selected_dict_entry
            .as_ref()
            .and_then(|e| e.vocab_id.clone())
        {
            self.selected_vocab = self.core.get_vocab_by_id(vid).ok().flatten();
        } else {
            self.selected_vocab = None;
        }
    }

    pub fn select_dict_entry(&mut self, entry: DictEntry) {
        self.selected_dict_entry = Some(entry);
        self.active_kanji_detail = None;
        self.active_kanji_stroke_step = None;
        self.active_kanji_compounds.clear();
        self.reset_kanji_draw();
        self.sync_selected_vocab_from_dict();
        self.rebuild_dict_detail();
    }

    pub fn rebuild_dict_detail(&mut self) {
        let Some(entry) = self.selected_dict_entry.clone() else {
            self.selected_kanji_breakdown.clear();
            self.selected_conjugations.clear();
            self.selected_user_note.clear();
            self.detail_cache = None;
            return;
        };
        let mut combined_kanji = entry.kanji.clone();
        if combined_kanji.is_empty() {
            combined_kanji = entry.hiragana.clone();
        }
        self.selected_kanji_breakdown = self
            .core
            .lookup_kanji_breakdown(combined_kanji)
            .unwrap_or_default();
        self.selected_conjugations = kotojp_core::conjugate_word(
            entry.kanji.clone(),
            entry.hiragana.clone(),
            entry.pos_tags.clone(),
        );
        let note_id = entry.vocab_id.clone().unwrap_or_else(|| entry.id.clone());
        self.selected_user_note = self.core.get_user_note(note_id).unwrap_or_default();
        let rubies = kotojp_core::parse_furigana(entry.kanji.clone(), entry.hiragana.clone());
        self.detail_cache = Some(VocabDetailCache {
            vocab_id: entry.id,
            rubies,
        });
    }

    pub fn open_kanji_detail(&mut self, info: KanjiInfo) {
        let ch = info.character.clone();
        self.active_kanji_detail = Some(info);
        self.active_kanji_stroke_step = None;
        self.reset_kanji_draw();
        self.active_kanji_compounds = self.core.find_kanji_compounds(ch, 10).unwrap_or_default();
    }

    pub fn reset_kanji_draw(&mut self) {
        self.kanji_draw_stroke_idx = 0;
        self.kanji_draw_active = false;
        self.kanji_draw_current_points.clear();
        self.kanji_draw_completed_strokes.clear();
        self.kanji_draw_feedback = None;
        self.kanji_draw_show_hint = false;
    }

    pub fn finish_kanji_stroke(&mut self) {
        self.kanji_draw_active = false;
        let pts = std::mem::take(&mut self.kanji_draw_current_points);
        if pts.len() < 2 {
            return;
        }
        let Some(kd) = self.active_kanji_detail.as_ref() else {
            return;
        };
        let paths: Vec<&str> = kd
            .stroke_paths
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty())
            .collect();
        let Some(expected) = paths.get(self.kanji_draw_stroke_idx) else {
            return;
        };
        let eval = kotojp_core::evaluate_kanji_stroke((*expected).to_string(), pts.clone());
        if eval.accepted {
            self.kanji_draw_completed_strokes.push(pts);
            self.kanji_draw_stroke_idx += 1;
            self.kanji_draw_show_hint = false;
        }
        self.kanji_draw_feedback = Some(eval);
    }

    pub fn reload_grammar(&mut self) {
        self.grammar_search_seq = self.grammar_search_seq.wrapping_add(1);
        let lvl = self.courses_level_filter.unwrap_or("");
        self.grammar_entries = self
            .core
            .search_grammar(
                self.grammar_search_query.clone(),
                lvl.to_string(),
                super::GRAMMAR_LIST_LIMIT,
            )
            .unwrap_or_default();
        self.grammar_due_count = self.core.grammar_due_count(lvl.to_string()).unwrap_or(0);
        self.reload_mastered_grammar();
    }

    pub fn reload_reading_list(&mut self) {
        let lvl = self.courses_level_filter.unwrap_or("");
        self.reading_summaries = self
            .core
            .list_reading_passages(lvl.to_string(), 100)
            .unwrap_or_default();
    }

    pub fn open_reading_passage(&mut self, reading_id: &str) {
        if let Ok(Some(detail)) = self.core.get_reading_passage(reading_id.to_string()) {
            let qlen = detail.questions.len();
            self.active_reading = Some(detail);
            self.reading_answers = vec![None; qlen];
            self.reading_submitted = false;
            self.reading_last_score = None;
            self.reading_show_translation = false;
        }
    }

    pub fn close_reading_passage(&mut self) {
        self.active_reading = None;
        self.reading_answers.clear();
        self.reading_submitted = false;
        self.reading_last_score = None;
        self.reload_reading_list();
    }

    pub fn answer_reading_question(&mut self, q_idx: usize, opt_idx: usize) {
        if self.reading_submitted {
            return;
        }
        if let Some(slot) = self.reading_answers.get_mut(q_idx) {
            *slot = Some(opt_idx);
        }
    }

    pub fn submit_reading_answers(&mut self) {
        let Some(passage) = self.active_reading.as_ref() else {
            return;
        };
        if self.reading_submitted {
            return;
        }
        let total = passage.questions.len() as i32;
        let mut score = 0_i32;
        for (idx, q) in passage.questions.iter().enumerate() {
            if self.reading_answers.get(idx).copied().flatten() == Some(q.correct_index as usize) {
                score += 1;
            }
        }
        self.reading_submitted = true;
        self.reading_last_score = Some((score, total));
        let _ = self
            .core
            .submit_reading_result(passage.id.clone(), score, total);
        self.reload_reading_list();
        self.refresh_daily_plan();
    }

    pub fn mine_entry_to_srs(&mut self, dict_id: &str) -> bool {
        if let Ok(mined) = self.core.mine_dict_entry_to_srs(dict_id.to_string()) {
            self.spotlight_note_saved_toast = format!("Đã thêm '{}' vào SRS!", mined.kanji);
            self.reload_dict_lookup();
            self.refresh_stats();
            if let Some(sel) = self.spotlight_results.iter_mut().find(|e| e.id == dict_id) {
                sel.is_in_srs = true;
                sel.vocab_id = Some(mined.id.clone());
            }
            return true;
        }
        false
    }

    pub fn save_selected_user_note(&mut self, note: String) {
        if let Some(entry) = &self.selected_dict_entry {
            let note_id = entry.vocab_id.clone().unwrap_or_else(|| entry.id.clone());
            let _ = self.core.set_user_note(note_id, note.clone());
            self.selected_user_note = note;
        } else if let Some(v) = &self.selected_vocab {
            let _ = self.core.set_user_note(v.id.clone(), note.clone());
            self.selected_user_note = note;
        }
    }

    pub fn record_search_term(&mut self, q: &str) {
        let _ = self.core.record_search_history(q.to_string());
        self.search_history = self.core.get_search_history(10).unwrap_or_default();
    }

    pub fn clear_search_history(&mut self) {
        let _ = self.core.clear_search_history();
        self.search_history.clear();
    }

    pub fn reload_vocab_search(&mut self) {
        if let Ok(res) = self.core.search_vocab(
            self.search_query.clone(),
            self.lesson_filter,
            self.status_filter,
            1000,
        ) {
            self.vocab_results = res;
            if let Some(cur) = &self.selected_vocab {
                if let Some(updated) = self.vocab_results.iter().find(|v| v.id == cur.id) {
                    self.selected_vocab = Some(updated.clone());
                } else {
                    self.selected_vocab = self.vocab_results.first().cloned();
                }
            } else {
                self.selected_vocab = self.vocab_results.first().cloned();
            }
            self.rebuild_detail_cache();
        }
    }

    pub fn reset_dict_filters(&mut self) {
        self.search_query.clear();
        self.dict_source_filter = 0;
        self.dict_level_filter.clear();
        self.dict_limit = 100;
        self.lesson_filter = -1;
        self.status_filter = 0;
        self.lesson_picker_open = false;
        self.reload_dict_lookup();
    }

    pub fn open_lesson_in_dictionary(&mut self, lesson: i32) {
        self.search_query.clear();
        self.dict_source_filter = 1;
        self.dict_level_filter.clear();
        self.lesson_filter = lesson;
        self.status_filter = 0;
        self.dict_limit = 200;
        self.reload_dict_lookup();
        self.active_tab = AppTab::Dictionary;
    }

    pub fn select_vocab(&mut self, vocab: VocabEntry) {
        self.selected_vocab = Some(vocab);
        self.rebuild_detail_cache();
    }

    pub fn open_vocab_in_dictionary(&mut self, vocab: VocabEntry) {
        let q = if vocab.kanji.is_empty() {
            vocab.hiragana.clone()
        } else {
            vocab.kanji.clone()
        };
        self.search_query = q;
        self.dict_source_filter = 0;
        self.dict_level_filter.clear();
        self.lesson_filter = -1;
        self.status_filter = 0;
        self.reload_dict_lookup();
        if let Some(matched) = self
            .dict_entries
            .iter()
            .find(|e| e.vocab_id.as_deref() == Some(vocab.id.as_str()))
            .cloned()
        {
            self.select_dict_entry(matched);
        } else {
            self.select_vocab(vocab);
        }
        self.active_tab = AppTab::Dictionary;
    }

    pub fn toggle_selected_favorite(&mut self) {
        let vid = self
            .selected_vocab
            .as_ref()
            .map(|v| v.id.clone())
            .or_else(|| {
                self.selected_dict_entry
                    .as_ref()
                    .and_then(|e| e.vocab_id.clone())
            });
        if let Some(id) = vid {
            let _ = self.core.toggle_favorite(id.clone());
            self.selected_vocab = self.core.get_vocab_by_id(id).ok().flatten();
            self.refresh_stats();
        }
    }

    pub fn toggle_selected_mastered(&mut self) {
        let vid = self
            .selected_vocab
            .as_ref()
            .map(|v| v.id.clone())
            .or_else(|| {
                self.selected_dict_entry
                    .as_ref()
                    .and_then(|e| e.vocab_id.clone())
            });
        if let Some(id) = vid {
            let _ = self.core.toggle_mastered(id.clone());
            self.selected_vocab = self.core.get_vocab_by_id(id).ok().flatten();
            self.refresh_stats();
        }
    }

    pub fn rebuild_detail_cache(&mut self) {
        let Some(v) = &self.selected_vocab else {
            self.detail_cache = None;
            return;
        };
        let rubies = kotojp_core::parse_furigana(v.kanji.clone(), v.hiragana.clone());
        self.detail_cache = Some(VocabDetailCache {
            vocab_id: v.id.clone(),
            rubies,
        });
    }

    pub fn open_spotlight(&mut self) {
        self.open_quick_lookup(None);
    }

    pub fn open_quick_lookup(&mut self, initial_query: Option<String>) {
        self.spotlight_open = true;
        self.spotlight_just_opened = true;
        self.spotlight_selected_idx = 0;
        self.spotlight_note_saved_toast.clear();
        self.search_history = self.core.get_search_history(10).unwrap_or_default();
        let q = initial_query.unwrap_or_default();
        self.update_spotlight_query(q);
    }

    pub fn update_spotlight_query(&mut self, q: String) {
        self.spotlight_search_seq = self.spotlight_search_seq.wrapping_add(1);
        self.spotlight_query = q;
        self.spotlight_selected_idx = 0;
        self.spotlight_note_saved_toast.clear();
        if let Ok(res) = self
            .core
            .quick_lookup_filtered(self.spotlight_query.clone(), 0, -1, 20, 0)
        {
            self.apply_spotlight_result(res);
        } else {
            self.spotlight_deinflections.clear();
            self.spotlight_results.clear();
            self.spotlight_selected_kanji.clear();
        }
    }

    pub fn apply_spotlight_result(&mut self, res: QuickLookupResult) {
        self.spotlight_selected_idx = 0;
        self.spotlight_deinflections = res.deinflections;
        self.spotlight_results = res.entries;
        self.refresh_spotlight_kanji();
    }

    pub fn refresh_spotlight_kanji(&mut self) {
        self.spotlight_selected_kanji = self
            .spotlight_results
            .get(self.spotlight_selected_idx)
            .and_then(|e| {
                let text = if e.kanji.is_empty() {
                    e.hiragana.clone()
                } else {
                    e.kanji.clone()
                };
                self.core.lookup_kanji_breakdown(text).ok()
            })
            .unwrap_or_default();
    }

    pub fn move_spotlight_selection(&mut self, delta: isize) {
        let len = self.spotlight_results.len();
        if len == 0 {
            self.spotlight_selected_idx = 0;
            self.spotlight_selected_kanji.clear();
            return;
        }
        let next = (self.spotlight_selected_idx as isize + delta).rem_euclid(len as isize);
        self.spotlight_selected_idx = next as usize;
        self.refresh_spotlight_kanji();
    }

    pub fn select_spotlight_entry(&mut self, entry: DictEntry) {
        if !self.spotlight_query.trim().is_empty() {
            let q = self.spotlight_query.clone();
            self.record_search_term(&q);
        }
        self.spotlight_open = false;
        self.search_query = if entry.kanji.is_empty() {
            entry.hiragana.clone()
        } else {
            entry.kanji.clone()
        };
        self.dict_source_filter = 0;
        self.dict_level_filter.clear();
        self.lesson_filter = -1;
        self.reload_dict_lookup();
        self.select_dict_entry(entry);
        self.active_tab = AppTab::Dictionary;
    }

    pub fn select_spotlight_vocab(&mut self, vocab: VocabEntry) {
        self.spotlight_open = false;
        self.select_vocab(vocab);
        self.active_tab = AppTab::Dictionary;
    }
}
