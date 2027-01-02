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
fn test_fsrs_v5_scheduling_and_edge_cases() {
    let new_card = SrsCardRecord {
        vocab_id: "vocab_18_01".into(),
        state: 0,
        stability: 0.0,
        difficulty: 0.0,
        elapsed_days: 0,
        scheduled_days: 0,
        reps: 0,
        lapses: 0,
        due_at: 0,
        last_review: 0,
        is_favorite: false,
        is_mastered: false,
        updated_at: 0,
        favorite_updated_at: 0,
    };

    let now = 1_700_000_000i64;
    let preview = fsrs::preview_schedule(&new_card, now);
    assert!(!preview.again_label.is_empty());
    assert!(preview.easy_days >= preview.good_days);

    // First Good moves to Review, NOT mastered immediately (< 14 days).
    let after_good = fsrs::schedule_review(&new_card, ReviewRating::Good, now, now * 1000);
    assert_eq!(after_good.state, 2);
    assert!(after_good.scheduled_days >= 1);
    assert!(
        after_good.scheduled_days < MASTERED_INTERVAL_DAYS && !after_good.is_mastered,
        "new card should not be mastered after a single Good review"
    );

    // Again on Review card uses prior D and increments lapses.
    let later = now + after_good.scheduled_days as i64 * 86_400;
    let after_again = fsrs::schedule_review(&after_good, ReviewRating::Again, later, later * 1000);
    assert_eq!(after_again.state, 3);
    assert_eq!(after_again.lapses, 1);

    // Overflow guard on synced card with i32::MAX scheduled_days
    let mut extreme = after_good.clone();
    extreme.scheduled_days = i32::MAX;
    let after_easy = fsrs::schedule_review(&extreme, ReviewRating::Easy, later, later * 1000);
    assert!(after_easy.scheduled_days <= 36500);

    // Interval rounding for months
    assert_eq!(fsrs::format_interval_vi(59 * 86_400), "2 tháng");
    assert_eq!(fsrs::format_interval_vi(30 * 86_400), "1 tháng");
}

#[test]
fn test_toggle_mastered_and_lesson_practice_cards() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    // Master sets valid SRS state
    let m = db.toggle_mastered("vocab_18_01").unwrap();
    assert!(m);
    let v = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert!(v.is_mastered);
    assert!(v.stability >= 21.0);
    assert!(v.difficulty > 0.0);
    assert!(v.reps >= 1);

    // Unmaster clears is_mastered while preserving FSRS scheduling state
    let m2 = db.toggle_mastered("vocab_18_01").unwrap();
    assert!(!m2);
    let v2 = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert!(!v2.is_mastered);
    assert_eq!(v2.due_at, v.due_at);
    assert_eq!(v2.reps, v.reps);
    assert!((v2.stability - v.stability).abs() < 1e-6);

    // Free practice returns cards even if all are mastered
    let lesson1_cards = db.search_vocab("", 1, 0, 200).unwrap();
    for c in &lesson1_cards {
        db.toggle_mastered(&c.id).unwrap();
    }
    assert!(db.get_due_cards(1, 20, 40, None).unwrap().is_empty());
    let practice = db.get_lesson_practice_cards(1, 20, None).unwrap();
    assert!(!practice.is_empty());
}

#[test]
fn test_unlimited_streak_and_zero_log_retention() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    // With 0 review logs, retention rate must be 0.0 (not 100.0)
    let stats0 = db.get_dashboard_stats(Some(1_700_000_000)).unwrap();
    assert_eq!(stats0.retention_rate, 0.0);
    assert_eq!(stats0.streak_days, 0);
    assert_eq!(stats0.heatmap_30d.len(), 30);

    // Seed 45 consecutive days of reviews to verify streak is NOT truncated at 35
    let base_now = 1_700_000_000i64;
    for day_offset in 0..45 {
        let ts = base_now - day_offset * 86_400;
        db.submit_review("vocab_18_01", ReviewRating::Good, 1200, Some(ts))
            .unwrap();
    }
    let stats = db.get_dashboard_stats(Some(base_now)).unwrap();
    assert_eq!(stats.streak_days, 45);
    assert_eq!(stats.retention_rate, 100.0);
}

