use super::quiz::build_unique_options;
use super::{normalize_jlpt_filter, now_unix_ms, now_unix_sec, Database};
use crate::error::KotoJpError;
use crate::kana;
use crate::models::{
    ExamHistoryRecord, ExamQuestion, ExamResult, ExamSectionScore, ExamSession, PlacementResult,
    VocabEntry,
};
use rand::seq::SliceRandom;
use rand::thread_rng;
use rusqlite::params;
use std::collections::{HashMap, HashSet};

fn section_label_vi(section: &str) -> &'static str {
    match section {
        "moji_goi" => "Từ vựng & Chữ Hán (文字・語彙)",
        "bunpou" => "Ngữ pháp (文法)",
        "dokkai" => "Đọc hiểu (読解)",
        "choukai" => "Nghe hiểu · TTS (聴解)",
        "kana" => "Bảng chữ cái Kana",
        _ => "Tổng hợp",
    }
}

impl Database {
    /// Generate a realistic timed JLPT Mock Exam (`preset`: `"quick"` => 20 Qs / 900s,
    /// `"full"` => 40 Qs / 2100s) with graceful fallback when a level has fewer passages/entries.
    pub fn generate_jlpt_mock_exam(
        &self,
        jlpt_level: &str,
        preset: &str,
    ) -> Result<ExamSession, KotoJpError> {
        let level = normalize_jlpt_filter(jlpt_level)
            .unwrap_or("N5")
            .to_string();
        let is_full = preset.trim().eq_ignore_ascii_case("full");
        let preset_name = if is_full { "full" } else { "quick" }.to_string();
        let duration_secs = if is_full { 2100 } else { 900 };
        let (want_moji, want_bunpou, want_dokkai, want_choukai) = if is_full {
            (12usize, 10usize, 8usize, 10usize)
        } else {
            (6usize, 5usize, 4usize, 5usize)
        };

        let mut rng = thread_rng();
        let mut questions: Vec<ExamQuestion> =
            Vec::with_capacity(want_moji + want_bunpou + want_dokkai + want_choukai);

        // 1. Moji / Goi (Vocab reading + meaning + fill_blank)
        let moji_qs = self.build_moji_goi_questions(&level, want_moji, &mut rng)?;
        questions.extend(moji_qs);

        // 2. Bunpou (Grammar fill_blank + meaning)
        let bunpou_qs = self.build_bunpou_questions(&level, want_bunpou, &mut rng)?;
        questions.extend(bunpou_qs);

        // 3. Dokkai (Reading passages)
        let dokkai_qs = self.build_dokkai_questions(&level, want_dokkai, &mut rng)?;
        questions.extend(dokkai_qs);

        // 4. Choukai (Listening via offline TTS audio_text)
        let choukai_qs = self.build_choukai_questions(&level, want_choukai, &mut rng)?;
        questions.extend(choukai_qs);

        Ok(ExamSession {
            level,
            preset: preset_name,
            duration_secs,
            questions,
        })
    }

