use super::quiz::build_unique_options;
use super::{normalize_jlpt_filter, Database};
use crate::error::KotoJpError;
use crate::kana;
use crate::models::{
    ExamQuestion, ExamResult, ExamSectionScore, ExamSession, PlacementResult, VocabEntry,
};
use rand::seq::SliceRandom;
use rand::thread_rng;
use std::collections::{HashMap, HashSet};

fn section_label_vi(section: &str) -> &'static str {
    match section {
        "moji_goi" => "Từ vựng & Chữ Hán (文字・語彙)",
        "bunpou" => "Ngữ pháp (文法)",
        "dokkai" => "Đọc hiểu (読解)",
        "choukai" => "Nghe hiểu (聴解)",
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

        let reading_cnt = (want / 2).max(1) as i32;
        let meaning_cnt = (want - reading_cnt as usize).max(1) as i32;

        let mut raw = self.generate_quiz_by_level(level, -1, "reading", reading_cnt + 2)?;
        raw.extend(self.generate_quiz_by_level(level, -1, "meaning", meaning_cnt + 2)?);
        if raw.len() < want {
            raw.extend(self.generate_quiz_by_level("", -1, "meaning", (want * 2) as i32)?);
        }
        raw.shuffle(rng);

        for q in raw {
            if out.len() >= want {
                break;
            }
            if !used_ids.insert(q.vocab_id.clone()) {
                continue;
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

        let fb_want = (want * 2 / 3).max(1) as i32;
        let mut raw = self.generate_grammar_quiz_by_mode(level, "fill_blank", fb_want + 2)?;
        raw.extend(self.generate_grammar_quiz_by_mode(level, "meaning", want as i32)?);
        if raw.len() < want {
            raw.extend(self.generate_grammar_quiz_by_mode("", "fill_blank", want as i32)?);
            raw.extend(self.generate_grammar_quiz_by_mode("", "meaning", want as i32)?);
        }
        raw.shuffle(rng);

        for q in raw {
            if out.len() >= want {
                break;
            }
            if !used_ids.insert(q.vocab_id.clone()) {
                continue;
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
        }

        // Graceful fallback if grammar table is sparse in a minimal test DB
        if out.len() < want {
            let need = (want - out.len()) as i32;
            let fb = self.generate_quiz_by_level(level, -1, "fill_blank", need + 2)?;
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
        if passages.is_empty() {
            passages = self.load_reading_pool(None)?;
        } else {
            let total_available: usize = passages.iter().map(|p| p.questions.len()).sum();
            if total_available < want {
                let mut more = self.load_reading_pool(None)?;
                let existing: HashSet<String> = passages.iter().map(|p| p.id.clone()).collect();
                more.retain(|p| !existing.contains(&p.id));
                passages.extend(more);
            }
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

        // Graceful fallback if no reading pack is loaded yet: contextual sentence fill-blank
        if out.len() < want {
            let need = (want - out.len()) as i32;
            let mut fb = self.generate_quiz_by_level(level, -1, "fill_blank", need + 4)?;
            if fb.len() < need as usize {
                fb.extend(self.generate_quiz_by_level("", -1, "fill_blank", need + 4)?);
            }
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
        let sample_size = (want * 5).max(80) as i32;
        let mut pool = self.load_quiz_pool(Some(level), -1, sample_size)?;
        if pool.len() < 4 {
            pool = self.load_quiz_pool(None, -1, sample_size)?;
        }
        if pool.len() < 4 {
            return Ok(out);
        }

        let mut candidates = pool.clone();
        candidates.shuffle(rng);
        let mut used_ids: HashSet<String> = HashSet::new();

        for target in candidates {
            if out.len() >= want {
                break;
            }
            if !used_ids.insert(target.id.clone()) {
                continue;
            }
            let use_sentence = !target.example_jp.trim().is_empty()
                && !target.example_vi.trim().is_empty()
                && pool
                    .iter()
                    .filter(|v| v.id != target.id && !v.example_vi.trim().is_empty())
                    .count()
                    >= 3;

            let mut distractors: Vec<&VocabEntry> =
                pool.iter().filter(|v| v.id != target.id).collect();
            distractors.shuffle(rng);

            let (audio_text, prompt, correct_str, opts_opt, explanation_vi) = if use_sentence {
                let opts = build_unique_options(
                    &target.example_vi,
                    distractors.iter().map(|d| d.example_vi.as_str()),
                    rng,
                );
                (
                    target.example_jp.clone(),
                    "Nghe câu tiếng Nhật và chọn nghĩa tiếng Việt đúng:".to_string(),
                    target.example_vi.clone(),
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
                    target.meaning.clone(),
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
            let _ = correct_str;
            let idx = out.len() + 1;
            out.push(ExamQuestion {
                id: format!("choukai_{idx}"),
                section: "choukai".to_string(),
                source_id: target.id,
                prompt,
                passage_context: String::new(),
                audio_text,
                options,
                correct_index,
                explanation_vi,
            });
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
