pub mod lan_sync;
#[cfg(target_os = "macos")]
pub mod platform_macos;
#[cfg(target_os = "windows")]
pub mod platform_win;
#[cfg(target_os = "macos")]
pub mod tts_macos;
#[cfg(target_os = "windows")]
pub mod tts_win;
pub mod updater;

use kotojp_core::KotoJpCore;
use kotojp_core::models::ReviewRating;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const EMBEDDED_VOCAB_GZ: &[u8] = include_bytes!("../../data/vocab_data.json.gz");
pub const EMBEDDED_DICT_GZ: &[u8] = include_bytes!("../../data/dict_core.json.gz");
pub const EMBEDDED_KANJI_GZ: &[u8] = include_bytes!("../../data/kanji_joyo.json.gz");
pub const EMBEDDED_GRAMMAR_GZ: &[u8] = include_bytes!("../../data/grammar_n5_n1.json.gz");

pub fn init_core(data_dir: &Path) -> Result<Arc<KotoJpCore>, String> {
    let db_path = data_dir.join("kotojp.db");
    let core = KotoJpCore::open(db_path.to_string_lossy().to_string())
        .map_err(|e| format!("Không thể mở cơ sở dữ liệu {:?}: {}", db_path, e))?;

    let expected_ver = kotojp_core::vocab_dataset_version();
    let cur_vocab_ver = core
        .get_setting("vocab_dataset_version".into())
        .ok()
        .flatten();
    if core.vocab_count().unwrap_or(0) == 0 || cur_vocab_ver.as_deref() != Some(&expected_ver) {
        core.import_vocab_json_gzip(EMBEDDED_VOCAB_GZ.to_vec())
            .map_err(|e| format!("Không thể nạp dữ liệu từ vựng: {}", e))?;
        core.set_setting("vocab_dataset_version".into(), expected_ver)
            .map_err(|e| format!("Không thể lưu phiên bản dữ liệu: {}", e))?;
    }

    let expected_dict_ver = kotojp_core::dict_pack_version();
    let cur_dict_ver = core.get_setting("dict_pack_version".into()).ok().flatten();
    if core.dict_count().unwrap_or(0) == 0
        || core.kanji_count().unwrap_or(0) == 0
        || cur_dict_ver.as_deref() != Some(&expected_dict_ver)
    {
        core.import_dictionary_pack_gzip(EMBEDDED_DICT_GZ.to_vec())
            .map_err(|e| format!("Không thể nạp từ điển mở rộng: {}", e))?;
        core.import_kanji_pack_gzip(EMBEDDED_KANJI_GZ.to_vec())
            .map_err(|e| format!("Không thể nạp dữ liệu Kanji Jōyō: {}", e))?;
        core.set_setting("dict_pack_version".into(), expected_dict_ver)
            .map_err(|e| format!("Không thể lưu phiên bản từ điển: {}", e))?;
    }

    let expected_grammar_ver = kotojp_core::grammar_pack_version();
    let cur_grammar_ver = core
        .get_setting("grammar_pack_version".into())
        .ok()
        .flatten();
    if core.grammar_count().unwrap_or(0) == 0
        || cur_grammar_ver.as_deref() != Some(&expected_grammar_ver)
    {
        core.import_grammar_pack_gzip(EMBEDDED_GRAMMAR_GZ.to_vec())
            .map_err(|e| format!("Không thể nạp dữ liệu ngữ pháp: {}", e))?;
        core.set_setting("grammar_pack_version".into(), expected_grammar_ver)
            .map_err(|e| format!("Không thể lưu phiên bản ngữ pháp: {}", e))?;
    }

    Ok(Arc::new(core))
}

/// Atomically write `kotojp-auto-backup.kotojp` into the user-selected sync folder.
pub fn write_auto_backup_atomic(dir: &str, content: &str) -> Result<String, String> {
    let trimmed = dir.trim();
    if trimmed.is_empty() {
        return Err("Chưa chọn thư mục tự động sao lưu.".into());
    }
    let dir_path = PathBuf::from(trimmed);
    std::fs::create_dir_all(&dir_path)
        .map_err(|e| format!("Không thể truy cập thư mục sao lưu: {}", e))?;
    let target = dir_path.join("kotojp-auto-backup.kotojp");
    let tmp = dir_path.join(format!(".kotojp-auto-backup.tmp.{}", std::process::id()));
    std::fs::write(&tmp, content.as_bytes())
        .map_err(|e| format!("Không thể ghi tệp sao lưu tạm: {}", e))?;
    std::fs::rename(&tmp, &target).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("Không thể hoàn tất tệp tự động sao lưu: {}", e)
    })?;
    Ok(target.display().to_string())
}

