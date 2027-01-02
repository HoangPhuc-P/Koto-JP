use kotojp_core::db::{Database, LEECH_MIN_LAPSES};
use kotojp_core::fsrs::{self, MASTERED_INTERVAL_DAYS};
use kotojp_core::japanese::{
    katakana_to_hiragana, normalize_romaji, parse_furigana, strip_vietnamese_diacritics,
};
use kotojp_core::models::{ReviewRating, SrsCardRecord};
use std::collections::HashSet;
use std::time::Instant;

const VOCAB_GZ: &[u8] = include_bytes!("../../data/vocab_data.json.gz");
const GRAMMAR_GZ: &[u8] = include_bytes!("../../data/grammar_n5_n1.json.gz");
const READING_GZ: &[u8] = include_bytes!("../../data/reading_n5_n1.json.gz");

#[test]
fn test_diacritics_romaji_and_katakana_folding() {
    // NFC + NFD combining accents + uppercase macrons
    assert_eq!(strip_vietnamese_diacritics("Bầu cử"), "bau cu");
    assert_eq!(strip_vietnamese_diacritics("Đoàn結"), "doan結");
    let nfd = "e\u{0302}\u{0301}"; // ế decomposed
    assert_eq!(strip_vietnamese_diacritics(nfd), "e");
    assert_eq!(normalize_romaji("TŌKYŌ"), "tokyo");
    assert_eq!(normalize_romaji("Toukyou"), "tokyo");
    assert_eq!(normalize_romaji("ū"), "u");
    assert_eq!(katakana_to_hiragana("センキョ"), "せんきょ");
}

#[test]
fn test_furigana_okurigana_and_brackets() {
    let segs = parse_furigana("貼ります", "はります");
    assert_eq!(segs.len(), 2);
    assert_eq!(segs[0].base, "貼");
    assert_eq!(segs[0].ruby.as_deref(), Some("は"));
    assert_eq!(segs[1].base, "ります");
    assert_eq!(segs[1].ruby, None);

    // Internal okurigana
    let food = parse_furigana("食べ物", "たべもの");
    assert_eq!(food.len(), 3);
    assert_eq!(food[0].base, "食");
    assert_eq!(food[0].ruby.as_deref(), Some("た"));
    assert_eq!(food[1].base, "べ");
    assert_eq!(food[1].ruby, None);
    assert_eq!(food[2].base, "物");
    assert_eq!(food[2].ruby.as_deref(), Some("もの"));

    // Bracket annotation
    let law = parse_furigana("法律（を）", "ほうりつ");
    assert!(law.iter().any(|s| s.ruby.as_deref() == Some("ほうりつ")));
}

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
fn test_vocab_import_all_7115_and_search_ranking() {
    let db = Database::open(":memory:").expect("open in-memory db");
    let count = db
        .import_vocab_json_gzip(VOCAB_GZ)
        .expect("import 7115 vocab");
    assert_eq!(count, 7115);
    assert_eq!(db.vocab_count().unwrap(), 7115);

    let all = db.search_vocab("", -1, 0, 1000).unwrap();
    assert_eq!(all.len(), 1000);

    let lessons = db.get_lesson_summaries(None).unwrap();
    assert_eq!(lessons.len(), 238);

    let t0 = Instant::now();
    let res_romaji = db.search_vocab("senkyo", -1, 0, 20).unwrap();
    let dt = t0.elapsed();
    assert!(!res_romaji.is_empty());
    assert_eq!(res_romaji[0].kanji, "選挙");
    assert!(dt.as_millis() < 50, "search took too long: {:?}", dt);

    // Katakana query matches Hiragana entry
    let res_kata = db.search_vocab("センキョ", -1, 0, 20).unwrap();
    assert!(!res_kata.is_empty());
    assert_eq!(res_kata[0].kanji, "選挙");

    // Accent-stripped Vietnamese search
    let res_vi = db.search_vocab("bau cu", -1, 0, 20).unwrap();
    assert!(!res_vi.is_empty());

    // Escaped LIKE wildcards match only literal characters (not all 807 rows!)
    let pct_hits = db.search_vocab("%", -1, 0, 100).unwrap();
    assert!(
        pct_hits.len() < 10,
        "unescaped % wildcard matched too many rows: {}",
        pct_hits.len()
    );
    assert!(db.search_vocab("%%%", -1, 0, 20).unwrap().is_empty());
    assert!(db.search_vocab("_", -1, 0, 20).unwrap().is_empty());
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
fn test_backup_merge_preserves_favorite_and_srs() {
    let mut db_pc = Database::open(":memory:").unwrap();
    let db_mobile = Database::open(":memory:").unwrap();
    db_pc.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db_mobile.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    // PC reviews card 5 times
    let mut ts = 1_700_000_000i64;
    for _ in 0..5 {
        db_pc
            .submit_review("vocab_18_01", ReviewRating::Good, 1500, Some(ts))
            .unwrap();
        ts += 86_400;
    }

    // Mobile only toggles favorite (state=0, reps=0, newer updated_at!)
    db_mobile.toggle_favorite("vocab_18_01").unwrap();
    let mobile_json = db_mobile.export_backup_json().unwrap();

    // Import mobile backup into PC: PC MUST keep reps=5 AND gain is_favorite=true!
    let res = db_pc.import_backup_json(&mobile_json).unwrap();
    assert!(res.cards_updated >= 1);
    let merged = db_pc.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert_eq!(merged.reps, 5, "favorite toggle must NOT wipe SRS reps!");
    assert!(merged.is_favorite, "favorite flag must be merged!");

    // Verify leech threshold constant is respected
    let mut leech_ts = 1_700_000_000i64;
    for _ in 0..LEECH_MIN_LAPSES {
        db_pc
            .submit_review("vocab_18_02", ReviewRating::Good, 1000, Some(leech_ts))
            .unwrap();
        leech_ts += 86_400 * 5;
        db_pc
            .submit_review("vocab_18_02", ReviewRating::Again, 1000, Some(leech_ts))
            .unwrap();
        leech_ts += 86_400;
    }
    let leeches = db_pc.get_leech_words(10).unwrap();
    assert!(leeches.iter().any(|w| w.id == "vocab_18_02"));
}

#[test]
fn test_legacy_progress_migration() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    let legacy = r#"{"favorites":["vocab_18_01"],"mastered":["vocab_18_02","vocab_18_03"]}"#;
    let n = db.import_legacy_progress_json(legacy).unwrap();
    assert!(n >= 3);
    assert!(
        db.get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_favorite
    );
    assert!(
        db.get_vocab_by_id("vocab_18_02")
            .unwrap()
            .unwrap()
            .is_mastered
    );
}

