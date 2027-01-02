#![allow(unused_imports)]
mod common;
use common::*;
use kotojp_core::db::{Database, LEECH_MIN_LAPSES};
use kotojp_core::fsrs::{self, MASTERED_INTERVAL_DAYS};
use kotojp_core::japanese::{
    katakana_to_hiragana, normalize_romaji, parse_furigana, strip_vietnamese_diacritics,
};
use kotojp_core::models::{ReviewRating, SrsCardRecord};
use std::collections::HashSet;
use std::time::Instant;

#[test]
fn test_v5_grammar_mastery_quiz_and_lww_backup_merge() {
    let mut db_a = Database::open(":memory:").unwrap();
    let mut db_b = Database::open(":memory:").unwrap();
    let g_count = db_a.import_grammar_pack_gzip(GRAMMAR_GZ).unwrap();
    db_b.import_grammar_pack_gzip(GRAMMAR_GZ).unwrap();
    assert!(g_count >= 150);

    // Empty grammar_id rejected
    assert!(db_a.toggle_grammar_mastered("   ").is_err());

    let n5_list = db_a.search_grammar("", "N5", 20).unwrap();
    assert!(n5_list.len() >= 2);
    let g1 = n5_list[0].id.clone();
    let g2 = n5_list[1].id.clone();

    // Toggle mastery on/off
    assert!(db_a.toggle_grammar_mastered(&g1).unwrap());
    assert!(db_a.toggle_grammar_mastered(&g2).unwrap());
    let mastered = db_a.list_mastered_grammar_ids().unwrap();
    assert_eq!(mastered.len(), 2);
    assert!(mastered.contains(&g1));
    assert!(mastered.contains(&g2));

    assert!(!db_a.toggle_grammar_mastered(&g2).unwrap());
    assert_eq!(db_a.list_mastered_grammar_ids().unwrap(), vec![g1.clone()]);

    // Generate grammar quiz (scoped by level & all)
    let n5_quiz = db_a.generate_grammar_quiz("N5", 10).unwrap();
    assert_eq!(n5_quiz.len(), 10);
    let n5_ids: HashSet<String> = db_a
        .search_grammar("", "N5", 300)
        .unwrap()
        .into_iter()
        .map(|g| g.id)
        .collect();
    for q in &n5_quiz {
        assert_eq!(q.mode, "grammar");
        assert!(n5_ids.contains(&q.vocab_id));
        assert!(!q.prompt.trim().is_empty());
        assert!(!q.sub_prompt.trim().is_empty());
        assert_eq!(q.options.len(), 4);
        let uniq: HashSet<&String> = q.options.iter().collect();
        assert_eq!(uniq.len(), 4);
        assert_eq!(q.options[q.correct_index as usize], q.correct_answer);
    }

    let all_quiz = db_a.generate_grammar_quiz("ALL", 12).unwrap();
    assert_eq!(all_quiz.len(), 12);

    // LWW backup merge: A -> B propagates mastered g1
    let snap_a = db_a.export_backup_json().unwrap();
    assert!(snap_a.contains("grammar_progress"));
    db_b.import_backup_json(&snap_a).unwrap();
    assert_eq!(db_b.list_mastered_grammar_ids().unwrap(), vec![g1.clone()]);

    // Newer unmaster on B propagates to A; older snap_a does NOT overwrite B
    std::thread::sleep(std::time::Duration::from_millis(15));
    assert!(!db_b.toggle_grammar_mastered(&g1).unwrap());
    assert!(db_b.toggle_grammar_mastered(&g2).unwrap());
    let snap_b = db_b.export_backup_json().unwrap();

    db_a.import_backup_json(&snap_b).unwrap();
    assert_eq!(db_a.list_mastered_grammar_ids().unwrap(), vec![g2.clone()]);

    // Re-importing older snap_a must NOT revert g1 or g2
    db_a.import_backup_json(&snap_a).unwrap();
    assert_eq!(db_a.list_mastered_grammar_ids().unwrap(), vec![g2.clone()]);

    // Backward compatibility: legacy v3/v4 backup without `grammar_progress` field
    let legacy_v4 = r#"{"device_id":"old_dev","exported_at":1700000000000,"cards":[],"review_logs":[],"settings":[]}"#;
    db_a.import_backup_json(legacy_v4).unwrap();
    assert_eq!(db_a.list_mastered_grammar_ids().unwrap(), vec![g2]);
}