struct TempDirGuard(PathBuf);

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Comprehensive end-to-end self-test executed by `kotojp-desktop.exe --self-test`.
pub fn run_self_test() -> Result<String, String> {
    let mut lines = Vec::new();

    // 1. Verify SQLite core init in temporary dir with 7,115-word N5-N1 dataset
    let test_dir = std::env::temp_dir().join(format!("kotojp_selftest_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&test_dir);
    let _guard = TempDirGuard(test_dir.clone());

    let core = init_core(&test_dir)?;
    let vocab_n = core.vocab_count().map_err(|e| e.to_string())?;
    let lessons_n = core
        .get_lesson_summaries()
        .map_err(|e| e.to_string())?
        .len();
    if vocab_n != 7115 || lessons_n != 237 {
        return Err(format!(
            "Expected 7115 vocab / 237 lessons, got {} / {}",
            vocab_n, lessons_n
        ));
    }
    lines.push(format!(
        "[PASS] SQLite DB seeded: {} N5-N1 vocab across {} lessons",
        vocab_n, lessons_n
    ));

    // 2. Search across Romaji, Katakana, & accent-stripped Vietnamese
    let s1 = core
        .search_vocab("senkyo".into(), -1, 0, 10)
        .map_err(|e| e.to_string())?;
    if s1.is_empty() || s1[0].kanji != "選挙" {
        return Err("Search 'senkyo' failed".into());
    }
    let s2 = core
        .search_vocab("bau cu".into(), -1, 0, 10)
        .map_err(|e| e.to_string())?;
    let s3 = core
        .search_vocab("センキョ".into(), -1, 0, 10)
        .map_err(|e| e.to_string())?;
    if s2.is_empty() || s3.is_empty() {
        return Err("Search 'bau cu' or Katakana failed".into());
    }
    lines.push(format!(
        "[PASS] Search OK ('senkyo' -> {}, 'bau cu' -> {} hits, Katakana OK)",
        s1[0].kanji,
        s2.len()
    ));

    // 3. Furigana parsing
    let ruby = kotojp_core::parse_furigana("食べ物".into(), "たべもの".into());
    if ruby.len() != 3 {
        return Err("Furigana okurigana check failed".into());
    }
    lines.push("[PASS] Furigana okurigana alignment OK".into());

    // 4. FSRS v5 review, Undo & dashboard stats
    let prev = core
        .preview_card_schedule("vocab_18_01".into())
        .map_err(|e| e.to_string())?;
    let card = core
        .submit_review("vocab_18_01".into(), ReviewRating::Good, 1200)
        .map_err(|e| e.to_string())?;
    let stats = core.get_dashboard_stats().map_err(|e| e.to_string())?;
    if card.reps != 1 || stats.reviewed_today < 1 || prev.good_days < 1 {
        return Err("FSRS v5 review check failed".into());
    }
    if !core.can_undo_review() {
        return Err("Undo stack missing after review".into());
    }
    let undone = core.undo_last_review().map_err(|e| e.to_string())?;
    if undone.as_deref() != Some("vocab_18_01")
        || core
            .get_dashboard_stats()
            .map_err(|e| e.to_string())?
            .reviewed_today
            != 0
    {
        return Err("Undo review check failed".into());
    }
    let _ = core
        .submit_quiz_answer("vocab_18_01".into(), true, 900)
        .map_err(|e| e.to_string())?;
    lines.push(format!(
        "[PASS] SRS, Undo & Quiz Progress OK (Good -> {} days)",
        card.scheduled_days
    ));

    // 5. Quiz (4 modes) & Backup/Restore (.kotojp)
    for mode in ["meaning", "reading", "listening", "fill_blank"] {
        let quiz = core
            .generate_quiz(-1, mode.into(), 5)
            .map_err(|e| e.to_string())?;
        if quiz.is_empty() {
            return Err(format!("Quiz mode '{}' returned empty", mode));
        }
    }
    let backup = core.export_backup_json().map_err(|e| e.to_string())?;
    let restore = core.import_backup_json(backup).map_err(|e| e.to_string())?;
    if restore.cards_merged < 7115 {
        return Err("Backup/Restore check failed".into());
    }
    lines.push("[PASS] Quiz (4 modes) & Backup/Restore (.kotojp) OK".into());

    // 6. Extended dictionary (23k), 2,136 Joyo Kanji, Deinflection, Romaji IME, Sync Crypto & Forecast
    let dc = core.dict_count().map_err(|e| e.to_string())?;
    let kc = core.kanji_count().map_err(|e| e.to_string())?;
    if dc < 10_000 || kc != 2136 {
        return Err(format!("Expected >=10k dict / 2136 kanji, got {dc} / {kc}"));
    }
    let dl = core
        .quick_lookup("tabenakatta".into(), 0, 10, 0)
        .map_err(|e| e.to_string())?;
    if !dl.entries.iter().any(|e| e.kanji == "食べる") {
        return Err("Deinflection lookup 'tabenakatta' -> 食べる failed".into());
    }
    if kotojp_core::romaji_to_kana("senkyo".into()) != "せんきょ" {
        return Err("Romaji IME check failed".into());
    }
    let key_b64 = "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY";
    let enc = kotojp_core::encrypt_sync_payload("{\"ok\":true}".into(), key_b64.into())
        .map_err(|e| e.to_string())?;
    let dec = kotojp_core::decrypt_sync_payload(enc, key_b64.into()).map_err(|e| e.to_string())?;
    if dec != "{\"ok\":true}" {
        return Err("AES-256-GCM sync round-trip failed".into());
    }
    if core
        .get_review_forecast(14)
        .map_err(|e| e.to_string())?
        .len()
        != 14
    {
        return Err("14-day SRS forecast check failed".into());
    }
    let gc = core.grammar_count().map_err(|e| e.to_string())?;
    let g_hits = core
        .search_grammar("てから".into(), String::new(), 5)
        .map_err(|e| e.to_string())?;
    let k_mizu = core
        .lookup_kanji_breakdown("水".into())
        .map_err(|e| e.to_string())?;
    if gc < 150 || g_hits.is_empty() || k_mizu.is_empty() || k_mizu[0].stroke_paths.is_empty() {
        return Err(format!(
            "Grammar/KanjiVG check failed: gc={gc}, g_hits={}, mizu_strokes={}",
            g_hits.len(),
            k_mizu.first().map(|k| k.stroke_paths.len()).unwrap_or(0)
        ));
    }
    lines.push(format!(
        "[PASS] Extended Dict ({dc}), Joyo KanjiVG ({kc}), Grammar ({gc}), Deinflection, IME, Sync Crypto & Forecast OK"
    ));

    // 6b. v5 APIs: level-scoped due cards, 142-item Kana chart, grammar quiz, Anki TSV export
    let n5_due = core
        .get_due_cards_by_level("N5".into(), -1, 10, 20)
        .map_err(|e| e.to_string())?;
    if n5_due.is_empty() || !n5_due.iter().all(|c| c.level == "N5") {
        return Err("get_due_cards_by_level(N5) failed".into());
    }
    let kana_all = kotojp_core::list_kana_chart("all".into());
    if kana_all.len() != 142 {
        return Err(format!("Expected 142 Kana items, got {}", kana_all.len()));
    }
    let g_quiz = core
        .generate_grammar_quiz("N5".into(), 5)
        .map_err(|e| e.to_string())?;
    if g_quiz.is_empty() {
        return Err("generate_grammar_quiz(N5) returned empty".into());
    }
    let tsv = core
        .export_anki_tsv("N5".into(), -1)
        .map_err(|e| e.to_string())?;
    if tsv.is_empty() || !tsv.contains('\t') {
        return Err("export_anki_tsv(N5) returned invalid TSV".into());
    }
    lines.push(format!(
        "[PASS] v5 APIs OK (N5 due={}, Kana={}, GrammarQuiz={}, AnkiTSV={} B)",
        n5_due.len(),
        kana_all.len(),
        g_quiz.len(),
        tsv.len()
    ));

    // 7. Verify KotoUiState + High-Contrast Theme WCAG + Unified PNG Icon Asset
    let mut ui = kotojp_ui::KotoUiState::new(core, updater::CURRENT_VERSION.to_string());
    for tab in kotojp_ui::AppTab::ALL {
        ui.active_tab = tab;
    }
    use gpui::AssetSource as _;
    let has_icon = kotojp_ui::KotoAssets
        .load(kotojp_ui::assets::icons::APP_ICON_PNG)
        .ok()
        .flatten()
        .is_some();
    if !has_icon {
        return Err("Missing embedded icons/app-icon.png asset".into());
    }
    let ratio = kotojp_ui::contrast_ratio(
        kotojp_ui::theme::light_hex::TEXT_PRIMARY,
        kotojp_ui::theme::light_hex::SURFACE,
    );
    if ratio < 7.0 {
        return Err(format!("WCAG contrast check failed: {:.2}:1", ratio));
    }
    lines.push(format!(
        "[PASS] GPUI UI State (5 Tabs), Unified Icon PNG & WCAG AAA Contrast ({:.2}:1) OK",
        ratio
    ));

    let backend = if cfg!(target_os = "macos") {
        "Metal"
    } else {
        "Direct3D 11"
    };
    lines.push(format!(
        "VERDICT: SELF-TEST PASS (KotoJP v{}, GPUI 0.3 {} + Rust Core)",
        updater::CURRENT_VERSION,
        backend
    ));
    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_write_auto_backup_atomic_overwrites() {
        let dir = std::env::temp_dir().join(format!("kotojp_autobak_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let dir_str = dir.to_string_lossy().to_string();

        let p1 = write_auto_backup_atomic(&dir_str, "{\"v\":1}").unwrap();
        assert_eq!(std::fs::read_to_string(&p1).unwrap(), "{\"v\":1}");
        let p2 = write_auto_backup_atomic(&dir_str, "{\"v\":2}").unwrap();
        assert_eq!(p1, p2);
        assert_eq!(std::fs::read_to_string(&p2).unwrap(), "{\"v\":2}");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