    fn build_moji_goi_questions(
        &self,
        level: &str,
        want: usize,
        rng: &mut impl rand::Rng,
    ) -> Result<Vec<ExamQuestion>, KotoJpError> {
        let mut out = Vec::new();
        let mut used_ids: HashSet<String> = HashSet::new();

        let reading_cnt = (want / 2).max(1);
        let meaning_cnt = (want - reading_cnt).max(1);

        // Strictly draw from the requested JLPT level first (with headroom for deduping).
        let mut reading_raw =
            self.generate_quiz_by_level(level, -1, "reading", (reading_cnt * 2 + 4) as i32)?;
        let mut meaning_raw =
            self.generate_quiz_by_level(level, -1, "meaning", (meaning_cnt * 2 + 4) as i32)?;
        reading_raw.shuffle(rng);
        meaning_raw.shuffle(rng);

        let push_quiz = |q: crate::models::QuizQuestion,
                         out: &mut Vec<ExamQuestion>,
                         used_ids: &mut HashSet<String>| {
            if out.len() >= want || !used_ids.insert(q.vocab_id.clone()) {
                return;
            }
            let prompt = if q.mode == "reading" {
                format!("Chọn cách đọc đúng của「{}」:", q.prompt)
            } else {
                format!("Chọn nghĩa đúng của「{}」({}):", q.prompt, q.sub_prompt)
            };
            let idx = out.len() + 1;
            out.push(ExamQuestion {
                id: format!("moji_{idx}"),
                section: "moji_goi".to_string(),
                source_id: q.vocab_id,
                prompt,
                passage_context: String::new(),
                audio_text: String::new(),
                options: q.options,
                correct_index: q.correct_index,
                explanation_vi: format!("Đáp án đúng: {} ({})", q.correct_answer, q.hint),
            });
        };

        for q in reading_raw.iter().take(reading_cnt).cloned() {
            push_quiz(q, &mut out, &mut used_ids);
        }
        for q in meaning_raw.iter().cloned() {
            if out.len() >= want {
                break;
            }
            push_quiz(q, &mut out, &mut used_ids);
        }
        for q in reading_raw.into_iter().skip(reading_cnt) {
            if out.len() >= want {
                break;
            }
            push_quiz(q, &mut out, &mut used_ids);
        }

        // Only fall back across levels if this level's pack is genuinely tiny/empty (minimal test DB).
        if out.len() < want {
            let mut fallback = self.generate_quiz_by_level("", -1, "meaning", (want * 2) as i32)?;
            fallback.shuffle(rng);
            for q in fallback {
                if out.len() >= want {
                    break;
                }
                push_quiz(q, &mut out, &mut used_ids);
            }
        }
        out.shuffle(rng);
        for (i, q) in out.iter_mut().enumerate() {
            q.id = format!("moji_{}", i + 1);
        }
        Ok(out)
    }

    fn build_bunpou_questions(
        &self,
        level: &str,
        want: usize,
        rng: &mut impl rand::Rng,
    ) -> Result<Vec<ExamQuestion>, KotoJpError> {
        let mut out = Vec::new();
        let mut used_ids: HashSet<String> = HashSet::new();

        let fb_want = (want * 2 / 3).max(1);
        // Strictly pull from the requested JLPT level's grammar pool first.
        let mut fb_raw =
            self.generate_grammar_quiz_by_mode(level, "fill_blank", (fb_want * 2 + 4) as i32)?;
        let mut meaning_raw =
            self.generate_grammar_quiz_by_mode(level, "meaning", (want * 2 + 4) as i32)?;
        fb_raw.shuffle(rng);
        meaning_raw.shuffle(rng);

        let push_grammar = |q: crate::models::QuizQuestion,
                            out: &mut Vec<ExamQuestion>,
                            used_ids: &mut HashSet<String>| {
            if out.len() >= want || !used_ids.insert(q.vocab_id.clone()) {
                return;
            }
            let prompt = if q.mode == "fill_blank" {
                format!("Điền mẫu ngữ pháp thích hợp:\n{}", q.prompt)
            } else {
                format!("Mẫu ngữ pháp「{}」có nghĩa là gì?", q.prompt)
            };
            let idx = out.len() + 1;
            out.push(ExamQuestion {
                id: format!("bunpou_{idx}"),
                section: "bunpou".to_string(),
                source_id: q.vocab_id,
                prompt,
                passage_context: if q.mode == "fill_blank" {
                    String::new()
                } else {
                    q.sub_prompt
                },
                audio_text: String::new(),
                options: q.options,
                correct_index: q.correct_index,
                explanation_vi: format!("Đáp án đúng: {} — {}", q.correct_answer, q.hint),
            });
        };

        for q in fb_raw.iter().take(fb_want).cloned() {
            push_grammar(q, &mut out, &mut used_ids);
        }
        for q in meaning_raw.into_iter() {
            if out.len() >= want {
                break;
            }
            push_grammar(q, &mut out, &mut used_ids);
        }
        for q in fb_raw.into_iter().skip(fb_want) {
            if out.len() >= want {
                break;
            }
            push_grammar(q, &mut out, &mut used_ids);
        }

        // Same-level vocab fill_blank fallback before ever touching cross-level pools.
        if out.len() < want {
            let need = (want - out.len()) as i32;
            let fb = self.generate_quiz_by_level(level, -1, "fill_blank", need + 4)?;
            for q in fb {
                if out.len() >= want {
                    break;
                }
                let idx = out.len() + 1;
                out.push(ExamQuestion {
                    id: format!("bunpou_{idx}"),
                    section: "bunpou".to_string(),
                    source_id: String::new(),
                    prompt: format!("Chọn từ thích hợp điền vào chỗ trống:\n{}", q.prompt),
                    passage_context: q.sub_prompt,
                    audio_text: String::new(),
                    options: q.options,
                    correct_index: q.correct_index,
                    explanation_vi: format!("Đáp án đúng: {} ({})", q.correct_answer, q.hint),
                });
            }
        }

        // Final cross-level fallback only if the level pack itself is sparse/empty (minimal test DB).
        if out.len() < want {
            let mut extra = self.generate_grammar_quiz_by_mode("", "fill_blank", want as i32)?;
            extra.extend(self.generate_grammar_quiz_by_mode("", "meaning", want as i32)?);
            extra.shuffle(rng);
            for q in extra {
                if out.len() >= want {
                    break;
                }
                push_grammar(q, &mut out, &mut used_ids);
            }
        }

        out.shuffle(rng);
        for (i, q) in out.iter_mut().enumerate() {
            q.id = format!("bunpou_{}", i + 1);
        }
        Ok(out)
    }