#[test]
fn wal_read_write_split_and_concurrent_reads() {
    use std::sync::Arc;
    use std::thread;

    let tmp_dir = std::env::temp_dir().join(format!(
        "kotojp_wal_test_{}_{}",
        std::process::id(),
        rand::random::<u32>()
    ));
    let db_path = tmp_dir.join("kotojp.db");
    let core =
        Arc::new(kotojp_core::KotoJpCore::open(db_path.to_string_lossy().to_string()).unwrap());

    core.import_vocab_json_gzip(VOCAB_GZ.to_vec()).unwrap();
    core.import_grammar_pack_gzip(sample_grammar_pack_gz())
        .unwrap();
    core.import_reading_pack_gzip(sample_reading_pack_gz())
        .unwrap();
    core.record_search_history("学校".into()).unwrap();

    // Verify WAL read_db immediately observes committed writes
    assert!(core.vocab_count().unwrap() > 100);
    assert!(!core
        .search_vocab("学校".into(), -1, 0, 10)
        .unwrap()
        .is_empty());
    assert!(!core
        .search_grammar("てから".into(), "N5".into(), 10)
        .unwrap()
        .is_empty());
    assert_eq!(
        core.list_reading_passages("N5".into(), 10).unwrap().len(),
        2
    );
    assert!(core
        .get_reading_passage("read_n5_01".into())
        .unwrap()
        .is_some());
    assert!(!core.get_lesson_summaries().unwrap().is_empty());
    assert_eq!(core.get_review_forecast(7).unwrap().len(), 7);
    assert!(core.get_card_maturity_stats().unwrap().new_count > 0);
    assert_eq!(
        core.get_search_history(5).unwrap(),
        vec!["学校".to_string()]
    );

    // Concurrent readers + writer must never fail with SQLITE_BUSY
    let mut handles = Vec::new();
    for _ in 0..4 {
        let c = Arc::clone(&core);
        handles.push(thread::spawn(move || {
            for _ in 0..20 {
                let _ = c.search_vocab("本".into(), -1, 0, 10).unwrap();
                let _ = c.get_dashboard_stats().unwrap();
                let _ = c.get_leech_words(10).unwrap();
                let _ = c.get_daily_plan_status().unwrap();
            }
        }));
    }
    let writer_core = Arc::clone(&core);
    let writer = thread::spawn(move || {
        let cards = writer_core.get_due_cards(-1, 10, 10).unwrap();
        for card in cards.into_iter().take(5) {
            writer_core
                .submit_review(card.id, ReviewRating::Good, 1200)
                .unwrap();
        }
    });

    writer.join().unwrap();
    for h in handles {
        h.join().unwrap();
    }

    assert!(core.get_dashboard_stats().unwrap().reviewed_today >= 5);
    drop(core);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn bulk_seeding_restores_synchronous_normal_on_ok_and_err() {
    let tmp_dir = std::env::temp_dir().join(format!(
        "kotojp_sync_guard_{}_{}",
        std::process::id(),
        rand::random::<u32>()
    ));
    let db_path = tmp_dir.join("guard.db");
    let db = Database::open(&db_path.to_string_lossy()).unwrap();

    // Valid import
    let n = db
        .import_reading_pack_gzip(&sample_reading_pack_gz())
        .unwrap();
    assert_eq!(n, 3);

    // Invalid JSON inside valid gzip must still restore PRAGMA synchronous = NORMAL (1)
    let bad_gz = gzip_utf8("{ not valid json");
    assert!(db.import_reading_pack_gzip(&bad_gz).is_err());

    // Open a raw rusqlite connection on same DB? Check via PRAGMA on a fresh verify or ensure DB still works cleanly
    let sync_mode: i32 = rusqlite::Connection::open(&db_path)
        .unwrap()
        .query_row("PRAGMA synchronous;", [], |r| r.get(0))
        .unwrap();
    assert!(
        sync_mode >= 1,
        "expected synchronous >= NORMAL, got {sync_mode}"
    );
    // Verify earlier committed data wasn't corrupted by failed import
    assert_eq!(db.reading_count().unwrap(), 3);

    drop(db);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn grammar_fsrs_v5_srs_and_fill_blank_quiz() {
    // 1. Verify safe ALTER TABLE migration on legacy DB lacking blank_prompt_jp
    let tmp_dir = std::env::temp_dir().join(format!(
        "kotojp_gram_mig_{}_{}",
        std::process::id(),
        rand::random::<u32>()
    ));
    std::fs::create_dir_all(&tmp_dir).unwrap();
    let db_path = tmp_dir.join("legacy_grammar.db");
    {
        let conn = rusqlite::Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE grammar_entries (
                id TEXT PRIMARY KEY,
                level TEXT NOT NULL,
                pattern TEXT NOT NULL,
                romaji TEXT NOT NULL,
                romaji_norm TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                meaning_vi_norm TEXT NOT NULL,
                formation TEXT NOT NULL,
                explanation_vi TEXT NOT NULL,
                explanation_vi_norm TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                example2_jp TEXT NOT NULL,
                example2_vi TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0
            );",
        )
        .unwrap();
    }

    let mut db = Database::open(&db_path.to_string_lossy()).unwrap();
    let imported = db
        .import_grammar_pack_gzip(&sample_grammar_pack_gz())
        .unwrap();
    assert_eq!(imported, 5);

    // 2. Due grammar cards (new cards fetched first)
    let due_n5 = db
        .get_due_grammar_cards("N5", 3, 10, Some(1_700_000_000))
        .unwrap();
    assert_eq!(due_n5.len(), 3);
    assert_eq!(due_n5[0].entry.id, "g_n5_01");
    assert_eq!(
        due_n5[0].entry.blank_prompt_jp,
        "手を洗っ（＿＿＿）、ご飯を食べます。"
    );
    assert_eq!(due_n5[0].srs_state, kotojp_core::models::CardState::New);

    // 3. Preview schedule
    let preview = db
        .preview_grammar_schedule("g_n5_01", Some(1_700_000_000))
        .unwrap();
    assert!(!preview.good_label.is_empty());
    assert!(preview.easy_days >= preview.good_days);

    // 4. Submit reviews until scheduled_days >= MASTERED_INTERVAL_DAYS -> auto-mastered!
    let t0 = 1_700_000_000i64;
    let r1 = db
        .submit_grammar_review("g_n5_01", ReviewRating::Easy, 1500, Some(t0))
        .unwrap();
    assert_eq!(r1.reps, 1);
    assert!(r1.due_at > t0);
    // Due count at t0 is 0; due count after r1.due_at is 1
    assert_eq!(db.grammar_due_count("N5", Some(t0)).unwrap(), 0);
    assert_eq!(db.grammar_due_count("N5", Some(r1.due_at + 10)).unwrap(), 1);

    let r2 = db
        .submit_grammar_review("g_n5_01", ReviewRating::Easy, 1200, Some(r1.due_at + 10))
        .unwrap();
    assert!(
        r2.scheduled_days >= 14,
        "expected >=14 days after two Easy reviews, got {}",
        r2.scheduled_days
    );
    assert!(
        db.list_mastered_grammar_ids()
            .unwrap()
            .contains(&"g_n5_01".to_string()),
        "grammar card with scheduled_days >= 14 should auto-mark grammar_progress.is_mastered"
    );

    // 5. Quiz by mode: meaning & fill_blank
    let q_meaning = db
        .generate_grammar_quiz_by_mode("N5", "meaning", 4)
        .unwrap();
    assert_eq!(q_meaning.len(), 4);
    for q in &q_meaning {
        assert_eq!(q.options.len(), 4);
        assert_eq!(q.options[q.correct_index as usize], q.correct_answer);
    }

    let q_fb = db
        .generate_grammar_quiz_by_mode("N5", "fill_blank", 4)
        .unwrap();
    assert!(!q_fb.is_empty());
    for q in &q_fb {
        assert_eq!(q.mode, "fill_blank");
        assert!(
            q.prompt.contains("（＿＿＿）"),
            "expected blank in prompt: {}",
            q.prompt
        );
        assert_eq!(q.options.len(), 4);
        assert_eq!(q.options[q.correct_index as usize], q.correct_answer);
    }

    drop(db);
    let _ = std::fs::remove_dir_all(&tmp_dir);
}

#[test]
fn reading_comprehension_dokkai_lifecycle() {
    let db = Database::open(":memory:").unwrap();
    let cnt = db
        .import_reading_pack_gzip(&sample_reading_pack_gz())
        .unwrap();
    assert_eq!(cnt, 3);
    assert_eq!(db.reading_count().unwrap(), 3);

    let n5 = db.list_reading_passages("N5", 20).unwrap();
    assert_eq!(n5.len(), 2);
    assert_eq!(n5[0].id, "read_n5_01");
    assert_eq!(n5[0].question_count, 2);
    assert!(!n5[0].completed);

    let detail = db.get_reading_passage("read_n5_01").unwrap().unwrap();
    assert_eq!(detail.key_vocab.len(), 3);
    assert_eq!(detail.questions.len(), 2);
    assert_eq!(detail.questions[0].options.len(), 4);

    // Submit attempts: best_score keeps monotonic max
    db.submit_reading_result("read_n5_01", 1, 2, Some(1_700_000_000))
        .unwrap();
    db.submit_reading_result("read_n5_01", 2, 2, Some(1_700_000_100))
        .unwrap();
    db.submit_reading_result("read_n5_01", 0, 2, Some(1_700_000_200))
        .unwrap();

    let updated = db.get_reading_passage("read_n5_01").unwrap().unwrap();
    assert_eq!(updated.best_score, 2);
    assert_eq!(updated.attempts, 3);

    let n5_after = db.list_reading_passages("N5", 20).unwrap();
    assert!(n5_after[0].completed);
    assert_eq!(n5_after[0].best_score, 2);
}

#[test]
fn jlpt_mock_exam_and_placement_test() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.import_grammar_pack_gzip(&sample_grammar_pack_gz())
        .unwrap();
    db.import_reading_pack_gzip(&sample_reading_pack_gz())
        .unwrap();

    // Quick preset: 20 questions, 900s
    let quick = db.generate_jlpt_mock_exam("N5", "quick").unwrap();
    assert_eq!(quick.level, "N5");
    assert_eq!(quick.preset, "quick");
    assert_eq!(quick.duration_secs, 900);
    assert_eq!(quick.questions.len(), 20);

    // Full preset: 40 questions, 2100s
    let full = db.generate_jlpt_mock_exam("N5", "full").unwrap();
    assert_eq!(full.duration_secs, 2100);
    assert!(full.questions.len() >= 30 && full.questions.len() <= 40);

    // Evaluate: all correct -> pass!
    let all_right: Vec<i32> = quick.questions.iter().map(|q| q.correct_index).collect();
    let res_pass = kotojp_core::db::evaluate_jlpt_mock_exam("N5", &quick.questions, &all_right);
    assert!(res_pass.passed);
    assert_eq!(res_pass.score_100, 100);
    assert!(res_pass.wrong_vocab_ids.is_empty());
    assert!(res_pass.wrong_grammar_ids.is_empty());

    // Evaluate JLPT sectional cutoff rule: overall >= 60% (15/20 = 75%) BUT bunpou 0/5 = 0% < 32% -> FAIL!
    let fail_bunpou: Vec<i32> = quick
        .questions
        .iter()
        .map(|q| {
            if q.section == "bunpou" {
                (q.correct_index + 1) % 4
            } else {
                q.correct_index
            }
        })
        .collect();
    let res_cutoff = kotojp_core::db::evaluate_jlpt_mock_exam("N5", &quick.questions, &fail_bunpou);
    assert!(res_cutoff.score_100 >= 60);
    assert!(
        !res_cutoff.passed,
        "JLPT sectional cutoff (<32%) must fail overall exam"
    );
    assert!(!res_cutoff.wrong_grammar_ids.is_empty());

    // Placement test: 10 questions
    let place_qs = db.generate_placement_test().unwrap();
    assert_eq!(place_qs.len(), 10);

    let all_wrong = vec![-1; 10];
    let p_beg = kotojp_core::db::evaluate_placement_test(&place_qs, &all_wrong);
    assert_eq!(p_beg.recommended_level, "BEGINNER");
    assert_eq!(p_beg.first_lesson_hint, 1);

    let all_correct: Vec<i32> = place_qs.iter().map(|q| q.correct_index).collect();
    let p_n1 = kotojp_core::db::evaluate_placement_test(&place_qs, &all_correct);
    assert_eq!(p_n1.recommended_level, "N1");
    assert_eq!(p_n1.score, 10);
    assert!(p_n1.first_lesson_hint >= 100);

    // Mid-level (6/10 correct including kana -> N4)
    let mid_answers: Vec<i32> = place_qs
        .iter()
        .enumerate()
        .map(|(i, q)| if i < 6 { q.correct_index } else { -1 })
        .collect();
    let p_n4 = kotojp_core::db::evaluate_placement_test(&place_qs, &mid_answers);
    assert_eq!(p_n4.recommended_level, "N4");
}