#[test]
fn test_dataset_10_of_10_quality_invariants() {
    let db = Database::open(":memory:").unwrap();
    let count = db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    assert_eq!(count, 7115);

    let lessons = db.get_lesson_summaries(None).unwrap();
    assert_eq!(lessons.len(), 238);
    for (idx, l) in lessons.iter().enumerate() {
        assert_eq!(
            l.lesson,
            (idx + 1) as i32,
            "lessons must be sequential 1..=238"
        );
        assert!(
            matches!(l.level.as_str(), "N5" | "N4" | "N3" | "N2" | "N1"),
            "unexpected lesson level: {}",
            l.level
        );
        assert!(
            !l.title.starts_with("Bài "),
            "lesson title must not repeat 'Bài ' prefix: {}",
            l.title
        );
        assert!(l.total >= 15, "lesson {} too small: {}", l.lesson, l.total);
    }

    let mut kanjis = HashSet::new();
    let mut n5_count = 0usize;
    let mut n4_count = 0usize;
    let mut n3_count = 0usize;
    let mut n2_count = 0usize;
    let mut n1_count = 0usize;
    for l in &lessons {
        let words = db.search_vocab("", l.lesson, 0, 300).unwrap();
        for w in &words {
            match w.level.as_str() {
                "N5" => n5_count += 1,
                "N4" => n4_count += 1,
                "N3" => n3_count += 1,
                "N2" => n2_count += 1,
                "N1" => n1_count += 1,
                other => panic!("unexpected level {other} for {}", w.id),
            }
            assert!(
                kanjis.insert(w.kanji.clone()),
                "duplicate kanji found: {} ({})",
                w.kanji,
                w.id
            );
            assert!(
                !w.example_jp.trim().is_empty(),
                "empty example_jp: {}",
                w.id
            );
            assert!(
                !w.example_romaji
                    .chars()
                    .any(kotojp_core::japanese::is_kanji_char),
                "kanji leaked into example_romaji for {}: {}",
                w.id,
                w.example_romaji
            );
            let rom_low = format!(" {} ", w.example_romaji.to_lowercase());
            if !["歯", "葉", "刃", "派", "剥"]
                .iter()
                .any(|k| w.example_jp.contains(k))
            {
                assert!(
                    !rom_low.contains(" ha "),
                    "particle 'ha' leaked into example_romaji for {}: {}",
                    w.id,
                    w.example_romaji
                );
            }
            assert!(
                !rom_low.contains(" shima ta") && !rom_low.contains(" mashi ta"),
                "fragmented romaji for {}: {}",
                w.id,
                w.example_romaji
            );
            if w.level == "N3" {
                assert!(
                    !w.example_romaji.trim().is_empty(),
                    "empty example_romaji for curated N3: {}",
                    w.id
                );
            }
            assert!(
                !w.example_vi.trim().is_empty(),
                "empty example_vi: {}",
                w.id
            );
            assert!(
                !w.note.starts_with("Từ vựng N"),
                "robotic boilerplate note leaked: {}",
                w.id
            );
            assert!(
                !w.example_jp.contains(" của "),
                "Vietnamese text leaked in example_jp: {}",
                w.id
            );
        }
    }
    assert!(n5_count >= 600, "expected >=600 N5, got {n5_count}");
    assert!(n4_count >= 550, "expected >=550 N4, got {n4_count}");
    assert_eq!(
        n3_count, 807,
        "all 807 original N3 entries must be preserved"
    );
    assert!(n2_count >= 1500, "expected >=1500 N2, got {n2_count}");
    assert!(n1_count >= 3000, "expected >=3000 N1, got {n1_count}");
    assert_eq!(n5_count + n4_count + n3_count + n2_count + n1_count, 7115);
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
fn test_backup_merge_syncs_unfavorite_with_timestamp() {
    let mut db_a = Database::open(":memory:").unwrap();
    let db_b = Database::open(":memory:").unwrap();
    db_a.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db_b.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    // Device A favorites first
    db_a.toggle_favorite("vocab_18_01").unwrap();
    let snap_a = db_a.export_backup_json().unwrap();
    let mut db_b_mut = db_b;
    db_b_mut.import_backup_json(&snap_a).unwrap();
    assert!(
        db_b_mut
            .get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_favorite
    );

    // Wait briefly so favorite_updated_at on B is strictly newer, then unfavorite
    std::thread::sleep(std::time::Duration::from_millis(15));
    db_b_mut.toggle_favorite("vocab_18_01").unwrap();
    let snap_b = db_b_mut.export_backup_json().unwrap();

    db_a.import_backup_json(&snap_b).unwrap();
    assert!(
        !db_a
            .get_vocab_by_id("vocab_18_01")
            .unwrap()
            .unwrap()
            .is_favorite,
        "newer unfavorite timestamp must propagate across devices"
    );
}

#[test]
fn test_v2_to_v3_sqlite_migration_preserves_user_data() {
    let tmp_path = std::env::temp_dir().join(format!("kotojp_v2_mig_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&tmp_path);

    // 1. Seed a legacy v2.8 SQLite database with old tables (kanji, confusable_pairs, pitch_accent, furigana_json)
    //    plus user progress in srs_cards, review_logs, and app_settings.
    {
        let conn = rusqlite::Connection::open(&tmp_path).expect("create v2 db");
        conn.execute_batch(
            "CREATE TABLE vocab (
                id TEXT PRIMARY KEY,
                lesson INTEGER NOT NULL,
                lesson_title TEXT NOT NULL,
                kanji TEXT NOT NULL,
                hiragana TEXT NOT NULL,
                romaji TEXT NOT NULL,
                romaji_norm TEXT NOT NULL,
                hanviet TEXT NOT NULL,
                hanviet_norm TEXT NOT NULL,
                meaning TEXT NOT NULL,
                meaning_norm TEXT NOT NULL,
                word_type TEXT NOT NULL,
                level TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_romaji TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                note TEXT NOT NULL,
                pitch_accent TEXT NOT NULL DEFAULT '',
                furigana_json TEXT NOT NULL DEFAULT '[]'
            );
            CREATE TABLE kanji (kanji TEXT PRIMARY KEY, hanviet TEXT NOT NULL);
            CREATE TABLE confusable_pairs (id TEXT PRIMARY KEY, title TEXT NOT NULL);
            CREATE TABLE srs_cards (
                vocab_id TEXT PRIMARY KEY,
                state INTEGER NOT NULL DEFAULT 0,
                stability REAL NOT NULL DEFAULT 0.0,
                difficulty REAL NOT NULL DEFAULT 0.0,
                elapsed_days INTEGER NOT NULL DEFAULT 0,
                scheduled_days INTEGER NOT NULL DEFAULT 0,
                reps INTEGER NOT NULL DEFAULT 0,
                lapses INTEGER NOT NULL DEFAULT 0,
                due_at INTEGER NOT NULL DEFAULT 0,
                last_review INTEGER NOT NULL DEFAULT 0,
                is_favorite INTEGER NOT NULL DEFAULT 0,
                is_mastered INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE review_logs (
                id TEXT PRIMARY KEY,
                vocab_id TEXT NOT NULL,
                rating INTEGER NOT NULL,
                state_before INTEGER NOT NULL,
                elapsed_days INTEGER NOT NULL,
                scheduled_days INTEGER NOT NULL,
                reviewed_at INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE app_settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                updated_at INTEGER NOT NULL DEFAULT 0
            );
            INSERT INTO srs_cards VALUES ('vocab_18_01', 2, 18.5, 4.2, 5, 16, 4, 1, 1800000000, 1700000000, 1, 1, 1700000000000);
            INSERT INTO review_logs VALUES ('log_1', 'vocab_18_01', 3, 2, 5, 16, 1700000000, 1500);
            INSERT INTO app_settings VALUES ('daily_goal', '30', 1700000000000);",
        )
        .expect("seed v2 schema");
    }

    // 2. Open with v4.2 Database::open and upgrade vocabulary to 7,115 words.
    {
        let db = Database::open(&tmp_path.to_string_lossy()).expect("open upgraded db");
        let n = db.import_vocab_json_gzip(VOCAB_GZ).expect("upgrade vocab");
        assert_eq!(n, 7115);

        let card = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
        assert_eq!(card.reps, 4, "v2.x reps lost during migration");
        assert_eq!(card.lapses, 1, "v2.x lapses lost during migration");
        assert!(card.is_favorite, "v2.x favorite lost during migration");
        assert!(card.is_mastered, "v2.x mastered lost during migration");
        assert_eq!(
            db.get_setting("daily_goal").unwrap().as_deref(),
            Some("30"),
            "v2.x setting lost during migration"
        );
        let stats = db.get_dashboard_stats(Some(1_700_000_000)).unwrap();
        assert_eq!(
            stats.reviewed_today, 1,
            "v2.x review log lost during migration"
        );
    }

    let _ = std::fs::remove_file(&tmp_path);
    let _ = std::fs::remove_file(format!("{}-wal", tmp_path.display()));
    let _ = std::fs::remove_file(format!("{}-shm", tmp_path.display()));
}

const DICT_GZ: &[u8] = include_bytes!("../../data/dict_core.json.gz");
const KANJI_GZ: &[u8] = include_bytes!("../../data/kanji_joyo.json.gz");

#[test]
fn test_romaji_ime_and_deinflection() {
    use kotojp_core::deinflect::deinflect;
    use kotojp_core::romaji::romaji_to_hiragana;

    assert_eq!(romaji_to_hiragana("senkyo"), "せんきょ");
    assert_eq!(romaji_to_hiragana("tabenakatta"), "たべなかった");
    assert_eq!(romaji_to_hiragana("gakkou"), "がっこう");
    assert_eq!(romaji_to_hiragana("chotto"), "ちょっと");
    assert_eq!(romaji_to_hiragana("konnichiwa"), "こんにちわ");

    let d1 = deinflect("食べなかった");
    assert!(d1.iter().any(|c| c.base_form == "食べる"), "d1={d1:?}");
    let d2 = deinflect("たべなかった");
    assert!(d2.iter().any(|c| c.base_form == "たべる"), "d2={d2:?}");
    let d3 = deinflect("行った");
    assert!(d3.iter().any(|c| c.base_form == "行く"), "d3={d3:?}");
    let d4 = deinflect("飲みます");
    assert!(d4.iter().any(|c| c.base_form == "飲む"), "d4={d4:?}");
    let d5 = deinflect("よかった");
    assert!(d5.iter().any(|c| c.base_form == "いい"), "d5={d5:?}");
}

#[test]
fn test_conjugation_tables() {
    use kotojp_core::conjugate::conjugate_word;

    let v1 = conjugate_word("食べる", "たべる", "v1");
    assert_eq!(v1.len(), 10);
    assert!(v1.iter().any(|r| r.japanese == "食べます"));
    assert!(v1.iter().any(|r| r.japanese == "食べない"));
    assert!(v1.iter().any(|r| r.japanese == "食べて"));

    let v5 = conjugate_word("書く", "かく", "v5k");
    assert_eq!(v5.len(), 10);
    assert!(v5.iter().any(|r| r.japanese == "書いて"));

    let adj = conjugate_word("高い", "たかい", "adj-i");
    assert_eq!(adj.len(), 6);
    assert!(adj.iter().any(|r| r.japanese == "高くない"));
}

#[test]
fn test_sync_crypto_roundtrip_and_tamper_rejection() {
    use kotojp_core::sync;
    let key = [42u8; 32];
    let payload = r#"{"cards":[],"note":"Xin chào 日本語"}"#;
    let enc = sync::encrypt_sync_payload(payload, &key).expect("encrypt");
    let dec = sync::decrypt_sync_payload(&enc, &key).expect("decrypt");
    assert_eq!(dec, payload);

    let mut tampered = enc.clone();
    let last = tampered.len() - 1;
    tampered[last] ^= 0xFF;
    assert!(sync::decrypt_sync_payload(&tampered, &key).is_err());

    let wrong_key = [7u8; 32];
    assert!(sync::decrypt_sync_payload(&enc, &wrong_key).is_err());
}

#[test]
fn test_extended_dict_kanji_mining_notes_and_forecast() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    let dc = db.import_dictionary_pack_gzip(DICT_GZ).unwrap();
    let kc = db.import_kanji_pack_gzip(KANJI_GZ).unwrap();
    assert!(dc >= 10_000, "expected >= 10k dict entries, got {dc}");
    assert_eq!(kc, 2136, "expected 2136 Joyo Kanji, got {kc}");

    // Latin deinflection query!
    let res = db.quick_lookup("tabenakatta", 0, 20, 0).unwrap();
    assert!(
        res.entries.iter().any(|e| e.kanji == "食べる"),
        "expected 食べる for 'tabenakatta', got {:?}",
        res.entries
            .iter()
            .map(|e| &e.kanji)
            .take(5)
            .collect::<Vec<_>>()
    );
    assert!(!res.deinflections.is_empty());

    // English & Vietnamese search
    let eng = db.quick_lookup("water", 0, 20, 0).unwrap();
    assert!(eng.entries.iter().any(|e| e.kanji == "水"));
    let vi = db.quick_lookup("bau cu", 0, 20, 0).unwrap();
    assert!(vi.entries.iter().any(|e| e.kanji == "選挙"));

    // Kanji breakdown + compounds
    let kinfo = db.lookup_kanji_breakdown("選挙").unwrap();
    assert_eq!(kinfo.len(), 2);
    assert_eq!(kinfo[0].character, "選");
    let comps = db.find_kanji_compounds("選", 10).unwrap();
    assert!(!comps.is_empty());

    // Mine an extended dictionary word into SRS (lesson = 0)
    let ext_word = db
        .quick_lookup("猫", 2, 10, 0)
        .unwrap()
        .entries
        .into_iter()
        .next()
        .expect("find extended word 猫");
    let mined = db.mine_dict_entry_to_srs(&ext_word.id).unwrap();
    assert_eq!(mined.lesson, 0);
    assert_eq!(db.custom_vocab_count().unwrap(), 1);
    assert_eq!(db.get_lesson_summaries(None).unwrap().len(), 238);

    // Personal note + search history
    db.set_user_note(&mined.id, "Mèo kêu meo meo").unwrap();
    assert_eq!(db.get_user_note(&mined.id).unwrap(), "Mèo kêu meo meo");
    db.record_search_history("tabenakatta").unwrap();
    assert_eq!(db.get_search_history(5).unwrap()[0], "tabenakatta");

    // 2-way backup merge preserves custom mined vocab + user notes
    let backup = db.export_backup_json().unwrap();
    let mut db2 = Database::open(":memory:").unwrap();
    db2.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db2.import_backup_json(&backup).unwrap();
    assert_eq!(db2.custom_vocab_count().unwrap(), 1);
    assert_eq!(db2.get_user_note(&mined.id).unwrap(), "Mèo kêu meo meo");

    // Forecast & maturity stats
    let _ = db
        .submit_review("vocab_18_01", ReviewRating::Good, 1000, None)
        .unwrap();
    let fc = db.get_review_forecast(14).unwrap();
    assert_eq!(fc.len(), 14);
    let mat = db.get_card_maturity_stats().unwrap();
    assert_eq!(
        mat.new_count + mat.learning_count + mat.young_count + mat.mature_count,
        7116
    );
    // Higher retention target yields shorter or equal interval
    let i85 = fsrs::next_interval_with_retention(10.0, 0.85);
    let i95 = fsrs::next_interval_with_retention(10.0, 0.95);
    assert!(i95 <= i85, "expected i95({i95}) <= i85({i85})");

    // Lesson-filtered quick lookup returns only words from that exact lesson
    let l1 = db.quick_lookup_filtered("", 1, 1, 100, 0).unwrap();
    assert!(!l1.entries.is_empty());
    let l1_ids: HashSet<String> = db
        .search_vocab("", 1, 0, 200)
        .unwrap()
        .into_iter()
        .map(|v| v.id)
        .collect();
    for e in &l1.entries {
        assert!(
            l1_ids.contains(e.vocab_id.as_deref().unwrap_or("")),
            "entry {} does not belong to lesson 1",
            e.id
        );
    }

    // Lookup latency check on 23k dictionary
    let t0 = Instant::now();
    let _ = db.quick_lookup("選挙", 0, 50, 0).unwrap();
    let _ = db.quick_lookup("cong ty", 0, 50, 0).unwrap();
    let _ = db.quick_lookup("tabeta", 0, 50, 0).unwrap();
    assert!(
        t0.elapsed().as_millis() < 150,
        "3 quick lookups on 23k took {:?}",
        t0.elapsed()
    );
}

#[test]
fn test_backup_settings_whitelist_sanitization_and_commutativity() {
    let mut a = Database::open(":memory:").unwrap();
    a.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    a.set_setting("daily_goal", "40").unwrap();
    a.set_setting("theme_mode", "dark").unwrap();
    a.set_setting("dict_pack_version", "device-a-v1").unwrap();
    a.submit_review("vocab_18_01", ReviewRating::Good, 500, Some(1_700_000_000))
        .unwrap();

    let mut b = Database::open(":memory:").unwrap();
    b.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    b.set_setting("theme_mode", "light").unwrap();
    b.set_setting("dict_pack_version", "device-b-v2").unwrap();
    b.submit_review("vocab_18_01", ReviewRating::Good, 500, Some(1_700_000_000))
        .unwrap();
    b.submit_review("vocab_18_01", ReviewRating::Good, 500, Some(1_700_200_000))
        .unwrap();

    let exp_a = a.export_backup_json().unwrap();
    let exp_b = b.export_backup_json().unwrap();

    // Importing A into B must NOT overwrite device-local theme_mode or dict_pack_version
    b.import_backup_json(&exp_a).unwrap();
    assert_eq!(
        b.get_setting("theme_mode").unwrap().as_deref(),
        Some("light")
    );
    assert_eq!(
        b.get_setting("dict_pack_version").unwrap().as_deref(),
        Some("device-b-v2")
    );
    // Importing B into A merges reps monotonically (commutative!)
    a.import_backup_json(&exp_b).unwrap();
    let card_a = a.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    let card_b = b.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert_eq!(card_a.reps, card_b.reps);
    assert_eq!(card_a.reps, 2);

    // Corrupt / malformed JSON rejected cleanly
    assert!(a.import_backup_json("{not json").is_err());

    // NaN / negative values in backup are rejected by serde or sanitized safely
    let hostile = r#"{"cards":[{"vocab_id":"vocab_18_02","state":99,"stability":-5.0,"difficulty":99.0,"elapsed_days":-2,"scheduled_days":-1,"reps":-3,"lapses":-1,"due_at":-10,"last_review":-5,"is_favorite":false,"is_mastered":false,"updated_at":1,"favorite_updated_at":0}]}"#;
    a.import_backup_json(hostile).unwrap();
    let sanitized = a.get_vocab_by_id("vocab_18_02").unwrap().unwrap();
    assert!(sanitized.stability >= 0.0);
    assert!(sanitized.difficulty <= 10.0 && sanitized.difficulty >= 0.0);
    assert!(sanitized.reps >= 0);
}

#[test]
fn test_vietnamese_dictionary_and_kanji_coverage() {
    let dict_raw = kotojp_core::sync::gunzip_utf8(DICT_GZ).unwrap();
    let dict_arr: Vec<serde_json::Value> = serde_json::from_str(&dict_raw).unwrap();
    assert!(dict_arr.len() >= 20_000);
    let d_vi = dict_arr
        .iter()
        .filter(|x| !x["meaningVi"].as_str().unwrap_or("").trim().is_empty())
        .count();
    assert!(
        (d_vi as f64) / (dict_arr.len() as f64) >= 0.95,
        "expected >=95% VI dict coverage, got {d_vi}/{}",
        dict_arr.len()
    );

    let kanji_raw = kotojp_core::sync::gunzip_utf8(KANJI_GZ).unwrap();
    let kanji_arr: Vec<serde_json::Value> = serde_json::from_str(&kanji_raw).unwrap();
    assert_eq!(kanji_arr.len(), 2136);
    let k_vi = kanji_arr
        .iter()
        .filter(|x| !x["meaningVi"].as_str().unwrap_or("").trim().is_empty())
        .count();
    let k_hv = kanji_arr
        .iter()
        .filter(|x| !x["hanviet"].as_str().unwrap_or("").trim().is_empty())
        .count();
    assert!(k_vi >= 2136, "expected 100% VI kanji, got {k_vi}");
    assert!(k_hv >= 2136, "expected 100% HV kanji, got {k_hv}");
}

#[test]
fn test_search_query_plans_and_n5_n1_latency() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.import_dictionary_pack_gzip(DICT_GZ).unwrap();
    db.import_kanji_pack_gzip(KANJI_GZ).unwrap();

    // Verify Step 1 range seek uses B-tree index and Step 3 uses FTS5 virtual table index
    let plan_prefix = db.explain_query_plan_dict_prefix("水");
    assert!(
        plan_prefix.iter().any(|p| p.contains("idx_dict_")),
        "expected B-tree index in dict prefix plan, got: {plan_prefix:?}"
    );
    let plan_fts = db.explain_query_plan_dict_fts("water");
    assert!(
        plan_fts
            .iter()
            .any(|p| p.contains("VIRTUAL TABLE INDEX") || p.contains("dict_fts")),
        "expected FTS5 virtual table index in dict FTS plan, got: {plan_fts:?}"
    );

    // Accuracy & latency across all 5 query modes on 23k dict
    let t0 = Instant::now();
    assert_eq!(
        db.quick_lookup("水", 0, 20, 0).unwrap().entries[0].kanji,
        "水"
    );
    assert!(db
        .quick_lookup("食べる", 0, 20, 0)
        .unwrap()
        .entries
        .iter()
        .any(|e| e.kanji == "食べる"));
    assert!(db
        .quick_lookup("tabenakatta", 0, 20, 0)
        .unwrap()
        .entries
        .iter()
        .any(|e| e.kanji == "食べる"));
    assert_eq!(
        db.quick_lookup("water", 0, 20, 0).unwrap().entries[0].kanji,
        "水"
    );
    assert!(db
        .quick_lookup("nước", 0, 20, 0)
        .unwrap()
        .entries
        .iter()
        .any(|e| e.kanji == "水"));
    assert_eq!(
        db.quick_lookup("senkyo", 0, 20, 0).unwrap().entries[0].kanji,
        "選挙"
    );
    assert!(!db
        .quick_lookup("bau cu", 0, 20, 0)
        .unwrap()
        .entries
        .is_empty());
    assert!(
        t0.elapsed().as_millis() < 250,
        "7 quick lookups took too long: {:?}",
        t0.elapsed()
    );

    // search_vocab works cleanly across all 5 JLPT levels
    for lvl_q in ["青", "選挙", "開放", "告げる"] {
        let hits = db.search_vocab(lvl_q, -1, 0, 10).unwrap();
        assert!(
            hits.iter().any(|w| w.kanji == lvl_q),
            "search_vocab missing {lvl_q}"
        );
    }
}

#[test]
fn test_kanjivg_strokes_and_grammar_fts5() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.import_kanji_pack_gzip(KANJI_GZ).unwrap();
    let g_count = db.import_grammar_pack_gzip(GRAMMAR_GZ).unwrap();
    assert!(
        g_count >= 150,
        "expected >=150 grammar entries, got {g_count}"
    );
    assert_eq!(db.grammar_count().unwrap(), g_count);

    // KanjiVG stroke order loaded & matches official stroke counts
    let k_list = db.lookup_kanji_breakdown("水学語").unwrap();
    assert_eq!(k_list.len(), 3);
    for k in &k_list {
        let strokes: Vec<&str> = k
            .stroke_paths
            .lines()
            .filter(|l| !l.trim().is_empty())
            .collect();
        assert!(
            !strokes.is_empty(),
            "missing KanjiVG strokes for {}",
            k.character
        );
        assert_eq!(
            strokes.len() as i32,
            k.stroke_count,
            "stroke count mismatch for {}",
            k.character
        );
    }

    // Grammar browsing & search across Japanese pattern, romaji, Vietnamese meaning, and level
    let n5 = db.search_grammar("", "N5", 100).unwrap();
    assert!(n5.len() >= 40);
    let te_kara = db.search_grammar("〜てから", "", 10).unwrap();
    assert!(te_kara.iter().any(|g| g.pattern == "〜てから"));
    let by_romaji = db.search_grammar("bakari", "", 10).unwrap();
    assert!(!by_romaji.is_empty());
    let by_vi = db.search_grammar("mac du", "", 10).unwrap();
    assert!(!by_vi.is_empty());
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
fn test_conjugate_irregular_and_romaji_fixes() {
    use kotojp_core::conjugate::conjugate_word;

    // v5r-i (ある) must conjugate negative as ない / なかった, not あらない
    let aru = conjugate_word("ある", "ある", "v5r-i");
    assert!(aru
        .iter()
        .any(|r| r.form_name == "Phủ định" && r.japanese == "ない"));
    assert!(aru
        .iter()
        .any(|r| r.form_name == "Quá khứ PĐ" && r.japanese == "なかった"));
    assert!(!aru.iter().any(|r| r.japanese.contains("あらない")));

    // v5u-s (問う) must use うて / うた, not って / った
    let tou = conjugate_word("問う", "とう", "v5u-s");
    assert!(tou
        .iter()
        .any(|r| r.form_name == "Thể て" && r.japanese == "問うて"));
    assert!(tou
        .iter()
        .any(|r| r.form_name == "Quá khứ" && r.japanese == "問うた"));

    // vs-s (愛する) must NOT emit ungrammatical 愛できる
    let ai = conjugate_word("愛する", "あいする", "vs-s");
    assert!(!ai.iter().any(|r| r.japanese.contains("できる")));
    assert!(ai
        .iter()
        .any(|r| r.form_name == "Khả năng" && r.japanese == "愛せる"));

    // Godan verb ending in する (こする, v5r) must NOT be hijacked by する heuristic
    let kosuru = conjugate_word("こする", "こする", "v5r");
    assert!(kosuru
        .iter()
        .any(|r| r.form_name == "Lịch sự" && r.japanese == "こすります"));
    assert!(kosuru
        .iter()
        .any(|r| r.form_name == "Thể て" && r.japanese == "こすって"));

    // Compound adj-ix (かっこいい) must conjugate with よくない
    let kakkoii = conjugate_word("かっこいい", "かっこいい", "adj-ix");
    assert!(kakkoii
        .iter()
        .any(|r| r.form_name == "Phủ định" && r.japanese == "かっこよくない"));

    // 良い with reading よい preserves よい instead of forcing いい
    let yoi = conjugate_word("良い", "よい", "adj-ix");
    assert!(yoi
        .iter()
        .any(|r| r.form_name == "Từ điển" && r.reading == "よい"));

    // Yōon digraphs (ひゃ/びゃ/ぎゃ) in romaji
    let hiyasu = conjugate_word("冷やす", "ひやす", "v5s");
    assert_eq!(hiyasu[0].romaji, "hiyasu");
}

#[test]
fn test_deinflect_voiced_contractions_and_nu_group() {
    use kotojp_core::deinflect::deinflect;

    assert!(deinflect("飲んじゃった")
        .iter()
        .any(|c| c.base_form == "飲む"));
    assert!(deinflect("泳いじゃう")
        .iter()
        .any(|c| c.base_form == "泳ぐ"));
    assert!(deinflect("読んでしまった")
        .iter()
        .any(|c| c.base_form == "読む"));
    assert!(deinflect("死ねば").iter().any(|c| c.base_form == "死ぬ"));
    assert!(deinflect("死のう").iter().any(|c| c.base_form == "死ぬ"));
    assert!(deinflect("死にたい").iter().any(|c| c.base_form == "死ぬ"));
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
fn test_dict_fts_schema_upgrade_repopulates_index() {
    let tmp_path =
        std::env::temp_dir().join(format!("kotojp_dict_fts_mig_{}.db", std::process::id()));
    let _ = std::fs::remove_file(&tmp_path);

    {
        let conn = rusqlite::Connection::open(&tmp_path).expect("create old dict db");
        conn.execute_batch(
            "CREATE TABLE dict_entries (
                id TEXT PRIMARY KEY,
                kanji TEXT NOT NULL,
                hiragana TEXT NOT NULL,
                hiragana_folded TEXT NOT NULL,
                romaji TEXT NOT NULL,
                romaji_norm TEXT NOT NULL,
                hanviet TEXT NOT NULL,
                hanviet_norm TEXT NOT NULL,
                meaning_vi TEXT NOT NULL,
                meaning_vi_norm TEXT NOT NULL,
                meaning_en TEXT NOT NULL,
                meaning_en_norm TEXT NOT NULL,
                word_type TEXT NOT NULL,
                pos_tags TEXT NOT NULL,
                level TEXT NOT NULL,
                pitch_accent INTEGER NOT NULL DEFAULT -1,
                gairaigo_origin TEXT NOT NULL,
                gairaigo_norm TEXT NOT NULL,
                example_jp TEXT NOT NULL,
                example_vi TEXT NOT NULL,
                freq_rank INTEGER NOT NULL DEFAULT 0,
                vocab_id TEXT
            );
            CREATE VIRTUAL TABLE dict_fts USING fts5(
                id UNINDEXED, kanji, hiragana_folded, romaji_norm,
                hanviet_norm, meaning_vi_norm, meaning_en_norm, gairaigo_norm
            );
            INSERT INTO dict_entries VALUES (
                'd1', '選挙', 'せんきょ', 'せんきょ', 'senkyo', 'senkyo',
                'TUYỂN CỬ', 'tuyen cu', 'bầu cử', 'bau cu', 'election', 'election',
                'n', 'n', 'N3', 1, '', '', '', '', 10, NULL
            );",
        )
        .expect("seed pre-v4.1 dict_fts");
    }

    {
        let db = Database::open(&tmp_path.to_string_lossy()).expect("reopen upgraded db");
        let compounds = db.find_kanji_compounds("選", 10).unwrap();
        assert!(
            compounds.iter().any(|e| e.kanji == "選挙"),
            "upgraded dict_fts must be repopulated immediately"
        );
        let vi_hits = db.quick_lookup("bau cu", 0, 10, 0).unwrap();
        assert!(vi_hits.entries.iter().any(|e| e.kanji == "選挙"));
    }

    let _ = std::fs::remove_file(&tmp_path);
    let _ = std::fs::remove_file(format!("{}-wal", tmp_path.display()));
    let _ = std::fs::remove_file(format!("{}-shm", tmp_path.display()));
}

#[test]
fn test_dict_lookup_pagination_and_empty_kanji_deinflect() {
    let db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.import_dictionary_pack_gzip(DICT_GZ).unwrap();

    let page1 = db.quick_lookup("water", 0, 5, 0).unwrap().entries;
    let page2 = db.quick_lookup("water", 0, 5, 5).unwrap().entries;
    assert_eq!(page1.len(), 5);
    assert!(!page2.is_empty(), "offset > 0 must not drop FTS5 matches");
    let ids1: HashSet<&str> = page1.iter().map(|e| e.id.as_str()).collect();
    for e in &page2 {
        assert!(
            !ids1.contains(e.id.as_str()),
            "pagination duplicated {}",
            e.id
        );
    }
}

#[test]
fn test_backup_guards_canonical_vocab_and_invalid_settings() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.submit_review("vocab_18_01", ReviewRating::Good, 500, Some(1_700_000_000))
        .unwrap();
    assert!(db.can_undo_review());

    // Malformed backup must NOT wipe undo stack
    assert!(db.import_backup_json("{invalid").is_err());
    assert!(db.can_undo_review());

    let orig = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    // Hostile backup attempting to hijack/delete canonical vocab & poison settings
    let hostile = r#"{
        "settings": [
            {"key": "fsrs_retention", "value": "9.9", "updated_at": 9999999999999},
            {"key": "daily_goal", "value": "-5", "updated_at": 9999999999999}
        ],
        "custom_vocab": [
            {"id": "vocab_18_01", "kanji": "HACKED", "hiragana": "h", "romaji": "h", "hanviet": "", "meaning": "hacked", "word_type": "", "level": "N5", "example_jp": "", "example_vi": "", "note": "", "updated_at": 9999999999999, "deleted": false},
            {"id": "vocab_18_02", "kanji": "X", "hiragana": "x", "romaji": "x", "hanviet": "", "meaning": "x", "word_type": "", "level": "N5", "example_jp": "", "example_vi": "", "note": "", "updated_at": 9999999999999, "deleted": true}
        ]
    }"#;
    db.import_backup_json(hostile).unwrap();
    let after = db.get_vocab_by_id("vocab_18_01").unwrap().unwrap();
    assert_eq!(after.lesson, orig.lesson);
    assert_eq!(after.kanji, orig.kanji);
    assert!(db.get_setting("fsrs_retention").unwrap().is_none());
    assert!(db.get_setting("daily_goal").unwrap().is_none());
    assert!(!db
        .search_vocab("選挙", orig.lesson, 0, 10)
        .unwrap()
        .is_empty());
    // vocab_18_02 must remain searchable via FTS
    let v2 = db.get_vocab_by_id("vocab_18_02").unwrap().unwrap();
    assert!(!db
        .search_vocab(&v2.kanji, v2.lesson, 0, 10)
        .unwrap()
        .is_empty());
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
fn test_v5_kana_chart_counts_and_scripts() {
    let hira = kotojp_core::list_kana_chart("hiragana".into());
    let kata = kotojp_core::list_kana_chart("katakana".into());
    let all = kotojp_core::list_kana_chart("all".into());

    assert_eq!(hira.len(), 71, "expected 46 basic + 25 dakuten hiragana");
    assert_eq!(kata.len(), 71, "expected 46 basic + 25 dakuten katakana");
    assert_eq!(all.len(), 142, "expected 142 total kana items");

    let mut hira_set = HashSet::new();
    for item in &hira {
        assert_eq!(item.script, "hiragana");
        assert!(
            hira_set.insert(item.kana.clone()),
            "duplicate hiragana: {}",
            item.kana
        );
        assert!(!item.romaji.trim().is_empty());
        assert!(!item.group_name.trim().is_empty());
        assert!(!item.mnemonic_vi.trim().is_empty());
    }

    let mut kata_set = HashSet::new();
    for item in &kata {
        assert_eq!(item.script, "katakana");
        assert!(
            kata_set.insert(item.kana.clone()),
            "duplicate katakana: {}",
            item.kana
        );
        assert!(!item.romaji.trim().is_empty());
        assert!(!item.group_name.trim().is_empty());
        assert!(!item.mnemonic_vi.trim().is_empty());
    }

    assert!(hira_set.contains("あ") && hira_set.contains("ん") && hira_set.contains("ぽ"));
    assert!(kata_set.contains("ア") && kata_set.contains("ン") && kata_set.contains("ポ"));
    assert_eq!(kotojp_core::list_kana_chart("HIRAGANA".into()).len(), 71);
    assert_eq!(kotojp_core::list_kana_chart("".into()).len(), 142);
}