#[test]
fn test_quiz_all_modes_unique_options_and_no_blank_leak() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    for mode in ["meaning", "reading", "listening", "fill_blank"] {
        let qs = db.generate_quiz(-1, mode, 15).unwrap();
        assert!(!qs.is_empty(), "quiz mode {} should return questions", mode);
        for q in &qs {
            assert_eq!(q.options.len(), 4);
            let uniq: HashSet<&String> = q.options.iter().collect();
            assert_eq!(uniq.len(), 4, "duplicate options in mode {}: {:?}", mode, q);
            assert_eq!(q.options[q.correct_index as usize], q.correct_answer);
            if mode == "fill_blank" {
                assert!(
                    q.prompt.contains("（＿＿＿）"),
                    "fill_blank leaked unblanked sentence: {}",
                    q.prompt
                );
            }
        }
    }
}

#[test]
fn test_flashcard_undo_restores_card_and_removes_log() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    let now = 1_700_000_000i64;

    assert!(!db.can_undo_review());
    db.submit_review("vocab_18_01", ReviewRating::Good, 1000, Some(now))
        .unwrap();
    assert!(db.can_undo_review());
    assert_eq!(db.get_dashboard_stats(Some(now)).unwrap().reviewed_today, 1);

    // Toggle favorite after rating — undo must preserve favorite!
    db.toggle_favorite("vocab_18_01").unwrap();

    let undone = db.undo_last_review().unwrap();
    assert_eq!(undone.as_deref(), Some("vocab_18_01"));
    assert!(!db.can_undo_review());
    assert_eq!(db.get_dashboard_stats(Some(now)).unwrap().reviewed_today, 0);

    let after = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert_eq!(after.reps, 0);
    assert_eq!(after.due_at, 0);
    assert!(after.is_favorite, "undo must preserve favorite toggle");
}

#[test]
fn test_quiz_answer_updates_daily_progress_and_srs() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    let now = 1_700_000_000i64;

    let card = db
        .submit_quiz_answer("vocab_18_01", true, 1800, Some(now))
        .unwrap();
    assert_eq!(card.reps, 1);
    assert!(
        !db.can_undo_review(),
        "quiz must not affect flashcard undo stack"
    );

    let stats = db.get_dashboard_stats(Some(now)).unwrap();
    assert_eq!(stats.reviewed_today, 1);
    assert_eq!(stats.streak_days, 1);
    assert_eq!(stats.retention_rate, 100.0);
}

#[test]
fn test_fsrs_nan_inf_and_overflow_guards() {
    assert_eq!(fsrs::retrievability(10.0, f64::NAN), 0.0);
    assert_eq!(fsrs::retrievability(f64::NAN, 5.0), 0.0);
    assert_eq!(fsrs::retrievability(f64::INFINITY, 5.0), 0.0);
    assert_eq!(fsrs::retrievability(f64::NEG_INFINITY, 5.0), 1.0);
    assert_eq!(fsrs::next_interval_with_retention(f64::NAN, 0.90), 1);
    assert!(fsrs::next_interval_with_retention(10.0, f64::NAN) >= 1);
    assert_eq!(fsrs::next_interval_with_retention(f64::INFINITY, 0.90), 1);

    let now = 1_700_000_000i64;
    let corrupt_learning = SrsCardRecord {
        vocab_id: "vocab_18_01".into(),
        state: 1,
        stability: f64::NAN,
        difficulty: f64::NAN,
        elapsed_days: 0,
        scheduled_days: 0,
        reps: 1,
        lapses: 0,
        due_at: now,
        last_review: now - 86_400,
        is_favorite: false,
        is_mastered: false,
        updated_at: now * 1000,
        favorite_updated_at: 0,
    };
    let next_l = fsrs::schedule_review(&corrupt_learning, ReviewRating::Good, now, now * 1000);
    assert!(next_l.stability.is_finite() && next_l.stability >= 0.1);
    assert!(next_l.difficulty.is_finite() && (1.0..=10.0).contains(&next_l.difficulty));

    let corrupt_review = SrsCardRecord {
        state: 2,
        stability: f64::INFINITY,
        difficulty: -5.0,
        ..corrupt_learning
    };
    let next_r = fsrs::schedule_review(&corrupt_review, ReviewRating::Easy, now, now * 1000);
    assert!(next_r.stability.is_finite() && next_r.stability <= 36_500.0);
    assert!(next_r.difficulty.is_finite() && (1.0..=10.0).contains(&next_r.difficulty));
    assert!(next_r.scheduled_days <= 36_500);
}