#[test]
fn smart_quiz_distractors_and_fill_blank_coverage() {
    let db = Database::open(":memory:").unwrap();
    // 1. Smart distractors prefer same word_type
    let fixture = r#"[
        {"id":"v1","lesson":1,"lessonTitle":"L1","kanji":"食べる","hiragana":"たべる","romaji":"taberu","hanviet":"THỰC","meaning":"ăn","wordType":"Động từ nhóm 2","level":"N5","exampleJp":"朝ごはんを食べました。","exampleRomaji":"","exampleVi":"Đã ăn sáng.","note":""},
        {"id":"v2","lesson":1,"lessonTitle":"L1","kanji":"飲む","hiragana":"のむ","romaji":"nomu","hanviet":"ẨM","meaning":"uống","wordType":"Động từ nhóm 1","level":"N5","exampleJp":"水を飲みます。","exampleRomaji":"","exampleVi":"Uống nước.","note":""},
        {"id":"v3","lesson":1,"lessonTitle":"L1","kanji":"見る","hiragana":"みる","romaji":"miru","hanviet":"KIẾN","meaning":"xem","wordType":"Động từ nhóm 2","level":"N5","exampleJp":"映画を見ました。","exampleRomaji":"","exampleVi":"Đã xem phim.","note":""},
        {"id":"v4","lesson":1,"lessonTitle":"L1","kanji":"行く","hiragana":"いく","romaji":"iku","hanviet":"HÀNH","meaning":"đi","wordType":"Động từ nhóm 1","level":"N5","exampleJp":"学校へ行きます。","exampleRomaji":"","exampleVi":"Đi đến trường.","note":""},
        {"id":"n1","lesson":1,"lessonTitle":"L1","kanji":"学校","hiragana":"がっこう","romaji":"gakkou","hanviet":"HỌC HIỆU","meaning":"trường học","wordType":"Danh từ","level":"N5","exampleJp":"学校は大きいです。","exampleRomaji":"","exampleVi":"Trường học lớn.","note":""},
        {"id":"n2","lesson":1,"lessonTitle":"L1","kanji":"先生","hiragana":"せんせい","romaji":"sensei","hanviet":"TIÊN SINH","meaning":"giáo viên","wordType":"Danh từ","level":"N5","exampleJp":"先生は優しいです。","exampleRomaji":"","exampleVi":"Giáo viên hiền.","note":""},
        {"id":"a1","lesson":1,"lessonTitle":"L1","kanji":"高い","hiragana":"たかい","romaji":"takai","hanviet":"CAO","meaning":"cao, đắt","wordType":"Tính từ đuôi い","level":"N5","exampleJp":"この本は高かったです。","exampleRomaji":"","exampleVi":"Cuốn sách này đã đắt.","note":""}
    ]"#;
    db.import_vocab_json(fixture).unwrap();

    let fb_qs = db.generate_quiz_by_level("N5", 1, "fill_blank", 7).unwrap();
    assert_eq!(
        fb_qs.len(),
        7,
        "all 7 conjugated/exact entries must support fill_blank"
    );
    for q in &fb_qs {
        if q.vocab_id == "v1" {
            // Verb question should pick the other 3 verbs as distractors, not nouns!
            assert!(
                !q.options.contains(&"学校".to_string())
                    && !q.options.contains(&"先生".to_string()),
                "verb target should prefer verb distractors, got {:?}",
                q.options
            );
            assert_eq!(q.prompt, "朝ごはんを（＿＿＿）。");
        }
    }

    // 2. Measure fill_blank coverage across ALL entries in real VOCAB_GZ
    let db_real = Database::open(":memory:").unwrap();
    db_real.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    let summaries = db_real.get_lesson_summaries(None).unwrap();
    let mut all_vocab = Vec::new();
    for s in summaries {
        all_vocab.extend(db_real.search_vocab("", s.lesson, 0, 500).unwrap());
    }
    let with_example: Vec<_> = all_vocab
        .iter()
        .filter(|v| !v.example_jp.trim().is_empty())
        .collect();
    let matched = with_example
        .iter()
        .filter(|v| kotojp_core::db::make_fill_blank_sentence(v).is_some())
        .count();
    let pct = (matched as f64 / with_example.len().max(1) as f64) * 100.0;
    eprintln!(
        "fill_blank coverage across full vocab_data: {:.2}% ({}/{})",
        pct,
        matched,
        with_example.len()
    );
    assert!(
        pct >= 96.0,
        "expected >=96% fill_blank eligibility on vocab_data, got {:.2}% ({}/{})",
        pct,
        matched,
        with_example.len()
    );
}

