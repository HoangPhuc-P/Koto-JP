pub mod diagnostics;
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
use kotojp_core::models::{CloudSyncOutcome, ReviewRating};
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const EMBEDDED_VOCAB_GZ: &[u8] = include_bytes!("../../data/vocab_data.json.gz");
pub const EMBEDDED_DICT_GZ: &[u8] = include_bytes!("../../data/dict_core.json.gz");
pub const EMBEDDED_KANJI_GZ: &[u8] = include_bytes!("../../data/kanji_joyo.json.gz");
pub const EMBEDDED_GRAMMAR_GZ: &[u8] = include_bytes!("../../data/grammar_n5_n1.json.gz");
pub const EMBEDDED_READING_GZ: &[u8] = include_bytes!("../../data/reading_n5_n1.json.gz");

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

    let expected_reading_ver = kotojp_core::reading_pack_version();
    let cur_reading_ver = core
        .get_setting("reading_pack_version".into())
        .ok()
        .flatten();
    if core.reading_count().unwrap_or(0) == 0
        || cur_reading_ver.as_deref() != Some(&expected_reading_ver)
    {
        core.import_reading_pack_gzip(EMBEDDED_READING_GZ.to_vec())
            .map_err(|e| format!("Không thể nạp dữ liệu đọc hiểu Dokkai: {}", e))?;
        core.set_setting("reading_pack_version".into(), expected_reading_ver)
            .map_err(|e| format!("Không thể lưu phiên bản đọc hiểu: {}", e))?;
    }

    Ok(Arc::new(core))
}

fn write_named_backup_atomic(dir: &str, filename: &str, content: &str) -> Result<String, String> {
    static TMP_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let trimmed = dir.trim();
    if trimmed.is_empty() {
        return Err("Chưa chọn thư mục tự động sao lưu.".into());
    }
    let dir_path = PathBuf::from(trimmed);
    std::fs::create_dir_all(&dir_path)
        .map_err(|e| format!("Không thể truy cập thư mục sao lưu: {}", e))?;
    let target = dir_path.join(filename);
    let seq = TMP_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let tmp = dir_path.join(format!(".{filename}.tmp.{}.{seq}", std::process::id()));
    std::fs::write(&tmp, content.as_bytes())
        .map_err(|e| format!("Không thể ghi tệp sao lưu tạm: {}", e))?;
    std::fs::rename(&tmp, &target).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!("Không thể hoàn tất tệp tự động sao lưu: {}", e)
    })?;
    Ok(target.display().to_string())
}

/// Atomically write `kotojp-auto-backup.kotojp` into the user-selected sync folder.
pub fn write_auto_backup_atomic(dir: &str, content: &str) -> Result<String, String> {
    write_named_backup_atomic(dir, "kotojp-auto-backup.kotojp", content)
}

pub const MAX_BACKUP_FILE_BYTES: u64 = 32 * 1024 * 1024;
const MAGIC_PREFIX_READ_BYTES: usize = 16;

/// Read a UTF-8 file while strictly enforcing a byte cap to prevent unbounded allocations.
pub fn read_file_bounded_utf8(path: &Path, max_bytes: u64) -> Result<String, String> {
    use std::io::Read as _;

    let file = std::fs::File::open(path).map_err(|e| format!("Không thể mở tệp: {e}"))?;
    let meta_len = file.metadata().map(|m| m.len()).unwrap_or(0);
    if meta_len > max_bytes {
        return Err(format!(
            "Tệp vượt quá giới hạn dung lượng an toàn ({} MB).",
            max_bytes / (1024 * 1024)
        ));
    }
    let mut buf = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|e| format!("Không thể đọc tệp: {e}"))?;
    if buf.len() as u64 > max_bytes {
        return Err(format!(
            "Tệp vượt quá giới hạn dung lượng an toàn ({} MB).",
            max_bytes / (1024 * 1024)
        ));
    }
    String::from_utf8(buf).map_err(|_| "Tệp không phải định dạng UTF-8 hợp lệ.".to_string())
}

/// Inspect ONLY the first 16 bytes of a file to detect `KOTOENC1:` or `KOTOENC2:` magic prefixes.
pub fn has_encrypted_backup_prefix(path: &Path) -> bool {
    use std::io::Read as _;

    let Ok(mut file) = std::fs::File::open(path) else {
        return false;
    };
    let mut head = [0u8; MAGIC_PREFIX_READ_BYTES];
    let Ok(n) = file.read(&mut head) else {
        return false;
    };
    let trimmed = head[..n].trim_ascii_start();
    trimmed.starts_with(b"KOTOENC1:") || trimmed.starts_with(b"KOTOENC2:")
}

