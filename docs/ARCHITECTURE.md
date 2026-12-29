# KotoJP Technical Architecture (v4.2.0)

KotoJP follows a **shared-core, native-shell** architecture: all domain logic, persistence, Japanese search normalization, spaced repetition (vocab & grammar FSRS v5), Kana starter data, Dokkai reading comprehension, JLPT mock exams & placement test, interactive KanjiVG stroke grading, Anki TSV export, quiz generation, and encrypted `.kotojp`/`.kotojp.enc` 2-way cloud backup merging live in a single Rust crate (`kotojp-core`), consumed natively across **Windows**, **macOS**, **Android**, and **iOS**.

---

## 1. Core Engine (`kotojp-core/`)

| Module | File | Responsibility |
| :--- | :--- | :--- |
| **Database & Search (WAL R/W Split)** | `src/db/` (`mod.rs`, `vocab.rs`, `dict.rs`, `grammar.rs`, `reading.rs`, `exam.rs`, `srs.rs`, `quiz.rs`, `backup.rs`) | Embedded SQLite (`WAL`, `busy_timeout = 5000`) with a dedicated read-only WAL connection (`SQLITE_OPEN_READ_ONLY \| SQLITE_OPEN_NO_MUTEX`, `query_only = ON`, `:memory:` fallback) so concurrent searches/stats never block on review/sync writes. Bulk pack importers use `BulkImportGuard` (`temp_store = MEMORY`, `synchronous = OFF`, restoring `NORMAL` on drop). Houses 23,000-entry offline dictionary, 2,136 Jōyō Kanji, 450 grammar patterns (`grammar_srs`, `grammar_review_logs`, `blank_prompt_jp`), 50 Dokkai passages (`reading_entries`, `reading_progress`), `custom_vocab` (`lesson = 0`), `user_notes`, `search_history`, 14-day review forecast, maturity stats, `undo_stack`, Streak Freeze shields (`get_daily_plan_status`), `export_anki_tsv`, and `SYNCABLE_SETTINGS` (`streak_freezes`, `cloud_sync_encrypted`, `advanced_srs_expanded`). |
| **JLPT Mock Exam & Placement Test** | `src/db/exam.rs` | Generates `quick` (20 Qs / 900s) and `full` (40 Qs / 2100s) 4-section JLPT mock exams (incl. `choukai`), evaluates with `>=60%` overall + `>=32%` per-section cutoffs, and runs the 10-question Placement Test (`BEGINNER`..`N1`). |
| **Interactive KanjiVG Stroke Grader** | `src/kanji_draw.rs` | Pure-Rust SVG path parser (`M/L/H/V/C/S/Q/T/Z`) on the 109×109 grid, Bezier flattening, 24-point resampling, tap rejection, reversed-stroke detection, zero-panic handling on malformed/NaN inputs, Vietnamese feedback (`evaluate_kanji_stroke`). |
| **Kana Starter Data** | `src/kana.rs` | `list_kana_chart(script)` returning 71 Hiragana, 71 Katakana, or 142 combined `KanaItem` entries with romaji, group name, and Vietnamese mnemonics. |
| **Japanese NLP & Sync Crypto** | `src/romaji.rs`, `src/deinflect.rs`, `src/conjugate.rs`, `src/sync.rs` | Live Hepburn/Kunrei Romaji → Hiragana IME, recursive verb/adjective deinflection (incl. Latin input), 10-form conjugation tables, gzip + AES-256-GCM (`AAD = "kotojp-sync-v1"`) LAN sync encryption, and optional passphrase-protected 2-way cloud backup (`KOTOENC2:` PBKDF2-HMAC-SHA256 600,000 iterations + AES-256-GCM, with `KOTOENC1:` read compatibility). |
| **Spaced Repetition** | `src/fsrs.rs` | FSRS v5 19-weight scheduler (`New`, `Learning`, `Review`, `Relearning`) shared by Vocabulary and Grammar cards, configurable target retention (`85% / 90% / 94%`), fractional `elapsed_days`, interval previews, and `>= 14`-day mastery. |
| **Japanese Text** | `src/japanese.rs` | NFC/NFD Vietnamese & macron diacritic stripping, Romaji normalization, Katakana→Hiragana folding, and okurigana/bracket-aware Furigana ruby segmentation. |
| **Data Models & Errors** | `src/models.rs`, `src/error.rs` | Streamlined UniFFI records/enums and Vietnamese user-friendly `KotoJpError` (zero `unwrap()`/`expect()` in `kotojp-core/src`). |
| **UniFFI Exports** | `src/lib.rs`, `src/bin/uniffi_bindgen.rs` | Generates Kotlin bindings (`uniffi.kotojp_core`) for Android and Swift bindings (`Sources/KotoJPCoreGenerated/`) for iOS, plus single-source-of-truth `third_party_licenses_text()` and `privacy_policy_vi_text()`. |