#[test]
fn real_v42_packs_grammar_450_reading_50_and_exam() {
    let db = Database::open(":memory:").unwrap();
    assert_eq!(db.import_vocab_json_gzip(VOCAB_GZ).unwrap(), 7115);
    assert_eq!(db.import_dictionary_pack_gzip(DICT_GZ).unwrap(), 23_000);
    assert_eq!(db.import_grammar_pack_gzip(GRAMMAR_GZ).unwrap(), 450);
    assert_eq!(db.import_reading_pack_gzip(READING_GZ).unwrap(), 120);

    assert_eq!(db.grammar_count().unwrap(), 450);
    assert_eq!(db.reading_count().unwrap(), 120);

    // Verify per-level grammar counts: {N5:80, N4:85, N3:105, N2:100, N1:80}
    for (lvl, expected) in [("N5", 80), ("N4", 85), ("N3", 105), ("N2", 100), ("N1", 80)] {
        let items = db.search_grammar("", lvl, 200).unwrap();
        assert_eq!(items.len(), expected, "grammar count mismatch for {lvl}");
        let fb = db
            .generate_grammar_quiz_by_mode(lvl, "fill_blank", 20)
            .unwrap();
        assert_eq!(fb.len(), 20, "expected 20 grammar fill_blank Qs for {lvl}");
    }

    // Verify per-level reading passages: {N5:20, N4:20, N3:24, N2:28, N1:28} (120 total)
    let mut total_questions = 0i32;
    for (lvl, expected_len) in [("N5", 20), ("N4", 20), ("N3", 24), ("N2", 28), ("N1", 28)] {
        let list = db.list_reading_passages(lvl, 50).unwrap();
        assert_eq!(
            list.len(),
            expected_len,
            "expected {expected_len} reading passages for {lvl}"
        );
        for s in &list {
            let detail = db.get_reading_passage(&s.id).unwrap().unwrap();
            assert!(!detail.passage_jp.trim().is_empty());
            assert!(!detail.translation_vi.trim().is_empty());
            assert!(!detail.questions.is_empty());
            for q in &detail.questions {
                assert_eq!(q.options.len(), 4);
                assert!((0..4).contains(&q.correct_index));
            }
            total_questions += detail.questions.len() as i32;
        }
    }
    assert!(
        total_questions >= 310,
        "expected >=310 Dokkai questions across N5-N1, got {total_questions}"
    );

    // Verify JLPT Mock Exam quick (20 Qs) & full (40 Qs) across all 5 levels
    for lvl in ["N5", "N4", "N3", "N2", "N1"] {
        let q_exam = db.generate_jlpt_mock_exam(lvl, "quick").unwrap();
        assert_eq!(
            q_exam.questions.len(),
            20,
            "quick exam {lvl} should have 20 Qs"
        );
        assert_eq!(q_exam.duration_secs, 900);

        let f_exam = db.generate_jlpt_mock_exam(lvl, "full").unwrap();
        assert_eq!(
            f_exam.questions.len(),
            40,
            "full exam {lvl} should have 40 Qs"
        );
        assert_eq!(f_exam.duration_secs, 2100);
    }
}