    fn build_dokkai_questions(
        &self,
        level: &str,
        want: usize,
        rng: &mut impl rand::Rng,
    ) -> Result<Vec<ExamQuestion>, KotoJpError> {
        let mut out = Vec::new();
        let mut passages = self.load_reading_pool(Some(level))?;
        let valid_count: usize = passages
            .iter()
            .flat_map(|p| p.questions.iter())
            .filter(|q| {
                q.options.len() >= 2
                    && q.correct_index >= 0
                    && (q.correct_index as usize) < q.options.len()
            })
            .count();

        if valid_count < want {
            let mut more = self.load_reading_pool(None)?;
            let existing: HashSet<String> = passages.iter().map(|p| p.id.clone()).collect();
            more.retain(|p| !existing.contains(&p.id));
            passages.extend(more);
        }

        for passage in passages {
            if out.len() >= want {
                break;
            }
            for q in passage.questions {
                if out.len() >= want {
                    break;
                }
                if q.options.len() < 2
                    || q.correct_index < 0
                    || q.correct_index as usize >= q.options.len()
                {
                    continue;
                }
                let idx = out.len() + 1;
                let prompt = if q.question_vi.trim().is_empty() {
                    q.question_jp.clone()
                } else {
                    format!("{}\n({})", q.question_jp, q.question_vi)
                };
                out.push(ExamQuestion {
                    id: format!("dokkai_{idx}"),
                    section: "dokkai".to_string(),
                    source_id: passage.id.clone(),
                    prompt,
                    passage_context: format!("【{}】\n{}", passage.title_jp, passage.passage_jp),
                    audio_text: String::new(),
                    options: q.options,
                    correct_index: q.correct_index,
                    explanation_vi: q.explanation_vi,
                });
            }
        }

        // Graceful fallback if no reading pack is loaded yet: same-level contextual sentence fill-blank first.
        if out.len() < want {
            let need = (want - out.len()) as i32;
            let mut fb = self.generate_quiz_by_level(level, -1, "fill_blank", need + 4)?;
            fb.shuffle(rng);
            for q in fb {
                if out.len() >= want {
                    break;
                }
                let idx = out.len() + 1;
                out.push(ExamQuestion {
                    id: format!("dokkai_{idx}"),
                    section: "dokkai".to_string(),
                    source_id: q.vocab_id,
                    prompt: "Đọc câu văn và chọn từ thích hợp nhất:".to_string(),
                    passage_context: q.prompt,
                    audio_text: String::new(),
                    options: q.options,
                    correct_index: q.correct_index,
                    explanation_vi: format!("{} — {}", q.correct_answer, q.sub_prompt),
                });
            }
        }
        if out.len() < want {
            let need = (want - out.len()) as i32;
            let mut fb = self.generate_quiz_by_level("", -1, "fill_blank", need + 4)?;
            fb.shuffle(rng);
            for q in fb {
                if out.len() >= want {
                    break;
                }
                let idx = out.len() + 1;
                out.push(ExamQuestion {
                    id: format!("dokkai_{idx}"),
                    section: "dokkai".to_string(),
                    source_id: q.vocab_id,
                    prompt: "Đọc câu văn và chọn từ thích hợp nhất:".to_string(),
                    passage_context: q.prompt,
                    audio_text: String::new(),
                    options: q.options,
                    correct_index: q.correct_index,
                    explanation_vi: format!("{} — {}", q.correct_answer, q.sub_prompt),
                });
            }
        }

        Ok(out)
    }