#[test]
fn test_quiz_samples_beyond_first_1000_words() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    let qs = db.generate_quiz(-1, "meaning", 50).unwrap();
    assert_eq!(qs.len(), 50);
    let mut saw_later_lesson = false;
    for q in &qs {
        assert_eq!(q.options[q.correct_index as usize], q.correct_answer);
        if let Some(v) = db.get_vocab_by_id(&q.vocab_id).unwrap() {
            if v.lesson > 20 {
                saw_later_lesson = true;
            }
        }
    }
    assert!(
        saw_later_lesson,
        "all-lessons quiz must sample beyond the first 1,000 words (lessons > 20)"
    );
}

#[test]
fn test_dashboard_and_forecast_handle_corrupt_timestamps() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.submit_review("vocab_18_01", ReviewRating::Good, 500, Some(1_700_000_000))
        .unwrap();

    // Test corrupt negative timestamps via backup import
    let corrupt = r#"{
        "cards": [
            {"vocab_id": "vocab_18_02", "state": 2, "stability": 5.0, "difficulty": 5.0, "elapsed_days": 0, "scheduled_days": 5, "reps": 1, "lapses": 0, "due_at": 0, "last_review": 0, "is_favorite": false, "is_mastered": false, "updated_at": 100, "favorite_updated_at": 0},
            {"vocab_id": "vocab_18_03", "state": 2, "stability": 5.0, "difficulty": 5.0, "elapsed_days": 0, "scheduled_days": 5, "reps": 1, "lapses": 0, "due_at": 9223372036854775000, "last_review": 0, "is_favorite": false, "is_mastered": false, "updated_at": 100, "favorite_updated_at": 0}
        ],
        "review_logs": [
            {"id": "bad_log", "vocab_id": "vocab_18_01", "rating": 3, "state_before": 0, "elapsed_days": 0, "scheduled_days": 1, "reviewed_at": -100, "duration_ms": 100}
        ]
    }"#;
    db.import_backup_json(corrupt).unwrap();
    let stats = db.get_dashboard_stats(Some(1_700_000_000)).unwrap();
    assert!(stats.due_count >= 1);
    let fc = db.get_review_forecast(7).unwrap();
    assert_eq!(fc.len(), 7);
    assert!(
        fc[0].count >= 1,
        "due_at=0/invalid overdue cards must be counted on day 0"
    );
}

