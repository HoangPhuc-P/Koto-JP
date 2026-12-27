use super::{map_vocab_row, normalize_jlpt_filter, Database};
use crate::error::KotoJpError;
use crate::models::{QuizQuestion, VocabEntry};
use rand::seq::SliceRandom;
use rand::thread_rng;
use rusqlite::params_from_iter;
use rusqlite::types::Value;
use std::collections::HashSet;

impl Database {
    fn load_quiz_pool(
        &self,
        jlpt_level: Option<&str>,
        lesson_filter: i32,
        limit: i32,
    ) -> Result<Vec<VocabEntry>, KotoJpError> {
        let mut sql = String::from(
            "SELECT v.id, v.lesson, v.lesson_title, v.kanji, v.hiragana, v.romaji, v.hanviet,
                    v.meaning, v.word_type, v.level, v.example_jp, v.example_romaji, v.example_vi,
                    v.note,
                    COALESCE(s.is_favorite, 0), COALESCE(s.is_mastered, 0), COALESCE(s.state, 0),
                    COALESCE(s.due_at, 0), COALESCE(s.reps, 0), COALESCE(s.lapses, 0),
                    COALESCE(s.stability, 0.0), COALESCE(s.difficulty, 0.0)
             FROM vocab v
             LEFT JOIN srs_cards s ON v.id = s.vocab_id
             WHERE 1=1 ",
        );
        let mut bind: Vec<Value> = Vec::new();
        if lesson_filter != -1 {
            sql.push_str(" AND v.lesson = ? ");
            bind.push(Value::Integer(lesson_filter as i64));
        }
        if let Some(lvl) = jlpt_level {
            sql.push_str(" AND v.level = ? ");
            bind.push(Value::Text(lvl.to_string()));
        }
        sql.push_str(" ORDER BY RANDOM() LIMIT ?");
        bind.push(Value::Integer(limit as i64));

        let mut stmt = self.conn.prepare(&sql)?;
        let mut out = Vec::new();
        let rows = stmt.query_map(params_from_iter(bind.iter()), map_vocab_row)?;
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn generate_quiz(
        &self,
        lesson_filter: i32,
        mode: &str,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        self.generate_quiz_by_level("", lesson_filter, mode, count)
    }

    pub fn generate_quiz_by_level(
        &self,
        jlpt_level: &str,
        lesson_filter: i32,
        mode: &str,
        count: i32,
    ) -> Result<Vec<QuizQuestion>, KotoJpError> {
        let want = count.clamp(1, 50) as usize;
        let level_opt = normalize_jlpt_filter(jlpt_level);
        // Sample randomly across the entire vocab table (all 7,115 words across N5–N1, not just first 1,000).
        let sample_size = (want * 6).max(200) as i32;
        let pool = self.load_quiz_pool(level_opt, lesson_filter, sample_size)?;
        let all_pool = if pool.len() < 4 {
            let level_pool = if lesson_filter != -1 && level_opt.is_some() {
                self.load_quiz_pool(level_opt, -1, sample_size)?
            } else {
                Vec::new()
            };
            if level_pool.len() >= 4 {
                level_pool
            } else {
                self.load_quiz_pool(None, -1, sample_size)?
            }
        } else {
            pool.clone()
        };
        if pool.is_empty() || all_pool.len() < 4 {
            return Ok(vec![]);
        }

        let mut rng = thread_rng();
        let mut candidates = pool.clone();
        candidates.shuffle(&mut rng);

        let mut questions = Vec::new();
        for target in candidates {
            if questions.len() >= want {
                break;
            }
            let mut distractors: Vec<&VocabEntry> =
                all_pool.iter().filter(|v| v.id != target.id).collect();
            distractors.shuffle(&mut rng);

            match mode {
                "reading" => {
                    let Some((opts, idx)) = build_unique_options(
                        &target.hiragana,
                        distractors.iter().map(|d| d.hiragana.as_str()),
                        &mut rng,
                    ) else {
                        continue;
                    };
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "reading".to_string(),
                        prompt: target.kanji.clone(),
                        sub_prompt: if target.hanviet.is_empty() {
                            String::new()
                        } else {
                            format!("Hán Việt: {}", target.hanviet)
                        },
                        correct_answer: target.hiragana.trim().to_string(),
                        options: opts,
                        correct_index: idx,
                        hint: target.meaning.clone(),
                    });
                }
                "fill_blank" => {
                    let Some(blanked) = make_fill_blank_sentence(&target) else {
                        continue;
                    };
                    let Some((opts, idx)) = build_unique_options(
                        &target.kanji,
                        distractors.iter().map(|d| d.kanji.as_str()),
                        &mut rng,
                    ) else {
                        continue;
                    };
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "fill_blank".to_string(),
                        prompt: blanked,
                        sub_prompt: target.example_vi.clone(),
                        correct_answer: target.kanji.trim().to_string(),
                        options: opts,
                        correct_index: idx,
                        hint: if target.hanviet.is_empty() {
                            target.hiragana.clone()
                        } else {
                            format!("{} ({})", target.hiragana, target.hanviet)
                        },
                    });
                }
                "listening" => {
                    let Some((opts, idx)) = build_unique_options(
                        &target.meaning,
                        distractors.iter().map(|d| d.meaning.as_str()),
                        &mut rng,
                    ) else {
                        continue;
                    };
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "listening".to_string(),
                        prompt: target.hiragana.clone(),
                        sub_prompt: target.kanji.clone(),
                        correct_answer: target.meaning.trim().to_string(),
                        options: opts,
                        correct_index: idx,
                        hint: target.hanviet.clone(),
                    });
                }
                _ => {
                    let Some((opts, idx)) = build_unique_options(
                        &target.meaning,
                        distractors.iter().map(|d| d.meaning.as_str()),
                        &mut rng,
                    ) else {
                        continue;
                    };
                    let sub_prompt = if target.hanviet.is_empty() {
                        target.hiragana.clone()
                    } else {
                        format!("{} · {}", target.hiragana, target.hanviet)
                    };
                    questions.push(QuizQuestion {
                        vocab_id: target.id.clone(),
                        mode: "meaning".to_string(),
                        prompt: target.kanji.clone(),
                        sub_prompt,
                        correct_answer: target.meaning.trim().to_string(),
                        options: opts,
                        correct_index: idx,
                        hint: target.example_jp.clone(),
                    });
                }
            }
        }
        Ok(questions)
    }
}