    fn build_choukai_questions(
        &self,
        level: &str,
        want: usize,
        rng: &mut impl rand::Rng,
    ) -> Result<Vec<ExamQuestion>, KotoJpError> {
        let mut out = Vec::new();
        let mut used_ids: HashSet<String> = HashSet::new();
        let sample_size = (want * 8).max(120) as i32;

        // Helper to draw Choukai questions strictly from a given pool, prioritizing full sentences.
        let fill_from_pool = |pool: &[VocabEntry],
                              out: &mut Vec<ExamQuestion>,
                              used_ids: &mut HashSet<String>,
                              rng: &mut rand::rngs::ThreadRng| {
            if pool.len() < 4 {
                return;
            }
            let (mut with_sentence, mut word_only): (Vec<&VocabEntry>, Vec<&VocabEntry>) = pool
                .iter()
                .partition(|v| !v.example_jp.trim().is_empty() && !v.example_vi.trim().is_empty());
            with_sentence.shuffle(rng);
            word_only.shuffle(rng);
            let sentence_count = with_sentence.len();

            for target in with_sentence.into_iter().chain(word_only) {
                if out.len() >= want {
                    break;
                }
                if !used_ids.insert(target.id.clone()) {
                    continue;
                }
                let use_sentence = !target.example_jp.trim().is_empty()
                    && !target.example_vi.trim().is_empty()
                    && sentence_count >= 4;

                let mut distractors: Vec<&VocabEntry> =
                    pool.iter().filter(|v| v.id != target.id).collect();
                distractors.shuffle(rng);

                let (audio_text, prompt, opts_opt, explanation_vi) = if use_sentence {
                    let opts = build_unique_options(
                        &target.example_vi,
                        distractors.iter().map(|d| d.example_vi.as_str()),
                        rng,
                    );
                    (
                        target.example_jp.clone(),
                        "Nghe câu tiếng Nhật và chọn nghĩa tiếng Việt đúng:".to_string(),
                        opts,
                        format!(
                            "{} ({}) — {}",
                            target.example_jp, target.kanji, target.example_vi
                        ),
                    )
                } else {
                    let audio = if !target.hiragana.trim().is_empty() {
                        target.hiragana.clone()
                    } else {
                        target.kanji.clone()
                    };
                    let opts = build_unique_options(
                        &target.meaning,
                        distractors.iter().map(|d| d.meaning.as_str()),
                        rng,
                    );
                    (
                        audio,
                        "Nghe phát âm và chọn nghĩa đúng:".to_string(),
                        opts,
                        format!(
                            "{} ({}) — {}",
                            target.kanji, target.hiragana, target.meaning
                        ),
                    )
                };

                let Some((options, correct_index)) = opts_opt else {
                    continue;
                };
                let idx = out.len() + 1;
                out.push(ExamQuestion {
                    id: format!("choukai_{idx}"),
                    section: "choukai".to_string(),
                    source_id: target.id.clone(),
                    prompt,
                    passage_context: String::new(),
                    audio_text,
                    options,
                    correct_index,
                    explanation_vi,
                });
            }
        };

        // 1. Strict per-level pool first.
        let level_pool = self.load_quiz_pool(Some(level), -1, sample_size)?;
        let mut local_rng = thread_rng();
        fill_from_pool(&level_pool, &mut out, &mut used_ids, &mut local_rng);

        // 2. Only fall back across levels if this level's pack is tiny/empty in unit tests.
        if out.len() < want {
            let fallback_pool = self.load_quiz_pool(None, -1, sample_size)?;
            fill_from_pool(&fallback_pool, &mut out, &mut used_ids, &mut local_rng);
        }

        let _ = rng;
        Ok(out)
    }