/// Check whether an existing backup file in `dir` is encrypted (`kotojp-auto-backup.kotojp.enc`
/// or contents starting with `KOTOENC1:` / `KOTOENC2:`).
pub fn is_auto_backup_folder_encrypted(dir: &str) -> bool {
    let dir_path = PathBuf::from(dir.trim());
    if dir_path.join("kotojp-auto-backup.kotojp.enc").is_file() {
        return true;
    }
    let plain = dir_path.join("kotojp-auto-backup.kotojp");
    plain.is_file() && has_encrypted_backup_prefix(&plain)
}

/// True 2-way Cloud folder merge: reads existing remote `.enc` or `.kotojp` file if present,
/// merges via LWW in `KotoJpCore`, and atomically writes the merged snapshot back without ever
/// silently clobbering remote progress.
pub fn sync_auto_backup_folder(
    dir: &str,
    core: &KotoJpCore,
    passphrase: Option<&str>,
) -> Result<CloudSyncOutcome, String> {
    let trimmed = dir.trim();
    if trimmed.is_empty() {
        return Err("Chưa chọn thư mục tự động sao lưu.".into());
    }
    let dir_path = PathBuf::from(trimmed);
    std::fs::create_dir_all(&dir_path)
        .map_err(|e| format!("Không thể truy cập thư mục sao lưu: {}", e))?;

    let enc_path = dir_path.join("kotojp-auto-backup.kotojp.enc");
    let plain_path = dir_path.join("kotojp-auto-backup.kotojp");
    let existing_content = if enc_path.is_file() {
        Some(
            read_file_bounded_utf8(&enc_path, MAX_BACKUP_FILE_BYTES)
                .map_err(|e| format!("Không thể đọc tệp đồng bộ mã hóa: {e}"))?,
        )
    } else if plain_path.is_file() {
        Some(
            read_file_bounded_utf8(&plain_path, MAX_BACKUP_FILE_BYTES)
                .map_err(|e| format!("Không thể đọc tệp đồng bộ hiện có: {e}"))?,
        )
    } else {
        None
    };

    let clean_pass = passphrase.map(str::trim).filter(|s| !s.is_empty());
    let outcome = core
        .merge_cloud_backup_and_export(existing_content, clean_pass.map(|s| s.to_string()))
        .map_err(|e| e.to_string())?;

    let target_name = if clean_pass.is_some() {
        "kotojp-auto-backup.kotojp.enc"
    } else {
        "kotojp-auto-backup.kotojp"
    };
    write_named_backup_atomic(trimmed, target_name, &outcome.merged_content)?;
    if clean_pass.is_some()
        && plain_path.is_file()
        && let Err(err) = std::fs::remove_file(&plain_path)
    {
        diagnostics::log_event(
            "sync",
            &format!(
                "warning: failed to remove plaintext backup after encryption migration: {err}"
            ),
        );
    }
    diagnostics::log_event(
        "sync",
        &format!(
            "cloud sync ok: had_remote={}, cards_updated={}, logs_added={}, grammar_merged={}, reading_merged={}, encrypted={}",
            outcome.had_remote,
            outcome.cards_updated,
            outcome.logs_added,
            outcome.grammar_merged,
            outcome.reading_merged,
            clean_pass.is_some()
        ),
    );
    Ok(outcome)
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
    if vocab_n != 7115 || lessons_n != 238 {
        return Err(format!(
            "Expected 7115 vocab / 238 lessons, got {} / {}",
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
    let rc = core.reading_count().map_err(|e| e.to_string())?;
    let g_hits = core
        .search_grammar("てから".into(), String::new(), 5)
        .map_err(|e| e.to_string())?;
    let k_mizu = core
        .lookup_kanji_breakdown("水".into())
        .map_err(|e| e.to_string())?;
    if gc < 450
        || rc < 50
        || g_hits.is_empty()
        || k_mizu.is_empty()
        || k_mizu[0].stroke_paths.is_empty()
    {
        return Err(format!(
            "Grammar/Reading/KanjiVG check failed: gc={gc}, rc={rc}, g_hits={}, mizu_strokes={}",
            g_hits.len(),
            k_mizu.first().map(|k| k.stroke_paths.len()).unwrap_or(0)
        ));
    }
    lines.push(format!(
        "[PASS] Extended Dict ({dc}), Joyo KanjiVG ({kc}), Grammar ({gc}), Reading ({rc}), Deinflection, IME, Sync Crypto & Forecast OK"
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

    #[test]
    fn test_kotoenc_magic_prefix_and_bounded_read() {
        let dir = std::env::temp_dir().join(format!("kotojp_magic_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let enc1 = dir.join("enc1.kotojp");
        std::fs::write(&enc1, b"KOTOENC1:payloaddata").unwrap();
        assert!(has_encrypted_backup_prefix(&enc1));

        let enc2 = dir.join("enc2.kotojp");
        std::fs::write(&enc2, b"  KOTOENC2:payloaddata").unwrap();
        assert!(has_encrypted_backup_prefix(&enc2));

        // Magic beyond the first 16 bytes must NOT be treated as prefix or cause full read.
        let late = dir.join("late.kotojp");
        let mut late_bytes = vec![b' '; 20];
        late_bytes.extend_from_slice(b"KOTOENC2:payload");
        std::fs::write(&late, &late_bytes).unwrap();
        assert!(!has_encrypted_backup_prefix(&late));

        let plain = dir.join("plain.kotojp");
        std::fs::write(&plain, b"{\"cards\":[]}").unwrap();
        assert!(!has_encrypted_backup_prefix(&plain));

        // Bounded read rejects files larger than max_bytes.
        let big = dir.join("big.kotojp");
        std::fs::write(&big, vec![b'a'; 128]).unwrap();
        assert!(read_file_bounded_utf8(&big, 64).is_err());
        assert_eq!(read_file_bounded_utf8(&big, 128).unwrap().len(), 128);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_two_way_cloud_folder_merge_retains_both_devices() {
        let base = std::env::temp_dir().join(format!("kotojp_cloud2way_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let dir_a = base.join("dev_a");
        let dir_b = base.join("dev_b");
        let cloud_dir = base.join("cloud");
        std::fs::create_dir_all(&dir_a).unwrap();
        std::fs::create_dir_all(&dir_b).unwrap();
        std::fs::create_dir_all(&cloud_dir).unwrap();
        let cloud_str = cloud_dir.to_string_lossy().to_string();

        let core_a = init_core(&dir_a).unwrap();
        let core_b = init_core(&dir_b).unwrap();

        // Device A reviews vocab card & adds note + reviews grammar
        let _ = core_a
            .submit_review("vocab_18_01".into(), ReviewRating::Good, 1000)
            .unwrap();
        core_a
            .set_user_note("vocab_18_01".into(), "Ghi chú từ máy A".into())
            .unwrap();
        let g_cards = core_a.get_due_grammar_cards("N5".into(), 5, 5).unwrap();
        let g_id = g_cards[0].entry.id.clone();
        let _ = core_a
            .submit_grammar_review(g_id.clone(), ReviewRating::Easy, 800)
            .unwrap();

        // Device B reviews a different vocab card & adds a different note
        let _ = core_b
            .submit_review("vocab_18_02".into(), ReviewRating::Good, 1200)
            .unwrap();
        core_b
            .set_user_note("vocab_18_02".into(), "Ghi chú từ máy B".into())
            .unwrap();

        // Sync A -> cloud, then B -> cloud, then A -> cloud
        let out_a1 = sync_auto_backup_folder(&cloud_str, &core_a, None).unwrap();
        assert!(!out_a1.had_remote);
        assert!(cloud_dir.join("kotojp-auto-backup.kotojp").is_file());

        let out_b = sync_auto_backup_folder(&cloud_str, &core_b, None).unwrap();
        assert!(out_b.had_remote);
        assert_eq!(
            core_b.get_user_note("vocab_18_01".into()).unwrap(),
            "Ghi chú từ máy A"
        );
        assert_eq!(
            core_b.get_user_note("vocab_18_02".into()).unwrap(),
            "Ghi chú từ máy B"
        );
        assert!(core_b.grammar_due_count("N5".into()).unwrap() < 80);

        let out_a2 = sync_auto_backup_folder(&cloud_str, &core_a, None).unwrap();
        assert!(out_a2.had_remote);
        assert_eq!(
            core_a.get_user_note("vocab_18_01".into()).unwrap(),
            "Ghi chú từ máy A"
        );
        assert_eq!(
            core_a.get_user_note("vocab_18_02".into()).unwrap(),
            "Ghi chú từ máy B"
        );
        let card_a2 = core_a
            .get_vocab_by_id("vocab_18_02".into())
            .unwrap()
            .unwrap();
        assert!(card_a2.reps >= 1);

        // Encrypted sync round-trip writes .kotojp.enc
        let enc_dir = base.join("cloud_enc");
        let enc_str = enc_dir.to_string_lossy().to_string();
        let _ = sync_auto_backup_folder(&enc_str, &core_a, Some("matkhau123")).unwrap();
        assert!(enc_dir.join("kotojp-auto-backup.kotojp.enc").is_file());
        assert!(is_auto_backup_folder_encrypted(&enc_str));
        assert!(sync_auto_backup_folder(&enc_str, &core_b, None).is_err());
        assert!(sync_auto_backup_folder(&enc_str, &core_b, Some("matkhau123")).is_ok());

        let _ = std::fs::remove_dir_all(&base);
    }
}