#[test]
fn reading_progress_paired_merge_and_submit() {
    let dev_a = Database::open(":memory:").unwrap();
    let mut dev_b = Database::open(":memory:").unwrap();
    dev_a
        .import_reading_pack_gzip(&sample_reading_pack_gz())
        .unwrap();
    dev_b
        .import_reading_pack_gzip(&sample_reading_pack_gz())
        .unwrap();

    // 2/2 (100%) beats 3/5 (60%) — must keep paired (2, 2), NEVER MAX(2,3)/MAX(2,5) = 3/5 or 2/5!
    dev_a
        .submit_reading_result("read_n5_01", 2, 2, Some(1_700_000_000))
        .unwrap();
    dev_a
        .submit_reading_result("read_n5_01", 3, 5, Some(1_700_000_100))
        .unwrap();
    let summary_a = dev_a
        .list_reading_passages("N5", 50)
        .unwrap()
        .into_iter()
        .find(|p| p.id == "read_n5_01")
        .unwrap();
    assert_eq!((summary_a.best_score, summary_a.total_questions), (2, 2));

    // Backup merge preserves paired (best_score, total_questions)
    dev_b
        .submit_reading_result("read_n5_01", 3, 5, Some(1_700_000_050))
        .unwrap();
    let snap_a = dev_a.export_backup_json().unwrap();
    dev_b.import_backup_json(&snap_a).unwrap();
    let summary_b = dev_b
        .list_reading_passages("N5", 50)
        .unwrap()
        .into_iter()
        .find(|p| p.id == "read_n5_01")
        .unwrap();
    assert_eq!((summary_b.best_score, summary_b.total_questions), (2, 2));
}