#[test]
fn test_v5_jlpt_scoped_due_cards_quiz_and_quick_lookup() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.import_dictionary_pack_gzip(DICT_GZ).unwrap();

    // 1. get_due_cards_by_level filters strictly by JLPT level for N5..N1
    let n5_due = db.get_due_cards_by_level("N5", -1, 15, 20, None).unwrap();
    assert_eq!(n5_due.len(), 15);
    assert!(n5_due.iter().all(|v| v.level == "N5"));

    let n3_due = db.get_due_cards_by_level("n3", -1, 12, 20, None).unwrap();
    assert_eq!(n3_due.len(), 12);
    assert!(n3_due.iter().all(|v| v.level == "N3"));

    // Mark an N3 card due and verify due review cards respect JLPT level filter
    let past = 1_700_000_000i64;
    let future = past + 30 * 86_400;
    db.submit_review(&n3_due[0].id, ReviewRating::Good, 500, Some(past))
        .unwrap();
    let n5_only = db
        .get_due_cards_by_level("N5", -1, 5, 20, Some(future))
        .unwrap();
    assert!(n5_only.iter().all(|v| v.level == "N5"));
    assert!(!n5_only.iter().any(|v| v.id == n3_due[0].id));

    let n3_only = db
        .get_due_cards_by_level("N3", -1, 5, 20, Some(future))
        .unwrap();
    assert!(n3_only.iter().any(|v| v.id == n3_due[0].id));
    assert!(n3_only.iter().all(|v| v.level == "N3"));

    // "", "ALL", "BEGINNER" behave as unfiltered across levels
    for all_lvl in ["", "ALL", "BEGINNER"] {
        let cards = db
            .get_due_cards_by_level(all_lvl, -1, 5, 20, Some(future))
            .unwrap();
        assert!(cards.iter().any(|v| v.id == n3_due[0].id));
    }

    // 2. generate_quiz_by_level scopes questions to requested level
    for mode in ["meaning", "reading", "listening", "fill_blank"] {
        let qs = db.generate_quiz_by_level("N5", -1, mode, 10).unwrap();
        assert!(!qs.is_empty(), "N5 quiz mode {mode} should not be empty");
        for q in &qs {
            assert_eq!(q.options.len(), 4);
            let uniq: HashSet<&String> = q.options.iter().collect();
            assert_eq!(uniq.len(), 4);
            assert_eq!(q.options[q.correct_index as usize], q.correct_answer);
            let entry = db.get_vocab_by_id(&q.vocab_id).unwrap().unwrap();
            assert_eq!(entry.level, "N5");
        }
    }
    let beginner_qs = db
        .generate_quiz_by_level("BEGINNER", -1, "meaning", 8)
        .unwrap();
    assert_eq!(beginner_qs.len(), 8);

    // 3. quick_lookup_with_level filters dictionary results by JLPT level
    let n5_browse = db.quick_lookup_with_level("", 0, -1, "N5", 25, 0).unwrap();
    assert!(!n5_browse.entries.is_empty());
    assert!(n5_browse.entries.iter().all(|e| e.level == "N5"));

    let n3_search = db
        .quick_lookup_with_level("senkyo", 0, -1, "N3", 20, 0)
        .unwrap();
    assert!(n3_search.entries.iter().any(|e| e.kanji == "選挙"));
    assert!(n3_search.entries.iter().all(|e| e.level == "N3"));

    let n5_miss = db
        .quick_lookup_with_level("senkyo", 0, -1, "N5", 20, 0)
        .unwrap();
    assert!(!n5_miss.entries.iter().any(|e| e.kanji == "選挙"));

    let all_search = db
        .quick_lookup_with_level("senkyo", 0, -1, "ALL", 20, 0)
        .unwrap();
    assert!(all_search.entries.iter().any(|e| e.kanji == "選挙"));
}

#[test]
fn streak_freeze_and_daily_plan_status() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.import_grammar_pack_gzip(&sample_grammar_pack_gz())
        .unwrap();
    db.import_reading_pack_gzip(&sample_reading_pack_gz())
        .unwrap();
    db.set_setting("daily_goal", "25").unwrap();

    // Base timestamp: noon UTC on a fixed date
    let day0 = 1_700_050_000i64;
    let day_sec = 86_400i64;

    // Review on 7 consecutive days (days 0..=6) mixing vocab & grammar -> earns 1 Streak Freeze shield!
    for d in 0..7 {
        let ts = day0 + d * day_sec;
        if d % 2 == 0 {
            db.submit_review("vocab_01_01", ReviewRating::Good, 1000, Some(ts))
                .unwrap();
        } else {
            db.submit_grammar_review("g_n5_01", ReviewRating::Good, 1000, Some(ts))
                .unwrap();
        }
    }
    let status_d6 = db.get_daily_plan_status(Some(day0 + 6 * day_sec)).unwrap();
    assert_eq!(status_d6.streak_days, 7);
    assert_eq!(status_d6.streak_freezes, 1);
    assert!(!status_d6.freeze_used_recently);
    assert_eq!(status_d6.daily_goal, 25);

    // Skip day 7 (1-day gap), review grammar + finish reading on day 8 -> freeze protects streak!
    let day8 = day0 + 8 * day_sec;
    db.submit_grammar_review("g_n5_02", ReviewRating::Good, 900, Some(day8))
        .unwrap();
    db.submit_reading_result("read_n5_01", 2, 2, Some(day8))
        .unwrap();

    let status_d8 = db.get_daily_plan_status(Some(day8)).unwrap();
    assert_eq!(
        status_d8.streak_days, 8,
        "1-day gap should be protected by Streak Freeze"
    );
    assert_eq!(status_d8.streak_freezes, 0, "1 shield consumed");
    assert!(status_d8.freeze_used_recently);
    assert_eq!(status_d8.grammar_reviewed_today, 1);
    assert_eq!(status_d8.reviewed_today, 1);
    assert_eq!(status_d8.reading_done_today, 1);
}