    pub fn record_exam_history(
        &self,
        result: &ExamResult,
        preset: &str,
        taken_at: Option<i64>,
    ) -> Result<ExamHistoryRecord, KotoJpError> {
        let level = normalize_jlpt_filter(&result.level)
            .unwrap_or("N5")
            .to_string();
        let norm_preset = if preset.trim().eq_ignore_ascii_case("full") {
            "full"
        } else {
            "quick"
        }
        .to_string();
        let ts = taken_at.unwrap_or_else(now_unix_sec).max(0);
        let now_m = now_unix_ms();
        let device_id = self.get_device_id()?;
        let id = format!("exam_{}_{}_{:x}", device_id, now_m, rand::random::<u32>());
        let section_scores_json = serde_json::to_string(&result.sections)?;
        let total_score = result.score_100.clamp(0, 100);

        self.conn.execute(
            "INSERT INTO exam_history
             (id, jlpt_level, preset, total_score, passed, section_scores_json, taken_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                id,
                level,
                norm_preset,
                total_score,
                if result.passed { 1 } else { 0 },
                section_scores_json,
                ts,
            ],
        )?;

        Ok(ExamHistoryRecord {
            id,
            jlpt_level: level,
            preset: norm_preset,
            total_score,
            passed: result.passed,
            section_scores: result.sections.clone(),
            taken_at: ts,
        })
    }

    /// Evaluate a JLPT mock exam and persist the graded attempt into `exam_history`.
    pub fn grade_jlpt_mock_exam(
        &self,
        level: &str,
        preset: &str,
        questions: &[ExamQuestion],
        selected_indices: &[i32],
        taken_at: Option<i64>,
    ) -> Result<ExamResult, KotoJpError> {
        let res = evaluate_jlpt_mock_exam(level, questions, selected_indices);
        if !questions.is_empty() {
            self.record_exam_history(&res, preset, taken_at)?;
        }
        Ok(res)
    }

    pub fn get_exam_history(
        &self,
        jlpt_level: &str,
        limit: i32,
    ) -> Result<Vec<ExamHistoryRecord>, KotoJpError> {
        let safe_limit = limit.clamp(1, 200);
        let level_opt = normalize_jlpt_filter(jlpt_level);

        let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<ExamHistoryRecord> {
            let sec_json: String = r.get(5)?;
            let section_scores =
                serde_json::from_str::<Vec<ExamSectionScore>>(&sec_json).unwrap_or_default();
            Ok(ExamHistoryRecord {
                id: r.get(0)?,
                jlpt_level: r.get(1)?,
                preset: r.get(2)?,
                total_score: r.get(3)?,
                passed: r.get::<_, i32>(4)? != 0,
                section_scores,
                taken_at: r.get(6)?,
            })
        };

        let mut out = Vec::new();
        if let Some(lvl) = level_opt {
            let mut stmt = self.conn.prepare(
                "SELECT id, jlpt_level, preset, total_score, passed, section_scores_json, taken_at
                 FROM exam_history
                 WHERE jlpt_level = ?1
                 ORDER BY taken_at DESC, id DESC
                 LIMIT ?2",
            )?;
            let rows = stmt.query_map(params![lvl, safe_limit], map_row)?;
            for r in rows {
                out.push(r?);
            }
        } else {
            let mut stmt = self.conn.prepare(
                "SELECT id, jlpt_level, preset, total_score, passed, section_scores_json, taken_at
                 FROM exam_history
                 ORDER BY taken_at DESC, id DESC
                 LIMIT ?1",
            )?;
            let rows = stmt.query_map(params![safe_limit], map_row)?;
            for r in rows {
                out.push(r?);
            }
        }
        Ok(out)
    }