pub(crate) fn build_unique_options<'a>(
    correct: &str,
    candidates: impl Iterator<Item = &'a str>,
    rng: &mut impl rand::Rng,
) -> Option<(Vec<String>, i32)> {
    let correct_trimmed = correct.trim();
    if correct_trimmed.is_empty() {
        return None;
    }
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(correct_trimmed.to_string());
    let mut opts = Vec::with_capacity(4);
    for c in candidates {
        let trimmed = c.trim();
        if trimmed.is_empty() {
            continue;
        }
        if seen.insert(trimmed.to_string()) {
            opts.push(trimmed.to_string());
            if opts.len() == 3 {
                break;
            }
        }
    }
    if opts.len() < 3 {
        return None;
    }
    opts.push(correct_trimmed.to_string());
    opts.shuffle(rng);
    let idx = opts.iter().position(|x| x == correct_trimmed)? as i32;
    Some((opts, idx))
}

fn make_fill_blank_sentence(target: &VocabEntry) -> Option<String> {
    if target.example_jp.trim().is_empty() {
        return None;
    }
    if !target.kanji.is_empty() && target.example_jp.contains(&target.kanji) {
        return Some(target.example_jp.replace(&target.kanji, "（＿＿＿）"));
    }
    let stem: String = target
        .kanji
        .chars()
        .take_while(|c| crate::japanese::is_kanji_char(*c))
        .collect();
    if stem.chars().count() >= 2 && target.example_jp.contains(&stem) {
        return Some(target.example_jp.replace(&stem, "（＿＿＿）"));
    }
    if !target.hiragana.is_empty() && target.example_jp.contains(&target.hiragana) {
        return Some(target.example_jp.replace(&target.hiragana, "（＿＿＿）"));
    }
    None
}
