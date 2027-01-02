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
        "2027-01-02-reading-vi-120-v46"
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
fn test_import_anki_tsv_round_trip_and_dedup() {
    let db = Database::open(":memory:").unwrap();
    let tsv = "Kanji\tHiragana\tRomaji\tHanViet\tMeaningVi\tExampleJp\tExampleVi\tTags\n\
               新幹線\tしんかんせん\tshinkansen\tTÂN CÁN TUYẾN\ttàu cao tốc\t新幹線で行く。\tĐi bằng tàu cao tốc.\tKotoJP JLPT_N3\n\
               新幹線\tしんかんせん\tshinkansen\tTÂN CÁN TUYẾN\ttàu cao tốc\t新幹線で行く。\tĐi bằng tàu cao tốc.\tKotoJP JLPT_N3\n\
               猫\tねこ\tneko\tMIÊU\tcon mèo\t猫が好き。\tTôi thích mèo.\tKotoJP JLPT_N5\n";
    let res = db.import_anki_tsv(tsv).unwrap();
    assert_eq!(res.cards_merged, 3);
    assert_eq!(res.cards_updated, 2);
    let custom = db.get_custom_vocab_cards(10).unwrap();
    assert_eq!(custom.len(), 2);

    // Re-importing same TSV skips duplicates.
    let res2 = db.import_anki_tsv(tsv).unwrap();
    assert_eq!(res2.cards_updated, 0);
}