#[test]
fn unmaster_preserves_fsrs_state_and_survives_sync() {
    let mut dev_a = Database::open(":memory:").unwrap();
    let mut dev_b = Database::open(":memory:").unwrap();
    dev_a.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    dev_b.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    let now = 1_700_000_000i64;
    dev_a
        .submit_review("vocab_18_01", ReviewRating::Good, 900, Some(now))
        .unwrap();
    dev_a
        .submit_review("vocab_18_01", ReviewRating::Hard, 800, Some(now + 86_400))
        .unwrap();
    assert!(
        !dev_a
            .get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_mastered
    );
    assert!(dev_a.toggle_mastered("vocab_18_01").unwrap());
    let before = dev_a.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert!(before.is_mastered && before.reps >= 2);

    // Sync mastered state to B
    let snap_mastered = dev_a.export_backup_json().unwrap();
    assert!(snap_mastered.contains("\"format_version\": 2"));
    dev_b.import_backup_json(&snap_mastered).unwrap();
    assert!(
        dev_b
            .get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_mastered
    );

    // Un-master on A after a tick -> FSRS state preserved
    std::thread::sleep(std::time::Duration::from_millis(15));
    assert!(!dev_a.toggle_mastered("vocab_18_01").unwrap());
    let after_a = dev_a.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert!(!after_a.is_mastered);
    assert_eq!(after_a.reps, before.reps);
    assert_eq!(after_a.due_at, before.due_at);
    assert!((after_a.stability - before.stability).abs() < 1e-6);

    // Sync un-master A -> B, then re-import older mastered snapshot -> must NOT resurrect mastered!
    let snap_unmastered = dev_a.export_backup_json().unwrap();
    dev_b.import_backup_json(&snap_unmastered).unwrap();
    assert!(
        !dev_b
            .get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_mastered
    );
    dev_b.import_backup_json(&snap_mastered).unwrap();
    let final_b = dev_b.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert!(
        !final_b.is_mastered,
        "older backup with reps >= 1 must not resurrect un-mastered state"
    );
    assert_eq!(final_b.reps, before.reps);
}

#[test]
fn fsrs_same_day_good_cram_spam_capped() {
    let now = 1_700_000_000i64;
    let mut card = SrsCardRecord {
        vocab_id: "c1".into(),
        state: 2, // Review
        stability: 10.0,
        difficulty: 5.0,
        elapsed_days: 0,
        scheduled_days: 10,
        reps: 3,
        lapses: 0,
        due_at: now + 10 * 86_400,
        last_review: now,
        is_favorite: false,
        is_mastered: false,
        updated_at: now * 1000,
        favorite_updated_at: 0,
    };
    let start_s = card.stability;
    for i in 1..=10 {
        card = fsrs::schedule_review(
            &card,
            ReviewRating::Good,
            now + i * 60,
            (now + i * 60) * 1000,
        );
    }
    assert!(
        card.stability <= start_s,
        "same-day Good cramming must not explode stability: start={start_s}, got={}",
        card.stability
    );
}

#[test]
fn manual_mastered_preserved_on_hard_good_easy() {
    let now = 1_700_000_000i64;
    let card = SrsCardRecord {
        vocab_id: "m1".into(),
        state: 2,
        stability: 5.0,
        difficulty: 5.0,
        elapsed_days: 5,
        scheduled_days: 5,
        reps: 2,
        lapses: 0,
        due_at: now,
        last_review: now - 5 * 86_400,
        is_favorite: false,
        is_mastered: true,
        updated_at: now * 1000,
        favorite_updated_at: 0,
    };
    for rating in [ReviewRating::Hard, ReviewRating::Good, ReviewRating::Easy] {
        let next = fsrs::schedule_review(&card, rating, now, now * 1000);
        assert!(
            next.is_mastered,
            "{rating:?} must not clear manual is_mastered"
        );
    }
    let lapsed = fsrs::schedule_review(&card, ReviewRating::Again, now, now * 1000);
    assert!(
        !lapsed.is_mastered,
        "Again from Review must clear is_mastered"
    );
}