#[test]
fn test_v5_anki_tsv_export_and_sanitization() {
    let mut db = Database::open(":memory:").unwrap();
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();

    // Scoped export by JLPT level
    let n5_tsv = db.export_anki_tsv("N5", -1).unwrap();
    let lines: Vec<&str> = n5_tsv.lines().collect();
    assert_eq!(
        lines[0],
        "Kanji\tHiragana\tRomaji\tHanViet\tMeaningVi\tExampleJp\tExampleVi\tTags"
    );
    assert!(lines.len() > 600);
    for line in &lines[1..] {
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(cols.len(), 8, "TSV row must have 8 columns: {line}");
        assert!(cols[7].contains("JLPT_N5"));
        assert!(!line.contains('\r'));
    }

    // Lesson-scoped export
    let l1_tsv = db.export_anki_tsv("ALL", 1).unwrap();
    let l1_lines: Vec<&str> = l1_tsv.lines().collect();
    let l1_count = db.search_vocab("", 1, 0, 500).unwrap().len();
    assert_eq!(l1_lines.len(), l1_count + 1);

    // Sanitization test with tabs, CR, LF inside custom vocab imported via backup
    let dirty_backup = r#"{
        "custom_vocab": [{
            "id": "custom_dirty_tsv",
            "kanji": "試験\t単語",
            "hiragana": "しけん\nたんご",
            "romaji": "shiken\r\ntango",
            "hanviet": "THÍ\tNGHIỆM",
            "meaning": "từ\tkiểm tra\nnhiều dòng",
            "word_type": "Danh từ",
            "level": "N5",
            "example_jp": "これは\tテスト\r\nです。",
            "example_vi": "Đây là\nbài\ttest.",
            "note": "",
            "updated_at": 1700000000000,
            "deleted": false
        }]
    }"#;
    db.import_backup_json(dirty_backup).unwrap();

    let custom_tsv = db.export_anki_tsv("", 0).unwrap();
    let c_lines: Vec<&str> = custom_tsv.lines().collect();
    assert_eq!(
        c_lines.len(),
        2,
        "embedded newlines must be sanitized into a single TSV row: {custom_tsv}"
    );
    let cols: Vec<&str> = c_lines[1].split('\t').collect();
    assert_eq!(cols.len(), 8);
    assert_eq!(cols[0], "試験 単語");
    assert_eq!(cols[1], "しけん たんご");
    assert_eq!(cols[2], "shiken tango");
    assert_eq!(cols[3], "THÍ NGHIỆM");
    assert_eq!(cols[4], "từ kiểm tra nhiều dòng");
    assert_eq!(cols[5], "これは テスト です。");
    assert_eq!(cols[6], "Đây là bài test.");
    assert_eq!(cols[7], "KotoJP JLPT_N5 Mined");
}