### Key UniFFI APIs (v4.2.0)
- Top-level functions: `list_kana_chart`, `reading_pack_version`, `evaluate_kanji_stroke`, `third_party_licenses_text`, `privacy_policy_vi_text`
- Methods on `KotoJpCore`:
  - Existing: `get_due_cards_by_level`, `generate_quiz_by_level`, `quick_lookup_with_level`, `toggle_grammar_mastered`, `list_mastered_grammar_ids`, `generate_grammar_quiz`, `export_anki_tsv`
  - Grammar FSRS v5 SRS: `get_due_grammar_cards`, `preview_grammar_schedule`, `submit_grammar_review`, `grammar_due_count`, `generate_grammar_quiz_by_mode` (`"meaning"` | `"fill_blank"`)
  - Reading Dokkai: `import_reading_pack_gzip`, `reading_count`, `list_reading_passages`, `get_reading_passage`, `submit_reading_result`
  - JLPT Mock Exam & Placement: `generate_jlpt_mock_exam`, `evaluate_jlpt_mock_exam`, `generate_placement_test`, `evaluate_placement_test`
  - Daily Plan & 2-Way Cloud Sync: `get_daily_plan_status`, `merge_cloud_backup_and_export`

### Single Source of Truth Datasets (v4.2.0)
- `data/vocab_data.json.gz` (812.0 KB, 831,479 B) — **7,115 JLPT N5–N1 entries across 238 contiguous thematic lessons** (`N3` curated IDs strictly preserved: SHA-256 `f1b8d98fdfbe41e018099d4501537abe95b8482d30f92640948ffa08f68b965a`), 100% open-license `hanvietMap` (10,008 entries: `kanjidic_vn` 7,471, `neko_kanji` 2,373, `hanviet_overrides` 164; zero `hanviet.json`/`vanvuvuong`), Ateji notes cleaned (incl. `饂飩` keeping `うどん`), **96.56% (6,870/7,115)** `fill_blank` quiz eligibility, smart word-type/length distractors.
- `data/dict_core.json.gz` (2,741.7 KB, 2,807,460 B) — **23,000 entries**, `100.0%` Vietnamese meanings (`kotojp-cleanroom`: 14,091, `vocab_data`: 7,230, `meiiie/Tatoeba`: 1,679), **0** duplicate-case glosses (down from 203), **0** EN/CSV/POS leaks, **23,000/23,000 (100.0%)** JP+VI examples (`kotojp-cleanroom`: 11,050, `vocab_data`: 7,426, `meiiie/Tatoeba`: 4,168, `grammar_n5_n1`: 204, `reading_n5_n1`: 152), **18,068** Kanjium pitch accents, **452** Gairaigo origins. Strict open-license mode is the **default** in `scripts/build-dictionary-pack.py` (with SHA-256 + `entryCount` `*.provenance.json` sidecar enforcement and zero ambiguous-license sources).
- `data/kanji_joyo.json.gz` (927.8 KB, 950,019 B) — **2,136 Jōyō Kanji**, `100.0%` Vietnamese meanings (`orme-jp`: 2,136), `100.0%` normalized uppercase NFC Hán Việt (`neko_kanji`: 1,903, `hanviet_overrides`: 164, `kanjidic_vn`: 69), **2,136/2,136** KanjiVG stroke diagrams.
- `data/cleanroom_vi_overrides.json.gz` (1,070.9 KB, 1,096,599 B) — Build-time MIT clean-room overlay (`14,176` entries: `14,091` `meaningVi`, `14,176` `exampleJp+Vi` with `11,050` merged into `dict_core.json.gz`). **Excluded from Android APK/AAB runtime assets** (`CopyRawGzipAssetsTask` includes only the 5 runtime packs).
- `data/grammar_n5_n1.json.gz` (69.9 KB, 71,568 B) — **450 Vietnamese JLPT N5–N1 grammar patterns** (`N5: 80, N4: 85, N3: 105, N2: 100, N1: 80`), `blankPromptJp` on **395/450 (87.8%)**; all 150 legacy IDs preserved byte-for-byte.
- `data/reading_n5_n1.json.gz` (41.9 KB, 42,882 B) — **50 original Dokkai reading passages** (10/level N5–N1) and **112 MCQ comprehension questions** with inline furigana, Vietnamese translations, key vocab, and explanations.
- Combined vocab + dict + kanji: **4.38 MB**. Audited for **0** NFD strings, **0** mojibake `?`, **0** Katakana `Động từ` bugs.
- Exported version constants in `kotojp-core/src/lib.rs`:
  - `VOCAB_DATASET_VERSION = "2026-12-29-v4.3.0-n5-n1-clean-gz"`
  - `DICT_PACK_VERSION = "2026-12-29-cleanroom-vi-23k-kvg-v43"`
  - `GRAMMAR_PACK_VERSION = "2026-12-27-grammar-vi-450-v42"`
  - `READING_PACK_VERSION = "2026-12-27-reading-vi-50-v42"`

