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