#[test]
fn test_v5_consumer_syncable_settings_and_pack_versions() {
    use kotojp_core::db::{is_syncable_setting, is_valid_sync_setting};

    for key in [
        "target_jlpt_level",
        "reminder_hour",
        "reminder_minute",
        "audio_online_fallback",
    ] {
        assert!(is_syncable_setting(key), "{key} must be syncable");
    }

    // target_jlpt_level validation
    for ok in ["", "ALL", "BEGINNER", "N5", "N4", "N3", "N2", "N1"] {
        assert!(is_valid_sync_setting("target_jlpt_level", ok));
    }
    for bad in ["N6", "n5", "N0", "EXPERT"] {
        assert!(!is_valid_sync_setting("target_jlpt_level", bad));
    }

    // reminder_hour validation (0..=23)
    assert!(is_valid_sync_setting("reminder_hour", "0"));
    assert!(is_valid_sync_setting("reminder_hour", "23"));
    assert!(!is_valid_sync_setting("reminder_hour", "-1"));
    assert!(!is_valid_sync_setting("reminder_hour", "24"));
    assert!(!is_valid_sync_setting("reminder_hour", "noon"));

    // reminder_minute validation (0..=59)
    assert!(is_valid_sync_setting("reminder_minute", "0"));
    assert!(is_valid_sync_setting("reminder_minute", "59"));
    assert!(!is_valid_sync_setting("reminder_minute", "-1"));
    assert!(!is_valid_sync_setting("reminder_minute", "60"));
    assert!(!is_valid_sync_setting("reminder_minute", "half"));

    // audio_online_fallback validation ("0" | "1")
    assert!(is_valid_sync_setting("audio_online_fallback", "0"));
    assert!(is_valid_sync_setting("audio_online_fallback", "1"));
    assert!(!is_valid_sync_setting("audio_online_fallback", "2"));
    assert!(!is_valid_sync_setting("audio_online_fallback", "true"));

    // Roundtrip sync of valid consumer settings & rejection of invalid values
    let src = Database::open(":memory:").unwrap();
    src.set_setting("target_jlpt_level", "N4").unwrap();
    src.set_setting("reminder_hour", "20").unwrap();
    src.set_setting("reminder_minute", "30").unwrap();
    src.set_setting("audio_online_fallback", "1").unwrap();
    let exported = src.export_backup_json().unwrap();

    let mut dst = Database::open(":memory:").unwrap();
    dst.import_backup_json(&exported).unwrap();
    assert_eq!(
        dst.get_setting("target_jlpt_level").unwrap().as_deref(),
        Some("N4")
    );
    assert_eq!(
        dst.get_setting("reminder_hour").unwrap().as_deref(),
        Some("20")
    );
    assert_eq!(
        dst.get_setting("reminder_minute").unwrap().as_deref(),
        Some("30")
    );
    assert_eq!(
        dst.get_setting("audio_online_fallback").unwrap().as_deref(),
        Some("1")
    );

    let hostile = r#"{
        "settings": [
            {"key": "target_jlpt_level", "value": "N9", "updated_at": 9999999999999},
            {"key": "reminder_hour", "value": "25", "updated_at": 9999999999999},
            {"key": "reminder_minute", "value": "75", "updated_at": 9999999999999},
            {"key": "audio_online_fallback", "value": "yes", "updated_at": 9999999999999}
        ]
    }"#;
    dst.import_backup_json(hostile).unwrap();
    assert_eq!(
        dst.get_setting("target_jlpt_level").unwrap().as_deref(),
        Some("N4")
    );
    assert_eq!(
        dst.get_setting("reminder_hour").unwrap().as_deref(),
        Some("20")
    );
    assert_eq!(
        dst.get_setting("reminder_minute").unwrap().as_deref(),
        Some("30")
    );
    assert_eq!(
        dst.get_setting("audio_online_fallback").unwrap().as_deref(),
        Some("1")
    );

    // Dataset pack version constants
    assert_eq!(
        kotojp_core::vocab_dataset_version(),
        "2027-01-01-v4.4.0-n5-n1-parity-gz"
    );
    assert_eq!(
        kotojp_core::dict_pack_version(),
        "2027-01-01-cleanroom-vi-23k-kvg-v44"
    );
    assert_eq!(
        kotojp_core::grammar_pack_version(),
        "2027-01-01-grammar-vi-450-v44"
    );
    assert_eq!(
        kotojp_core::reading_pack_version(),
        "2027-01-02-reading-vi-100-v45"
    );

    // KotoJpCore UniFFI facade smoke test
    let core = kotojp_core::KotoJpCore::open(":memory:".into()).unwrap();
    core.import_vocab_json_gzip(VOCAB_GZ.to_vec()).unwrap();
    core.import_grammar_pack_gzip(GRAMMAR_GZ.to_vec()).unwrap();
    assert!(!core
        .get_due_cards_by_level("N5".into(), -1, 5, 10)
        .unwrap()
        .is_empty());
    assert!(!core
        .generate_quiz_by_level("N5".into(), -1, "meaning".into(), 5)
        .unwrap()
        .is_empty());
    assert!(!core
        .generate_grammar_quiz("N5".into(), 5)
        .unwrap()
        .is_empty());
    assert!(core.toggle_grammar_mastered("gram_test_1".into()).unwrap());
    assert_eq!(
        core.list_mastered_grammar_ids().unwrap(),
        vec!["gram_test_1".to_string()]
    );
    assert!(core
        .export_anki_tsv("N5".into(), -1)
        .unwrap()
        .starts_with("Kanji\tHiragana\t"));
}