#[test]
fn undo_last_review_leaves_monotonic_tombstone_for_lww_sync() {
    let mut db = Database::open(":memory:").unwrap();
    // Review a card with NO prior srs_cards row (never existed before review)
    db.submit_review("ghost_unseen", ReviewRating::Good, 500, Some(1_700_000_000))
        .unwrap();
    assert_eq!(
        db.undo_last_review().unwrap().as_deref(),
        Some("ghost_unseen")
    );
    let exported: serde_json::Value =
        serde_json::from_str(&db.export_backup_json().unwrap()).unwrap();
    let ghost = exported["cards"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["vocab_id"].as_str() == Some("ghost_unseen"))
        .expect("undo must retain monotonic tombstone row for LWW sync safety");
    assert_eq!(ghost["state"].as_i64(), Some(0));
    assert_eq!(ghost["reps"].as_i64(), Some(0));
    assert_eq!(ghost["lapses"].as_i64(), Some(0));
    assert!(ghost["updated_at"].as_i64().unwrap_or(0) > 0);
    assert_eq!(db.get_dashboard_stats(None).unwrap().reviewed_today, 0);
    assert_eq!(db.get_dashboard_stats(None).unwrap().due_count, 0);

    // Also review an imported vocab card whose prior row was a zeroed placeholder
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.submit_review("vocab_18_01", ReviewRating::Good, 500, Some(1_700_000_000))
        .unwrap();
    assert_eq!(
        db.undo_last_review().unwrap().as_deref(),
        Some("vocab_18_01")
    );
    let v = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert_eq!(v.reps, 0);
    assert_eq!(v.lapses, 0);
    assert_eq!(v.srs_state, kotojp_core::models::CardState::New);
}

#[test]
fn streak_freeze_no_instant_shield_refund_on_gap() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    let day0 = 1_700_050_000i64;
    let day_sec = 86_400i64;

    // Days 0..=12 (13 consecutive days): earn 1 shield at day 6, reach toward_shield=6 at day 12.
    for d in 0..=12 {
        db.submit_review(
            "vocab_18_01",
            ReviewRating::Good,
            500,
            Some(day0 + d * day_sec),
        )
        .unwrap();
    }
    let st12 = db.get_daily_plan_status(Some(day0 + 12 * day_sec)).unwrap();
    assert_eq!(st12.streak_freezes, 1);

    // Skip day 13 (freeze used), review on day 14: shield MUST NOT immediately refund on day 14!
    db.submit_review(
        "vocab_18_01",
        ReviewRating::Good,
        500,
        Some(day0 + 14 * day_sec),
    )
    .unwrap();
    let st14 = db.get_daily_plan_status(Some(day0 + 14 * day_sec)).unwrap();
    assert_eq!(
        st14.streak_freezes, 0,
        "consumed shield must not auto-refund on recovery day"
    );
    assert!(st14.freeze_used_recently);
}