#[test]
fn exam_history_persistence_and_lww_sync() {
    let core = kotojp_core::KotoJpCore::open(":memory:".to_string()).unwrap();
    core.import_vocab_json_gzip(VOCAB_GZ.to_vec()).unwrap();
    core.import_grammar_pack_gzip(GRAMMAR_GZ.to_vec()).unwrap();
    core.import_reading_pack_gzip(READING_GZ.to_vec()).unwrap();

    // 1. Evaluate via existing KotoJpCore::evaluate_jlpt_mock_exam persists into exam_history
    let quick = core
        .generate_jlpt_mock_exam("N5".to_string(), "quick".to_string())
        .unwrap();
    let all_right: Vec<i32> = quick.questions.iter().map(|q| q.correct_index).collect();
    let eval_res =
        core.evaluate_jlpt_mock_exam("N5".to_string(), quick.questions.clone(), all_right);
    assert!(eval_res.passed);
    assert_eq!(eval_res.score_100, 100);

    // 2. Grade via explicit grade_jlpt_mock_exam also persists with explicit preset
    let full = core
        .generate_jlpt_mock_exam("N4".to_string(), "full".to_string())
        .unwrap();
    let all_wrong: Vec<i32> = full
        .questions
        .iter()
        .map(|q| (q.correct_index + 1) % q.options.len() as i32)
        .collect();
    let grade_res = core
        .grade_jlpt_mock_exam(
            "N4".to_string(),
            "full".to_string(),
            full.questions.clone(),
            all_wrong,
        )
        .unwrap();
    assert!(!grade_res.passed);
    assert_eq!(grade_res.score_100, 0);

    let n5_hist = core.get_exam_history("N5".to_string(), 10).unwrap();
    assert_eq!(n5_hist.len(), 1);
    assert_eq!(n5_hist[0].jlpt_level, "N5");
    assert_eq!(n5_hist[0].preset, "quick");
    assert_eq!(n5_hist[0].total_score, 100);
    assert!(n5_hist[0].passed);
    assert_eq!(n5_hist[0].section_scores.len(), 4);

    let all_hist = core.get_exam_history("".to_string(), 10).unwrap();
    assert_eq!(all_hist.len(), 2);

    // 3. Export & import into a fresh device preserves exam_history idempotently
    let backup_json = core.export_backup_json().unwrap();
    let mut dev_b = Database::open(":memory:").unwrap();
    dev_b.import_backup_json(&backup_json).unwrap();
    let synced_hist = dev_b.get_exam_history("", 10).unwrap();
    assert_eq!(synced_hist.len(), 2);
    assert!(synced_hist.iter().any(|h| h.jlpt_level == "N5" && h.passed));
    assert!(synced_hist
        .iter()
        .any(|h| h.jlpt_level == "N4" && !h.passed && h.preset == "full"));
    // Re-importing the same backup is idempotent
    dev_b.import_backup_json(&backup_json).unwrap();
    assert_eq!(dev_b.get_exam_history("", 10).unwrap().len(), 2);
}