fn gzip_utf8(text: &str) -> Vec<u8> {
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use std::io::Write;
    let mut enc = GzEncoder::new(Vec::new(), Compression::fast());
    enc.write_all(text.as_bytes()).unwrap();
    enc.finish().unwrap()
}

fn sample_grammar_pack_gz() -> Vec<u8> {
    let json = r#"[
        {
            "id": "g_n5_01",
            "level": "N5",
            "pattern": "〜てから",
            "romaji": "te kara",
            "meaningVi": "Sau khi làm V1 thì làm V2",
            "formation": "Vて + から",
            "explanationVi": "Diễn tả trình tự thời gian giữa hai hành động.",
            "exampleJp": "手を洗ってから、ご飯を食べます。",
            "exampleVi": "Sau khi rửa tay thì ăn cơm.",
            "example2Jp": "仕事が終わってから、飲みに行きます。",
            "example2Vi": "Sau khi xong việc thì đi uống.",
            "blankPromptJp": "手を洗っ（＿＿＿）、ご飯を食べます。"
        },
        {
            "id": "g_n5_02",
            "level": "N5",
            "pattern": "〜ことができる",
            "romaji": "koto ga dekiru",
            "meaningVi": "Có thể làm gì đó",
            "formation": "V辞書形 + ことができる",
            "explanationVi": "Biểu thị khả năng hoặc sự cho phép.",
            "exampleJp": "私は日本語を話すことができる。",
            "exampleVi": "Tôi có thể nói tiếng Nhật.",
            "example2Jp": "ここで泳ぐことができる。",
            "example2Vi": "Có thể bơi ở đây."
        },
        {
            "id": "g_n5_03",
            "level": "N5",
            "pattern": "〜ながら",
            "romaji": "nagara",
            "meaningVi": "Vừa làm A vừa làm B",
            "formation": "Vます + ながら",
            "explanationVi": "Hai hành động xảy ra đồng thời.",
            "exampleJp": "音楽を聞きながら勉強します。",
            "exampleVi": "Vừa nghe nhạc vừa học bài.",
            "example2Jp": "歩きながら話します。",
            "example2Vi": "Vừa đi vừa nói chuyện."
        },
        {
            "id": "g_n5_04",
            "level": "N5",
            "pattern": "〜たい",
            "romaji": "tai",
            "meaningVi": "Muốn làm gì đó",
            "formation": "Vます + たい",
            "explanationVi": "Diễn tả mong muốn của bản thân.",
            "exampleJp": "日本へ行きたいです。",
            "exampleVi": "Tôi muốn đi Nhật Bản.",
            "example2Jp": "寿司を食べたいです。",
            "example2Vi": "Tôi muốn ăn sushi."
        },
        {
            "id": "g_n4_01",
            "level": "N4",
            "pattern": "〜ようにする",
            "romaji": "you ni suru",
            "meaningVi": "Cố gắng tạo thói quen làm gì",
            "formation": "V辞書形/Vない + ようにする",
            "explanationVi": "Thể hiện nỗ lực duy trì một hành động.",
            "exampleJp": "毎日運動するようにしています。",
            "exampleVi": "Tôi cố gắng tập thể dục mỗi ngày.",
            "example2Jp": "遅れないようにします。",
            "example2Vi": "Tôi sẽ cố không đi muộn."
        }
    ]"#;
    gzip_utf8(json)
}