#[test]
fn level_progress_summary_and_daily_plan_for_level() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.import_kanji_pack_gzip(KANJI_GZ).unwrap();
    db.import_grammar_pack_gzip(GRAMMAR_GZ).unwrap();
    db.import_reading_pack_gzip(READING_GZ).unwrap();

    let t0 = 1_700_100_000i64;
    // Complete 1 N5 vocab mastery, 1 N5 vocab due review, 1 N5 kanji review, 1 N5 grammar review, 1 N5 reading, 1 N5 passing mock exam
    let n5_vocab = db.get_due_cards_by_level("N5", -1, 2, 2, Some(t0)).unwrap();
    let n5_vid_mastered = n5_vocab[0].id.clone();
    let n5_vid_due = n5_vocab[1].id.clone();
    db.toggle_mastered(&n5_vid_mastered).unwrap();
    db.submit_review(&n5_vid_due, ReviewRating::Again, 500, Some(t0))
        .unwrap();

    let n5_kanji = db.list_kanji_by_level("N5", 1).unwrap()[0]
        .info
        .character
        .clone();
    let k_after = db
        .submit_kanji_review(&n5_kanji, ReviewRating::Again, 88, 700, Some(t0))
        .unwrap();
    assert!(k_after.due_at > t0);

    let n5_grammar = db.get_due_grammar_cards("N5", 1, 1, Some(t0)).unwrap()[0]
        .entry
        .id
        .clone();
    db.submit_grammar_review(&n5_grammar, ReviewRating::Again, 600, Some(t0))
        .unwrap();
    db.toggle_grammar_mastered(&n5_grammar).unwrap();

    let n5_reading = db.list_reading_passages("N5", 1).unwrap()[0].id.clone();
    db.submit_reading_result(&n5_reading, 2, 2, Some(t0))
        .unwrap();

    let n5_exam = db.generate_jlpt_mock_exam("N5", "quick").unwrap();
    let right_ans: Vec<i32> = n5_exam.questions.iter().map(|q| q.correct_index).collect();
    db.grade_jlpt_mock_exam("N5", "quick", &n5_exam.questions, &right_ans, Some(t0))
        .unwrap();

    // Advance 10 minutes so Learning/Again cards are due
    let t_check = t0 + 600;
    let all = db.get_all_level_progress(Some(t_check)).unwrap();
    assert_eq!(all.len(), 5);
    assert_eq!(
        all.iter().map(|s| s.level.as_str()).collect::<Vec<_>>(),
        vec!["N5", "N4", "N3", "N2", "N1"]
    );
    for s in &all {
        assert!(
            s.vocab_total > 0,
            "expected vocab_total > 0 for {}",
            s.level
        );
        assert!(
            s.kanji_total > 0,
            "expected kanji_total > 0 for {}",
            s.level
        );
        assert!(
            s.grammar_total > 0,
            "expected grammar_total > 0 for {}",
            s.level
        );
        let expected_readings = match s.level.as_str() {
            "N5" | "N4" => 20,
            "N3" => 24,
            "N2" | "N1" => 28,
            other => panic!("unexpected JLPT level: {other}"),
        };
        assert_eq!(
            s.reading_total, expected_readings,
            "expected {expected_readings} readings for {}",
            s.level
        );
    }

    let n5 = &all[0];
    assert_eq!(n5.vocab_mastered, 1);
    assert_eq!(n5.vocab_due, 1);
    assert_eq!(n5.kanji_due, 1);
    assert_eq!(n5.grammar_mastered, 1);
    assert_eq!(n5.grammar_due, 1);
    assert_eq!(n5.reading_completed, 1);
    assert_eq!(n5.best_mock_score, 100);
    assert_eq!(n5.mock_exam_passed_count, 1);

    let n4 = &all[1];
    assert_eq!(n4.vocab_due, 0);
    assert_eq!(n4.kanji_due, 0);
    assert_eq!(n4.grammar_due, 0);
    assert_eq!(n4.reading_completed, 0);
    assert_eq!(n4.best_mock_score, 0);
    assert_eq!(n4.mock_exam_passed_count, 0);

    // Daily plan scoped to N5 vs N4 vs ALL
    let plan_n5 = db
        .get_daily_plan_status_for_level("N5", Some(t_check))
        .unwrap();
    assert_eq!(plan_n5.grammar_due, 1);
    assert_eq!(plan_n5.grammar_reviewed_today, 1);
    assert_eq!(plan_n5.kanji_due, 1);
    assert_eq!(plan_n5.kanji_reviewed_today, 1);
    assert_eq!(plan_n5.reading_done_today, 1);
    assert!(plan_n5.reviewed_today >= 3);

    let plan_n4 = db
        .get_daily_plan_status_for_level("N4", Some(t_check))
        .unwrap();
    assert_eq!(plan_n4.grammar_due, 0);
    assert_eq!(plan_n4.grammar_reviewed_today, 0);
    assert_eq!(plan_n4.kanji_due, 0);
    assert_eq!(plan_n4.kanji_reviewed_today, 0);
    assert_eq!(plan_n4.reading_done_today, 0);
    assert_eq!(plan_n4.reviewed_today, plan_n5.reviewed_today);
    assert_eq!(plan_n4.streak_days, plan_n5.streak_days);
}