    /// Generate a 2-minute 10-question adaptive Placement Test:
    /// 2 Kana + 2 N5 + 2 N4 + 2 N3 + 2 N2/N1.
    pub fn generate_placement_test(&self) -> Result<Vec<ExamQuestion>, KotoJpError> {
        let mut rng = thread_rng();
        let mut out: Vec<ExamQuestion> = Vec::with_capacity(10);

        // 1. 2 Kana questions (1 Hiragana + 1 Katakana)
        for (i, script) in ["hiragana", "katakana"].iter().enumerate() {
            let items = kana::list_kana_chart(script);
            let mut shuffled = items.clone();
            shuffled.shuffle(&mut rng);
            if let Some(target) = shuffled.first() {
                let mut others: Vec<&str> = items
                    .iter()
                    .filter(|k| k.romaji != target.romaji)
                    .map(|k| k.romaji.as_str())
                    .collect();
                others.shuffle(&mut rng);
                if let Some((options, correct_index)) =
                    build_unique_options(&target.romaji, others.into_iter(), &mut rng)
                {
                    let label = if *script == "hiragana" {
                        "Hiragana"
                    } else {
                        "Katakana"
                    };
                    out.push(ExamQuestion {
                        id: format!("place_kana_{}", i + 1),
                        section: "kana".to_string(),
                        source_id: target.kana.clone(),
                        prompt: format!("Chữ {label}「{}」đọc là gì?", target.kana),
                        passage_context: String::new(),
                        audio_text: target.kana.clone(),
                        options,
                        correct_index,
                        explanation_vi: format!(
                            "「{}」đọc là \"{}\" — {}",
                            target.kana, target.romaji, target.mnemonic_vi
                        ),
                    });
                }
            }
        }

        // 2. 2 questions each for N5, N4, N3, and 1 N2 + 1 N1
        let tiers: &[(&str, usize)] = &[("N5", 2), ("N4", 2), ("N3", 2), ("N2", 1), ("N1", 1)];
        for &(lvl, want) in tiers {
            let mut added = 0usize;
            if let Ok(qs) = self.generate_quiz_by_level(lvl, -1, "meaning", (want + 2) as i32) {
                for q in qs {
                    if added >= want {
                        break;
                    }
                    added += 1;
                    out.push(ExamQuestion {
                        id: format!("place_{}_{}", lvl.to_ascii_lowercase(), added),
                        section: lvl.to_string(),
                        source_id: q.vocab_id,
                        prompt: format!(
                            "[{lvl}] Nghĩa của「{}」({}) là gì?",
                            q.prompt, q.sub_prompt
                        ),
                        passage_context: String::new(),
                        audio_text: String::new(),
                        options: q.options,
                        correct_index: q.correct_index,
                        explanation_vi: format!("{} = {}", q.prompt, q.correct_answer),
                    });
                }
            }
            // Curated offline fallback if the DB does not have vocab loaded for this level yet
            while added < want {
                added += 1;
                out.push(fallback_placement_question(lvl, added));
            }
        }

        Ok(out)
    }
}