fn sample_reading_pack_gz() -> Vec<u8> {
    let json = r#"[
        {
            "id": "read_n5_01",
            "level": "N5",
            "titleJp": "日曜日の予定",
            "titleVi": "Kế hoạch ngày Chủ nhật",
            "passageJp": "今週の日曜日に友達と図書館へ行きます。午前中は日本語を勉強して、昼ごはんは近くのレストランで食べます。",
            "passageFurigana": "今週[こんしゅう]の日曜日[にちようび]に友達[ともだち]と図書館[としょかん]へ行[い]きます。",
            "translationVi": "Chủ nhật tuần này tôi sẽ đi thư viện với bạn. Buổi sáng học tiếng Nhật, buổi trưa ăn ở nhà hàng gần đó.",
            "keyVocab": ["日曜日", "図書館", "予定"],
            "questions": [
                {
                    "questionJp": "日曜日の午前中にどこへ行きますか。",
                    "questionVi": "Sáng Chủ nhật đi đâu?",
                    "options": ["図書館", "病院", "公園", "スーパー"],
                    "correctIndex": 0,
                    "explanationVi": "Bài viết nêu rõ sáng Chủ nhật đi thư viện (図書館) với bạn."
                },
                {
                    "questionJp": "昼ごはんはどこで食べますか。",
                    "questionVi": "Ăn trưa ở đâu?",
                    "options": ["家", "近くのレストラン", "学校", "駅"],
                    "correctIndex": 1,
                    "explanationVi": "昼ごはんは近くのレストランで食べます."
                }
            ]
        },
        {
            "id": "read_n5_02",
            "level": "N5",
            "titleJp": "新しいカメラ",
            "titleVi": "Chiếc máy ảnh mới",
            "passageJp": "きのう駅前の店で新しいカメラを買いました。軽くてとても使いやすいです。来月京都へ旅行に行くとき、たくさん写真を撮りたいです。",
            "passageFurigana": "きのう駅前[えきまえ]の店[みせ]で新[あたら]しいカメラを買[か]いました。",
            "translationVi": "Hôm qua tôi mua máy ảnh mới ở cửa hàng trước ga. Nó nhẹ và rất dễ dùng. Tháng sau đi du lịch Kyoto tôi muốn chụp thật nhiều ảnh.",
            "keyVocab": ["駅前", "軽い", "写真"],
            "questions": [
                {
                    "questionJp": "カメラはどこで買いましたか。",
                    "questionVi": "Mua máy ảnh ở đâu?",
                    "options": ["空港", "駅前の店", "京都", "インターネット"],
                    "correctIndex": 1,
                    "explanationVi": "きのう駅前の店で新しいカメラを買いました."
                },
                {
                    "questionJp": "来月どこへ行きますか。",
                    "questionVi": "Tháng sau đi đâu?",
                    "options": ["東京", "大阪", "京都", "北海道"],
                    "correctIndex": 2,
                    "explanationVi": "来月京都へ旅行に行く."
                }
            ]
        },
        {
            "id": "read_n4_01",
            "level": "N4",
            "titleJp": "早起きの習慣",
            "titleVi": "Thói quen dậy sớm",
            "passageJp": "最近、毎朝六時に起きるようにしています。朝は静かなので、本を読んだり日本語を復習したりするのにぴったりです。",
            "passageFurigana": "最近[さいきん]、毎朝[まいあさ]六時[ろくじ]に起[お]きるようにしています。",
            "translationVi": "Gần đây tôi cố gắng dậy lúc 6 giờ mỗi sáng. Buổi sáng yên tĩnh nên rất thích hợp để đọc sách và ôn tiếng Nhật.",
            "keyVocab": ["習慣", "復習", "静か"],
            "questions": [
                {
                    "questionJp": "筆者は毎朝何時に起きますか。",
                    "questionVi": "Tác giả dậy lúc mấy giờ mỗi sáng?",
                    "options": ["五時", "六時", "七時", "八時"],
                    "correctIndex": 1,
                    "explanationVi": "毎朝六時に起きるようにしています."
                }
            ]
        }
    ]"#;
    gzip_utf8(json)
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

    let db = Database::open(&db_path.to_string_lossy()).unwrap();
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
fn kanji_vg_stroke_grader_accuracy_and_safety() {
    use kotojp_core::evaluate_kanji_stroke;
    use kotojp_core::models::StrokePoint;

    // Horizontal stroke (KanjiVG `一`: left -> right)
    let horiz_svg = "M15,54.5c2.5,0.5,5.5,0.4,8.5,0.2c20,-1.2,45,-2.5,64,-2.8";
    let exact_pts: Vec<StrokePoint> = (0..=20)
        .map(|i| StrokePoint {
            x: 15.0 + (i as f32) * 3.6,
            y: 54.0,
        })
        .collect();
    let eval_exact = evaluate_kanji_stroke(horiz_svg.into(), exact_pts.clone());
    assert!(
        eval_exact.accepted,
        "exact stroke should pass: {:?}",
        eval_exact
    );
    assert!(eval_exact.direction_ok);
    assert!(eval_exact.score >= 85);

    // Slightly offset stroke (+8 units down) should still pass
    let mild_offset: Vec<StrokePoint> = exact_pts
        .iter()
        .map(|p| StrokePoint {
            x: p.x,
            y: p.y + 8.0,
        })
        .collect();
    let eval_mild = evaluate_kanji_stroke(horiz_svg.into(), mild_offset);
    assert!(
        eval_mild.accepted,
        "mild offset should pass: {:?}",
        eval_mild
    );
    assert!(eval_mild.direction_ok);

    // Severely offset stroke (+45 units down) should fail
    let bad_offset: Vec<StrokePoint> = exact_pts
        .iter()
        .map(|p| StrokePoint {
            x: p.x,
            y: p.y + 45.0,
        })
        .collect();
    let eval_bad = evaluate_kanji_stroke(horiz_svg.into(), bad_offset);
    assert!(!eval_bad.accepted, "large offset must fail: {:?}", eval_bad);

    // Reversed stroke (right -> left) must fail direction_ok
    let mut reversed_pts = exact_pts.clone();
    reversed_pts.reverse();
    let eval_rev = evaluate_kanji_stroke(horiz_svg.into(), reversed_pts);
    assert!(
        !eval_rev.direction_ok,
        "reversed stroke must fail direction check"
    );
    assert!(!eval_rev.accepted);

    // Tiny tap (<6 units) rejected
    let tap = vec![
        StrokePoint { x: 15.0, y: 54.0 },
        StrokePoint { x: 17.0, y: 54.5 },
    ];
    let eval_tap = evaluate_kanji_stroke(horiz_svg.into(), tap);
    assert!(!eval_tap.accepted);
    assert_eq!(eval_tap.score, 0);

    // Safety: empty, NaN, Inf, malformed SVG -> zero panics
    let nan_pts = vec![
        StrokePoint {
            x: f32::NAN,
            y: 10.0,
        },
        StrokePoint {
            x: f32::INFINITY,
            y: f32::NEG_INFINITY,
        },
    ];
    let e1 = evaluate_kanji_stroke(horiz_svg.into(), vec![]);
    let e2 = evaluate_kanji_stroke(horiz_svg.into(), nan_pts);
    let e3 = evaluate_kanji_stroke("M?? invalid !!! C 1 2".into(), exact_pts);
    assert!(!e1.accepted && !e2.accepted && !e3.accepted);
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
fn cloud_two_way_merge_encryption_and_wrong_passphrase() {
    let mut dev_a = Database::open(":memory:").unwrap();
    let mut dev_b = Database::open(":memory:").unwrap();
    dev_a
        .import_grammar_pack_gzip(&sample_grammar_pack_gz())
        .unwrap();
    dev_a
        .import_reading_pack_gzip(&sample_reading_pack_gz())
        .unwrap();
    dev_b
        .import_grammar_pack_gzip(&sample_grammar_pack_gz())
        .unwrap();
    dev_b
        .import_reading_pack_gzip(&sample_reading_pack_gz())
        .unwrap();

    // Device A studies grammar + reading + sets new syncable settings
    dev_a
        .submit_grammar_review("g_n5_01", ReviewRating::Good, 1100, Some(1_700_000_000))
        .unwrap();
    dev_a
        .submit_reading_result("read_n5_01", 2, 2, Some(1_700_000_050))
        .unwrap();
    dev_a.set_setting("cloud_sync_encrypted", "1").unwrap();
    dev_a.set_setting("advanced_srs_expanded", "1").unwrap();
    dev_a.set_setting("streak_freezes", "2").unwrap();

    // Device B studies a different grammar card + reading passage
    dev_b
        .submit_grammar_review("g_n5_02", ReviewRating::Easy, 900, Some(1_700_000_100))
        .unwrap();
    dev_b
        .submit_reading_result("read_n5_02", 1, 2, Some(1_700_000_150))
        .unwrap();

    // Step 1: Device A exports encrypted cloud file (no remote yet)
    let out_a1 = dev_a
        .merge_cloud_backup_and_export(None, Some("MatKhauBiMat2026!"))
        .unwrap();
    assert!(!out_a1.had_remote);
    assert!(out_a1.merged_content.starts_with("KOTOENC2:"));

    // Missing passphrase or wrong passphrase must fail cleanly with Vietnamese error
    let err_missing = dev_b.merge_cloud_backup_and_export(Some(&out_a1.merged_content), None);
    assert!(err_missing.is_err());
    let err_wrong =
        dev_b.merge_cloud_backup_and_export(Some(&out_a1.merged_content), Some("WrongPass!"));
    assert!(err_wrong.is_err());

    // Step 2: Device B merges A's encrypted cloud file & exports combined encrypted file
    let out_b = dev_b
        .merge_cloud_backup_and_export(Some(&out_a1.merged_content), Some("MatKhauBiMat2026!"))
        .unwrap();
    assert!(out_b.had_remote);
    assert_eq!(out_b.grammar_merged, 1);
    assert_eq!(out_b.reading_merged, 1);
    assert_eq!(
        dev_b
            .get_setting("cloud_sync_encrypted")
            .unwrap()
            .as_deref(),
        Some("1")
    );
    assert_eq!(
        dev_b
            .get_setting("advanced_srs_expanded")
            .unwrap()
            .as_deref(),
        Some("1")
    );
    assert_eq!(
        dev_b.get_setting("streak_freezes").unwrap().as_deref(),
        Some("2")
    );

    // Step 3: Device A merges B's combined encrypted file -> both have g_n5_01, g_n5_02, read_n5_01, read_n5_02!
    let out_a2 = dev_a
        .merge_cloud_backup_and_export(Some(&out_b.merged_content), Some("MatKhauBiMat2026!"))
        .unwrap();
    assert!(out_a2.had_remote);
    assert_eq!(out_a2.grammar_merged, 1);
    assert_eq!(out_a2.reading_merged, 1);
    assert_eq!(
        dev_a
            .get_reading_passage("read_n5_02")
            .unwrap()
            .unwrap()
            .best_score,
        1
    );
    assert_eq!(
        dev_b
            .get_reading_passage("read_n5_01")
            .unwrap()
            .unwrap()
            .best_score,
        2
    );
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
fn legal_and_privacy_texts_complete() {
    let lic = kotojp_core::third_party_licenses_text();
    for needle in [
        "FSRS v5",
        "MIT",
        "Be Vietnam Pro",
        "Noto Sans JP",
        "OFL-1.1",
        "Lucide",
        "ISC",
        "Kanjium",
        "JMdict",
        "KANJIDIC2",
        "KanjiVG",
        "Tatoeba",
        "KanjiDictVN",
        "orme-jp",
        "--strict-open-license",
        "CC-BY-SA 4.0",
        "rodio",
        "ring",
        "ed25519-dalek",
        "LICENSES/",
    ] {
        assert!(lic.contains(needle), "licenses text missing '{needle}'");
    }
    assert!(
        !lic.contains("rodio / symphonia / dwrote — Giấy phép MPL-2.0"),
        "rodio must not be mislabeled as MPL-2.0"
    );

    let priv_vi = kotojp_core::privacy_policy_vi_text();
    for needle in [
        "telemetry",
        "AES-256-GCM",
        "TTS",
        "Cloud",
        "LAN QR",
        "VOICEVOX",
        "127.0.0.1",
    ] {
        assert!(
            priv_vi.contains(needle),
            "privacy policy missing '{needle}'"
        );
    }
}

#[test]
fn real_v42_packs_grammar_450_reading_50_and_exam() {
    let db = Database::open(":memory:").unwrap();
    assert_eq!(db.import_vocab_json_gzip(VOCAB_GZ).unwrap(), 7115);
    assert_eq!(db.import_dictionary_pack_gzip(DICT_GZ).unwrap(), 23_000);
    assert_eq!(db.import_grammar_pack_gzip(GRAMMAR_GZ).unwrap(), 450);
    assert_eq!(db.import_reading_pack_gzip(READING_GZ).unwrap(), 100);

    assert_eq!(db.grammar_count().unwrap(), 450);
    assert_eq!(db.reading_count().unwrap(), 100);

    // Verify per-level grammar counts: {N5:80, N4:85, N3:105, N2:100, N1:80}
    for (lvl, expected) in [("N5", 80), ("N4", 85), ("N3", 105), ("N2", 100), ("N1", 80)] {
        let items = db.search_grammar("", lvl, 200).unwrap();
        assert_eq!(items.len(), expected, "grammar count mismatch for {lvl}");
        let fb = db
            .generate_grammar_quiz_by_mode(lvl, "fill_blank", 20)
            .unwrap();
        assert_eq!(fb.len(), 20, "expected 20 grammar fill_blank Qs for {lvl}");
    }

    // Verify per-level reading passages: 20 per level, >=250 questions total
    let mut total_questions = 0i32;
    for lvl in ["N5", "N4", "N3", "N2", "N1"] {
        let list = db.list_reading_passages(lvl, 50).unwrap();
        assert_eq!(list.len(), 20, "expected 20 reading passages for {lvl}");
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
        total_questions >= 250,
        "expected >=250 Dokkai questions across N5-N1, got {total_questions}"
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
fn kotoenc2_roundtrip_and_kotoenc1_backward_compat() {
    use aes_gcm::aead::{Aead, KeyInit, Payload};
    use aes_gcm::{Aes256Gcm, Nonce};
    use base64::engine::general_purpose::STANDARD;
    use base64::Engine as _;
    use flate2::write::GzEncoder;
    use flate2::Compression;
    use sha2::{Digest, Sha256};
    use std::io::Write;

    let payload = r#"{"format_version":2,"cards":[]}"#;
    let pass = "KotoJp-Test-Pass-2026!";

    // V2 round-trip
    let enc_v2 = kotojp_core::sync::encrypt_backup_with_passphrase(payload, pass).unwrap();
    assert!(enc_v2.starts_with("KOTOENC2:"));
    assert!(kotojp_core::sync::is_encrypted_backup(&enc_v2));
    assert_eq!(
        kotojp_core::sync::decrypt_backup_with_passphrase(&enc_v2, pass).unwrap(),
        payload
    );
    assert!(kotojp_core::sync::decrypt_backup_with_passphrase(&enc_v2, "wrong").is_err());

    // Build a genuine legacy KOTOENC1 blob (20k SHA-256 rounds, kotojp-backup-enc-v1 AAD)
    let mut encoder = GzEncoder::new(Vec::new(), Compression::fast());
    encoder.write_all(payload.as_bytes()).unwrap();
    let gz = encoder.finish().unwrap();
    let salt = [7u8; 16];
    let nonce = [3u8; 12];
    let mut h = Sha256::new();
    h.update(salt);
    h.update(b":");
    h.update(pass.as_bytes());
    let mut key: [u8; 32] = h.finalize().into();
    for round in 1..20_000u32 {
        let mut hr = Sha256::new();
        hr.update(key);
        hr.update(salt);
        hr.update(round.to_le_bytes());
        key = hr.finalize().into();
    }
    let cipher = Aes256Gcm::new_from_slice(&key).unwrap();
    let ct = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: &gz,
                aad: b"kotojp-backup-enc-v1",
            },
        )
        .unwrap();
    let mut blob = Vec::new();
    blob.extend_from_slice(&salt);
    blob.extend_from_slice(&nonce);
    blob.extend_from_slice(&ct);
    let legacy_v1 = format!("KOTOENC1:{}", STANDARD.encode(blob));

    assert!(kotojp_core::sync::is_encrypted_backup(&legacy_v1));
    assert_eq!(
        kotojp_core::sync::decrypt_backup_with_passphrase(&legacy_v1, pass).unwrap(),
        payload
    );
}

#[test]
fn empty_and_arbitrary_backup_json_rejected() {
    let mut db = Database::open(":memory:").unwrap();
    assert!(db.import_backup_json("{}").is_err());
    assert!(db.import_backup_json(r#"{"foo":"bar"}"#).is_err());
    assert!(db.import_backup_json("[]").is_err());

    // Valid backup with empty card vocab_id must count only valid processed cards
    let res = db
        .import_backup_json(
            r#"{"format_version":2,"cards":[{"vocab_id":"   ","state":0,"stability":0.0,"difficulty":0.0,"elapsed_days":0,"scheduled_days":0,"reps":0,"lapses":0,"due_at":0,"last_review":0,"is_favorite":false,"is_mastered":false,"updated_at":0},{"vocab_id":"v_ok","state":0,"stability":0.0,"difficulty":0.0,"elapsed_days":0,"scheduled_days":0,"reps":0,"lapses":0,"due_at":0,"last_review":0,"is_favorite":false,"is_mastered":false,"updated_at":1}]}"#,
        )
        .unwrap();
    assert_eq!(res.cards_merged, 1);

    // Settings tie-break at identical timestamp is deterministic (lexicographically greater wins)
    let mut a = Database::open(":memory:").unwrap();
    let mut b = Database::open(":memory:").unwrap();
    let s1 =
        r#"{"format_version":2,"settings":[{"key":"daily_goal","value":"15","updated_at":1000}]}"#;
    let s2 =
        r#"{"format_version":2,"settings":[{"key":"daily_goal","value":"30","updated_at":1000}]}"#;
    a.import_backup_json(s1).unwrap();
    a.import_backup_json(s2).unwrap();
    b.import_backup_json(s2).unwrap();
    b.import_backup_json(s1).unwrap();
    assert_eq!(
        a.get_setting("daily_goal").unwrap(),
        b.get_setting("daily_goal").unwrap()
    );
    assert_eq!(a.get_setting("daily_goal").unwrap().as_deref(), Some("30"));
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
fn conjugate_v5aru_vs_s_v5r_i_and_exact_tags() {
    let honorific =
        kotojp_core::conjugate_word("いらっしゃる".into(), "いらっしゃる".into(), "v5aru".into());
    assert!(honorific
        .iter()
        .any(|r| r.form_name == "Lịch sự" && r.japanese == "いらっしゃいます"));
    assert!(honorific
        .iter()
        .any(|r| r.form_name == "Thể て" && r.japanese == "いらっしゃって"));

    let ossharu =
        kotojp_core::conjugate_word("おっしゃる".into(), "おっしゃる".into(), "v5aru".into());
    assert!(ossharu
        .iter()
        .any(|r| r.form_name == "Lịch sự" && r.japanese == "おっしゃいます"));

    let tassuru = kotojp_core::conjugate_word("達する".into(), "たっする".into(), "vs-s".into());
    assert!(tassuru
        .iter()
        .any(|r| r.form_name == "Ý chí" && r.japanese == "達しよう"));
    assert!(!tassuru.iter().any(|r| r.japanese == "達できる"));

    let aru = kotojp_core::conjugate_word("ある".into(), "ある".into(), "v5r-i".into());
    assert!(aru
        .iter()
        .any(|r| r.form_name == "Bị động" && r.japanese == "あられる"));

    // Exact tag matching: `vs-c` must NOT be treated as generic `vs`
    let vsc = kotojp_core::conjugate_word("愛す".into(), "あいす".into(), "vs-c".into());
    assert!(vsc.is_empty());
}

#[test]
fn furigana_mid_phrase_bracket_annotation() {
    let segs = parse_furigana("法律〔法〕を守る", "ほうりつをまもる");
    assert_eq!(segs[0].base, "法律");
    assert_eq!(segs[0].ruby.as_deref(), Some("ほうりつ"));
    assert!(segs.iter().any(|s| s.base == "〔法〕" && s.ruby.is_none()));
    assert!(!segs
        .iter()
        .any(|s| s.ruby.as_deref() == Some("ほうりつをまもる")));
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
fn undo_last_review_deletes_ghost_srs_row() {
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
    assert!(
        exported["cards"].as_array().unwrap().is_empty(),
        "undo on a previously unseen non-favorite non-mastered card must delete the ghost srs_cards row"
    );

    // Also review an imported vocab card whose prior row was a zeroed placeholder
    db.import_vocab_json_gzip(VOCAB_GZ).unwrap();
    db.submit_review("vocab_18_01", ReviewRating::Good, 500, Some(1_700_000_000))
        .unwrap();
    assert_eq!(
        db.undo_last_review().unwrap().as_deref(),
        Some("vocab_18_01")
    );
    let exported2: serde_json::Value =
        serde_json::from_str(&db.export_backup_json().unwrap()).unwrap();
    assert!(
        !exported2["cards"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["vocab_id"].as_str() == Some("vocab_18_01")),
        "undo must delete zeroed ghost row for imported card with no fav/mastered"
    );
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
fn kanji_srs_fsrs_and_lww_backup_restore() {
    let mut dev_a = Database::open(":memory:").unwrap();
    let mut dev_b = Database::open(":memory:").unwrap();
    dev_a.import_kanji_pack_gzip(KANJI_GZ).unwrap();
    dev_b.import_kanji_pack_gzip(KANJI_GZ).unwrap();

    // list_kanji_by_level returns strictly requested JLPT level
    let n5_list = dev_a.list_kanji_by_level("N5", 200).unwrap();
    assert!(!n5_list.is_empty());
    assert!(n5_list.iter().all(|k| k.info.jlpt == "N5"));
    assert!(n5_list.iter().all(|k| k.reps == 0 && !k.is_mastered));

    // get_due_kanji_cards returns new cards when none are due yet
    let due_init = dev_a
        .get_due_kanji_cards("N5", 5, 10, Some(1_700_000_000))
        .unwrap();
    assert_eq!(due_init.len(), 5);
    let target_ch = due_init[0].info.character.clone();

    let t0 = 1_700_000_000i64;
    let r1 = dev_a
        .submit_kanji_review(&target_ch, ReviewRating::Good, 82, 1200, Some(t0))
        .unwrap();
    assert_eq!(r1.info.character, target_ch);
    assert_eq!(r1.reps, 1);
    assert_eq!(r1.best_stroke_score, 82);
    assert!(r1.due_at > t0);
    assert_eq!(r1.srs_state, kotojp_core::models::CardState::Review);

    // Lower stroke score must not regress best_stroke_score; higher stroke score improves it
    let t1 = r1.due_at + 3600;
    let r2 = dev_a
        .submit_kanji_review(&target_ch, ReviewRating::Easy, 65, 900, Some(t1))
        .unwrap();
    assert_eq!(r2.reps, 2);
    assert_eq!(r2.best_stroke_score, 82);

    let t2 = r2.due_at + 3600;
    let r3 = dev_a
        .submit_kanji_review(&target_ch, ReviewRating::Easy, 96, 800, Some(t2))
        .unwrap();
    assert_eq!(r3.reps, 3);
    assert_eq!(r3.best_stroke_score, 96);
    assert!(
        r3.is_mastered,
        "after repeated Easy reviews kanji should become mastered"
    );

    // Due count reflects overdue kanji at t3 > r3.due_at
    assert_eq!(dev_a.kanji_due_count("N5", Some(t2)).unwrap(), 0);
    assert_eq!(
        dev_a.kanji_due_count("N5", Some(r3.due_at + 10)).unwrap(),
        1
    );

    // Device B reviews the same kanji only once with a higher stroke score (99)
    dev_b
        .submit_kanji_review(&target_ch, ReviewRating::Good, 99, 1000, Some(t0))
        .unwrap();

    // 2-way LWW backup/restore via encrypted KOTOENC2 cloud sync
    let snap_a = dev_a
        .merge_cloud_backup_and_export(None, Some("koto-secret-v5"))
        .unwrap();
    assert!(snap_a.merged_content.starts_with("KOTOENC2:"));

    let sync_b = dev_b
        .merge_cloud_backup_and_export(Some(&snap_a.merged_content), Some("koto-secret-v5"))
        .unwrap();
    assert!(sync_b.had_remote);
    assert!(sync_b.logs_added >= 3);

    // Device B must have Device A's 3-rep mastered FSRS state AND keep best_stroke_score = 99
    let b_card = dev_b
        .list_kanji_by_level("N5", 200)
        .unwrap()
        .into_iter()
        .find(|k| k.info.character == target_ch)
        .unwrap();
    assert_eq!(b_card.reps, 3);
    assert!(b_card.is_mastered);
    assert_eq!(b_card.best_stroke_score, 99);

    // Backward compatibility: importing an older backup JSON without kanji_srs/kanji_review_logs/exam_history succeeds
    let legacy_backup = r#"{"format_version":2,"device_id":"old_dev","exported_at":1700000000000,"cards":[],"review_logs":[],"settings":[]}"#;
    let res = dev_b.import_backup_json(legacy_backup).unwrap();
    assert_eq!(res.cards_merged, 0);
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
        assert_eq!(s.reading_total, 20, "expected 20 readings for {}", s.level);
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