#[test]
fn test_undo_preserves_mastered_and_wins_lww_sync() {
    let mut dev_a = Database::open(":memory:").unwrap();
    let mut dev_b = Database::open(":memory:").unwrap();
    dev_a.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    dev_b.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    let vocab_id = dev_a.search_vocab("", -1, 0, 1).unwrap()[0].id.clone();

    // Device A reviews once, marks mastered afterward, syncs to B, then undoes the review on A.
    dev_a
        .submit_review(&vocab_id, ReviewRating::Good, 1000, None)
        .unwrap();
    dev_a.toggle_mastered(&vocab_id).unwrap();
    let snap_after_review = dev_a.export_backup_json().unwrap();
    dev_b.import_backup_json(&snap_after_review).unwrap();

    let undone = dev_a.undo_last_review().unwrap();
    assert_eq!(undone.as_deref(), Some(vocab_id.as_str()));

    let a_card = dev_a.get_vocab_by_id(&vocab_id).unwrap().unwrap();
    assert!(a_card.is_mastered, "undo must preserve is_mastered toggle");
    assert_eq!(a_card.reps, 0);

    // Syncing B (stale pre-undo review) into A must NOT resurrect the undone review!
    let snap_b = dev_b.export_backup_json().unwrap();
    dev_a.import_backup_json(&snap_b).unwrap();
    let a_after_merge = dev_a.get_vocab_by_id(&vocab_id).unwrap().unwrap();
    assert_eq!(
        a_after_merge.reps, 0,
        "LWW sync must not resurrect an undone review"
    );

    // Commutativity: syncing A into B must also yield reps == 0.
    let snap_a = dev_a.export_backup_json().unwrap();
    dev_b.import_backup_json(&snap_a).unwrap();
    let b_after_merge = dev_b.get_vocab_by_id(&vocab_id).unwrap().unwrap();
    assert_eq!(b_after_merge.reps, 0);
}

#[test]
fn test_undo_supports_kanji_and_grammar_reviews() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_dictionary_pack_gzip(DICT_GZ).unwrap();
    db.import_kanji_pack_gzip(KANJI_GZ).unwrap();
    db.import_grammar_pack_gzip(GRAMMAR_GZ).unwrap();

    let ch = db.list_kanji_by_level("N5", 1).unwrap()[0]
        .info
        .character
        .clone();
    db.submit_kanji_review(&ch, ReviewRating::Good, 85, 900, None)
        .unwrap();
    assert_eq!(db.kanji_due_count("N5", Some(i64::MAX / 2)).unwrap(), 1);
    assert_eq!(db.undo_last_review().unwrap().as_deref(), Some(ch.as_str()));
    assert_eq!(db.kanji_due_count("N5", Some(i64::MAX / 2)).unwrap(), 0);

    let gid = db.search_grammar("", "N5", 1).unwrap()[0].id.clone();
    db.submit_grammar_review(&gid, ReviewRating::Good, 900, None)
        .unwrap();
    assert_eq!(db.grammar_due_count("N5", Some(i64::MAX / 2)).unwrap(), 1);
    assert_eq!(
        db.undo_last_review().unwrap().as_deref(),
        Some(gid.as_str())
    );
    assert_eq!(db.grammar_due_count("N5", Some(i64::MAX / 2)).unwrap(), 0);
}

#[test]
fn test_check_typing_answer_handles_textbook_annotations() {
    use kotojp_core::japanese::check_typing_answer;
    assert!(check_typing_answer(
        "ほうりつをまもる",
        "法律〔法〕を守る",
        "ほうりつ〔ほう〕をまもる"
    ));
    assert!(check_typing_answer(
        "きそく",
        "規則〔ルール〕",
        "きそく〔ルール〕"
    ));
    assert!(check_typing_answer(
        "るーる",
        "規則〔ルール〕",
        "きそく〔ルール〕"
    ));
    assert!(check_typing_answer(
        "ルール",
        "規則〔ルール〕",
        "きそく〔ルール〕"
    ));
    assert!(check_typing_answer(
        "しまちむら",
        "市・町・村",
        "し・ちょう・そん / し・まち・むら"
    ));
    assert!(check_typing_answer(
        "うんてんする",
        "運転する（機械を）",
        "うんてんする"
    ));
    assert!(check_typing_answer(
        "untensuru",
        "運転する（機械を）",
        "うんてんする"
    ));
    assert!(!check_typing_answer(
        "ぜんぜんちがう",
        "規則〔ルール〕",
        "きそく〔ルール〕"
    ));
    assert!(!check_typing_answer(
        "   ",
        "規則〔ルール〕",
        "きそく〔ルール〕"
    ));
}