fn fallback_placement_question(level: &str, idx: usize) -> ExamQuestion {
    match (level, idx) {
        ("N5", 1) => ExamQuestion {
            id: "place_n5_1".into(),
            section: "N5".into(),
            source_id: String::new(),
            prompt: "[N5] Nghĩa của「学校」(がっこう) là gì?".into(),
            passage_context: String::new(),
            audio_text: String::new(),
            options: vec![
                "Trường học".into(),
                "Bệnh viện".into(),
                "Nhà ga".into(),
                "Thư viện".into(),
            ],
            correct_index: 0,
            explanation_vi: "学校 (がっこう / HỌC HIỆU) = Trường học.".into(),
        },
        ("N5", _) => ExamQuestion {
            id: "place_n5_2".into(),
            section: "N5".into(),
            source_id: String::new(),
            prompt: "[N5] Chọn câu đúng: 毎日日本語を（＿＿＿）。".into(),
            passage_context: String::new(),
            audio_text: String::new(),
            options: vec![
                "勉強します".into(),
                "勉強です".into(),
                "勉強にます".into(),
                "勉強います".into(),
            ],
            correct_index: 0,
            explanation_vi: "勉強します = học bài mỗi ngày.".into(),
        },
        ("N4", 1) => ExamQuestion {
            id: "place_n4_1".into(),
            section: "N4".into(),
            source_id: String::new(),
            prompt: "[N4] Nghĩa của「経験」(けいけん) là gì?".into(),
            passage_context: String::new(),
            audio_text: String::new(),
            options: vec![
                "Kế hoạch".into(),
                "Kinh nghiệm".into(),
                "Kết quả".into(),
                "Kinh tế".into(),
            ],
            correct_index: 1,
            explanation_vi: "経験 (けいけん / KINH NGHIỆM) = Kinh nghiệm.".into(),
        },
        ("N4", _) => ExamQuestion {
            id: "place_n4_2".into(),
            section: "N4".into(),
            source_id: String::new(),
            prompt: "[N4] Nghĩa của mẫu「〜ことができる」là gì?".into(),
            passage_context: String::new(),
            audio_text: String::new(),
            options: vec![
                "Phải làm gì".into(),
                "Có thể làm gì".into(),
                "Đã từng làm gì".into(),
                "Định làm gì".into(),
            ],
            correct_index: 1,
            explanation_vi: "V辞書形 + ことができる = Có thể làm việc gì đó.".into(),
        },
        ("N3", 1) => ExamQuestion {
            id: "place_n3_1".into(),
            section: "N3".into(),
            source_id: String::new(),
            prompt: "[N3] Nghĩa của「影響」(えいきょう) là gì?".into(),
            passage_context: String::new(),
            audio_text: String::new(),
            options: vec![
                "Ảnh hưởng".into(),
                "Ấn tượng".into(),
                "Nguyên nhân".into(),
                "Phương pháp".into(),
            ],
            correct_index: 0,
            explanation_vi: "影響 (えいきょう / ẢNH HƯỞNG) = Ảnh hưởng.".into(),
        },
        ("N3", _) => ExamQuestion {
            id: "place_n3_2".into(),
            section: "N3".into(),
            source_id: String::new(),
            prompt: "[N3] Mẫu「〜おかげで」mang sắc thái gì?".into(),
            passage_context: String::new(),
            audio_text: String::new(),
            options: vec![
                "Tại vì (kết quả xấu)".into(),
                "Nhờ có (kết quả tốt)".into(),
                "Mặc dù".into(),
                "Trong khi".into(),
            ],
            correct_index: 1,
            explanation_vi:
                "〜おかげで = Nhờ có... (biểu thị nguyên nhân dẫn đến kết quả tích cực).".into(),
        },
        ("N2", _) => ExamQuestion {
            id: "place_n2_1".into(),
            section: "N2".into(),
            source_id: String::new(),
            prompt: "[N2] Nghĩa của「把握」(はあく) là gì?".into(),
            passage_context: String::new(),
            audio_text: String::new(),
            options: vec![
                "Nắm bắt, hiểu rõ".into(),
                "Từ chối".into(),
                "Bảo tồn".into(),
                "Phân phối".into(),
            ],
            correct_index: 0,
            explanation_vi: "把握 (はあく / BẢ ÁC) = Nắm bắt tình hình, hiểu rõ.".into(),
        },
        _ => ExamQuestion {
            id: "place_n1_1".into(),
            section: "N1".into(),
            source_id: String::new(),
            prompt: "[N1] Nghĩa của mẫu「〜を余儀なくされる」là gì?".into(),
            passage_context: String::new(),
            audio_text: String::new(),
            options: vec![
                "Tình nguyện làm".into(),
                "Bị buộc phải làm (bất đắc dĩ)".into(),
                "Không thể ngừng lại".into(),
                "Càng ngày càng tăng".into(),
            ],
            correct_index: 1,
            explanation_vi:
                "〜を余儀なくされる = Bị buộc phải làm điều gì đó vì hoàn cảnh bất khả kháng."
                    .into(),
        },
    }
}