---

## 2. Shared Rust UI & Cross-Platform Desktop (`kotojp-ui/` + `apppc-rs/`)

- **UI Framework:** Pure Rust **GPUI 0.3** (`gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, `gpui-component = "1.0.0"`) rendered via **Direct3D 11** on Windows and **Metal** on macOS.
- **Platform Bridge (`kotojp-ui/src/platform.rs`):** Defaulted hooks for `open_tts_settings`, `set_online_tts_fallback`, `pick_auto_backup_dir`, `sync_auto_backup_dir` (2-way cloud merge + optional passphrase), `prefetch_audio_pack`, `tts_cache_stats`, `clear_tts_cache`, `export_diagnostic_log_dialog`, `is_macos`, and `export_tsv_dialog`.
- **Windows Host (`platform_win.rs`, `tts_win.rs`, `diagnostics.rs`):**
  - Portable `KotoJP-windows-x64.zip` (`kotojp_data/` beside exe), Inno Setup installer (`packaging/windows/KotoJP.iss`), and Winget manifests (`packaging/winget/`).
  - In-process **`rodio`** MP3 decoder/playback worker (no PowerShell WPF spawning, headless CI safe), Windows OneCore Japanese voice priority before legacy `SPCAT_VOICES`, 1-click `ms-settings:speech` shortcut, opt-in cached online fallback (**100 MB** offline cache cap with pre-cache progress & clear button), and local rotating diagnostic log exporter (max 256 KB, zero telemetry).
- **macOS Host (`platform_macos.rs`, `tts_macos.rs`, `updater/apply.rs`):**
  - Packaged as `KotoJP.app` / `KotoJP-macos.dmg` via `scripts/package-macos-dmg.sh` (generates `AppIcon.icns`, writes `Info.plist` with `NSLocalNetworkUsageDescription`, optional `codesign` + `notarytool` + `stapler`).
  - Native macOS `say` TTS worker (prefers `Kyoko`/`Otoya`/`Eddy`), real `libc::statvfs` disk-space check in updater apply, and `~/Library/Application Support/KotoJP` data directory.
- **Shared LAN Sync & Auto-Updater (`lan_sync.rs`, `updater/`):**
  - Ephemeral Tokio **TLS** (`rcgen` + `tokio-rustls`, SHA-256 fingerprint pinned in QR, `OsRng` keys/PIN, 3-min timeout) + AES-256-GCM 2-way merge across all 4 OSes.
  - Ed25519 manifest updater parsing `windows`, `android`, and optional `windows_installer` / `macos_dmg` / `ios_ipa` fields.

---

## 3. Android Client (`appandroid-kt/`)

- **UI:** Kotlin 2.x + Jetpack Compose + Material 3 (`vn.kotojp.app`), 1:1 Zen-Clean 5-tab layout + **Placement Test**, **3-step Daily Checklist**, **Streak Freeze**, **Grammar FSRS v5 SRS**, **Đọc hiểu (Dokkai)**, **Thi thử JLPT**, **Interactive KanjiVG drawing**, **Bảng chữ cái**, and in-app Licenses & Privacy Policy.
- **Build Flavors (`play` vs `sideload`):**
  - `play` flavor builds `app-play-release.aab` for Google Play with **zero** `REQUEST_INSTALL_PACKAGES` permission (enforced automatically by CI & Release workflows).
  - `sideload` flavor builds `app-sideload-release.apk` (`dist/KotoJP-android.apk`) with in-app Ed25519-verified APK self-updater.
- **Data & Native Bridge:** Shared `KotoCoreInitializer`, `libkotojp_core.so` (`arm64-v8a`, `x86_64`) via UniFFI Kotlin bindings (`uniffi/kotojp_core/kotojp_core.kt`).
- **Platform Features:** `QuickLookupActivity` (`ACTION_PROCESS_TEXT` **"Tra KotoJP"**), CameraX + ZXing QR scanner (`LanSyncClient.kt`), Glance Home Widget (`KotoJpWidget.kt`), custom-time daily `SrsReminderWorker`, SAF 2-way Cloud folder sync (`OpenDocumentTree`, optional `.kotojp.enc`), SAF Anki `.tsv` export (`CreateDocument`), and Play Store `fastlane/metadata/`.

---

## 4. iOS Client (`appios-swift/`)

- **Project & Core Bridge:** XcodeGen (`project.yml`) bundling `vocab_data`, `dict_core`, `kanji_joyo`, `grammar_n5_n1`, and `reading_n5_n1` `.json.gz` packs, linking `KotoJPCore.xcframework` built by `scripts/build-xcframework.sh` (`aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-apple-ios`) with UniFFI Swift bindings (`Sources/KotoJPCoreGenerated/`).
- **UI & Extensions:** Native Swift 5.9+ / SwiftUI (`iOS 16+`, bundle ID `vn.kotojp.app`) with 1:1 parity across all 5 tabs: Placement Test 2 phút, 3-step Daily Checklist, Streak Freeze, Interactive KanjiVG drawing (`Xem nét` | `Tập viết`), Grammar 450 + FSRS v5 SRS + `fill_blank` quiz, Dokkai Reading (50 passages), JLPT Mock Exam (`choukai` AVSpeech, `0.75x / 1.0x`, replay, hide-text), collapsible Advanced SRS Settings, and in-app CC-BY-SA Licenses & Privacy Policy sheet.
- **Platform Services:** `AVSpeechSynthesizer` (`ja-JP` with configurable rate), `CloudFolderSyncManager` (security-scoped iCloud Drive / Files bookmark + atomic `NSFileCoordinator` 2-way sync for `.kotojp` / `.kotojp.enc`), `URLSession` TLS-pinned QR LAN sync (`SecTrustCopyCertificateChain` + `CryptoKit.SHA256`), `AVCaptureSession` QR scanner, `UNCalendarNotificationTrigger` daily reminders, SwiftUI `FileDocument` backup & Anki `.tsv` export, `KotoJPWidget` (WidgetKit App Group snapshot), and `KotoJPTests` (XCTest).

---

## 5. Signed Auto-Update Architecture (`release.config.json`)

- **Manifest Schema:** Backward-compatible `schema_version: 1` supporting required/existing `windows` and `android` entries plus optional `windows_installer`, `macos_dmg`, and `ios_ipa` entries generated by `scripts/sign-release-manifest.py`.
- **Publishing:** `.github/workflows/release.yml` validates version sync (`scripts/bump-version.py --check`), builds all 4 OS targets in parallel, signs `manifest.json` + `SHA256SUMS.txt` with Ed25519, updates the `updater-metadata` branch, and publishes the GitHub Release (keeping `.aab` and unsigned `.ipa` as workflow artifacts).