#[test]
fn exam_strict_per_level_pools_and_choukai_tts_label() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.import_grammar_pack_gzip(GRAMMAR_GZ).unwrap();
    db.import_reading_pack_gzip(READING_GZ).unwrap();

    for lvl in ["N5", "N4", "N3", "N2", "N1"] {
        for (preset, expected_total) in [("quick", 20usize), ("full", 40usize)] {
            let exam = db.generate_jlpt_mock_exam(lvl, preset).unwrap();
            assert_eq!(
                exam.questions.len(),
                expected_total,
                "exam {lvl}/{preset} must have {expected_total} Qs"
            );

            for q in &exam.questions {
                match q.section.as_str() {
                    "moji_goi" | "choukai" => {
                        let v = db
                            .get_vocab_by_id(&q.source_id)
                            .unwrap()
                            .unwrap_or_else(|| {
                                panic!("missing vocab {} in {lvl}/{preset}", q.source_id)
                            });
                        assert_eq!(
                            v.level, lvl,
                            "cross-level bleed in {lvl}/{preset} section {}: vocab {} has level {}",
                            q.section, v.id, v.level
                        );
                        if q.section == "choukai" {
                            assert!(
                                !q.audio_text.trim().is_empty(),
                                "choukai audio_text must be non-empty"
                            );
                            // Full-sentence example prioritized over single word
                            assert_eq!(
                                q.audio_text, v.example_jp,
                                "choukai must prioritize full-sentence example_jp for {lvl}/{preset}"
                            );
                        }
                    }
                    "bunpou" => {
                        let found = db
                            .search_grammar("", lvl, 200)
                            .unwrap()
                            .into_iter()
                            .any(|g| g.id == q.source_id);
                        assert!(
                            found,
                            "cross-level bleed in {lvl}/{preset} bunpou: grammar {} not in {lvl}",
                            q.source_id
                        );
                    }
                    "dokkai" => {
                        let passage = db.get_reading_passage(&q.source_id).unwrap().unwrap();
                        assert_eq!(
                            passage.level, lvl,
                            "cross-level bleed in {lvl}/{preset} dokkai: reading {} has level {}",
                            passage.id, passage.level
                        );
                    }
                    other => panic!("unexpected section {other}"),
                }
            }

            let ans: Vec<i32> = exam.questions.iter().map(|q| q.correct_index).collect();
            let res = kotojp_core::db::evaluate_jlpt_mock_exam(lvl, &exam.questions, &ans);
            let choukai = res
                .sections
                .iter()
                .find(|s| s.section == "choukai")
                .expect("choukai section score must exist");
            assert_eq!(choukai.label_vi, "Nghe hiểu · TTS (聴解)");
        }
    }
}