/// Evaluate a JLPT mock exam under JLPT pass criteria:
/// `score_100 >= 60` AND every non-empty section `score_pct >= 32`.
pub fn evaluate_jlpt_mock_exam(
    level: &str,
    questions: &[ExamQuestion],
    selected_indices: &[i32],
) -> ExamResult {
    let norm_level = normalize_jlpt_filter(level).unwrap_or("N5").to_string();
    let mut section_stats: HashMap<String, (i32, i32)> = HashMap::new();
    let mut section_order: Vec<String> = vec![
        "moji_goi".to_string(),
        "bunpou".to_string(),
        "dokkai".to_string(),
        "choukai".to_string(),
    ];

    let mut total_correct = 0i32;
    let total_questions = questions.len() as i32;
    let mut wrong_vocab_set: HashSet<String> = HashSet::new();
    let mut wrong_grammar_set: HashSet<String> = HashSet::new();
    let mut wrong_vocab_ids: Vec<String> = Vec::new();
    let mut wrong_grammar_ids: Vec<String> = Vec::new();

    for (i, q) in questions.iter().enumerate() {
        if !section_order.contains(&q.section) {
            section_order.push(q.section.clone());
        }
        let selected = selected_indices.get(i).copied().unwrap_or(-1);
        let is_correct = selected >= 0 && selected == q.correct_index;

        let entry = section_stats.entry(q.section.clone()).or_insert((0, 0));
        entry.1 += 1;
        if is_correct {
            entry.0 += 1;
            total_correct += 1;
        } else if !q.source_id.trim().is_empty() {
            match q.section.as_str() {
                "moji_goi" | "choukai" if wrong_vocab_set.insert(q.source_id.clone()) => {
                    wrong_vocab_ids.push(q.source_id.clone());
                }
                "bunpou" if wrong_grammar_set.insert(q.source_id.clone()) => {
                    wrong_grammar_ids.push(q.source_id.clone());
                }
                _ => {}
            }
        }
    }

    let mut sections: Vec<ExamSectionScore> = Vec::new();
    for sec in section_order {
        if let Some((correct, total)) = section_stats.get(&sec).copied() {
            let score_pct = if total > 0 {
                ((correct * 100) + total / 2) / total
            } else {
                0
            };
            let passed_section = total == 0 || score_pct >= 32;
            sections.push(ExamSectionScore {
                label_vi: section_label_vi(&sec).to_string(),
                section: sec,
                correct,
                total,
                score_pct,
                passed_section,
            });
        }
    }

    let score_100 = if total_questions > 0 {
        ((total_correct * 100) + total_questions / 2) / total_questions
    } else {
        0
    };
    let all_sections_passed = sections
        .iter()
        .filter(|s| s.total > 0)
        .all(|s| s.passed_section);
    let passed = total_questions > 0 && score_100 >= 60 && all_sections_passed;

    ExamResult {
        level: norm_level,
        total_correct,
        total_questions,
        score_100,
        passed,
        sections,
        wrong_vocab_ids,
        wrong_grammar_ids,
    }
}

/// Evaluate the 10-question placement test and map cleanly to `BEGINNER`, `N5`, `N4`, `N3`, `N2`, `N1`.
pub fn evaluate_placement_test(
    questions: &[ExamQuestion],
    selected_indices: &[i32],
) -> PlacementResult {
    let total = questions.len() as i32;
    let mut score = 0i32;
    let mut kana_correct = 0i32;
    let mut kana_total = 0i32;

    for (i, q) in questions.iter().enumerate() {
        let selected = selected_indices.get(i).copied().unwrap_or(-1);
        let ok = selected >= 0 && selected == q.correct_index;
        if ok {
            score += 1;
        }
        if q.section == "kana" {
            kana_total += 1;
            if ok {
                kana_correct += 1;
            }
        }
    }

    let pct = if total > 0 { (score * 100) / total } else { 0 };

    let (recommended_level, first_lesson_hint, summary_vi) = if (kana_total > 0
        && kana_correct == 0)
        || pct <= 20
    {
        (
            "BEGINNER",
            1,
            "Bạn nên bắt đầu từ bảng chữ cái Hiragana & Katakana cùng Bài 1 N5 để xây nền vững chắc.",
        )
    } else if pct <= 45 {
        (
            "N5",
            1,
            "Bạn đã nhận diện được chữ Kana cơ bản! Hãy bắt đầu lộ trình JLPT N5 từ Bài 1.",
        )
    } else if pct <= 65 {
        (
            "N4",
            26,
            "Nền tảng N5 của bạn khá ổn! Gợi ý bắt đầu từ JLPT N4 (Bài 26) để tăng tốc giao tiếp.",
        )
    } else if pct <= 80 {
        (
            "N3",
            51,
            "Bạn đã vững sơ cấp N5–N4! Lộ trình JLPT N3 (Bài 51) là bước tiến phù hợp nhất.",
        )
    } else if pct < 95 {
        (
            "N2",
            76,
            "Trình độ trung cấp của bạn rất tốt! Gợi ý ôn tập và mở rộng từ vựng JLPT N2 (Bài 76).",
        )
    } else {
        (
            "N1",
            101,
            "Xuất sắc! Bạn đã sẵn sàng chinh phục lộ trình cao cấp JLPT N1 (Bài 101).",
        )
    };

    PlacementResult {
        recommended_level: recommended_level.to_string(),
        score,
        total,
        summary_vi: summary_vi.to_string(),
        first_lesson_hint,
    }
}
