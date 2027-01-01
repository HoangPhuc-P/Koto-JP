# KotoJP Technical Architecture (v4.4.0)

KotoJP follows a **shared-core, native-shell** architecture (100% Free Open-Source, GitHub-First): all domain logic, persistence, Japanese search normalization, spaced repetition (**vocab, grammar & kanji FSRS v5**), Kana starter data, Dokkai reading comprehension, JLPT mock exams (`exam_history`) & placement test, interactive KanjiVG stroke grading, Anki TSV export, quiz generation, and encrypted `.kotojp`/`.kotojp.enc` 2-way cloud backup merging live in a single Rust crate (`kotojp-core`), consumed natively across **Windows**, **macOS**, **Android**, and **iOS**.

---

## 1. Core Engine (`kotojp-core/`)

| Module | File | Responsibility |
| :--- | :--- | :--- |
| **Database & Search (WAL R/W Split)** | `src/db/` (`mod.rs`, `vocab.rs`, `dict.rs`, `grammar.rs`, `reading.rs`, `kanji_srs.rs`, `exam.rs`, `srs.rs`, `quiz.rs`, `backup/{mod,codec,merge}.rs`) | Embedded SQLite (`WAL`, `busy_timeout = 5000`, `rusqlite 0.44.0` / `libsqlite3-sys 0.41.0`) with a dedicated read-only WAL connection (`SQLITE_OPEN_READ_ONLY \| SQLITE_OPEN_NO_MUTEX`, `query_only = ON`, `:memory:` fallback). Bulk pack importers use `BulkImportGuard` (`temp_store = MEMORY`, `synchronous = OFF`, restoring `NORMAL` on drop). Houses 23,000-entry offline dictionary, 2,136 JLPT-tagged Jōyō Kanji (**`kanji_srs`**, **`kanji_review_logs`**), 450 grammar patterns (`grammar_srs`, `grammar_review_logs`, 450/450 `blank_prompt_jp`), 50 Dokkai passages (`reading_entries`, `reading_progress`), **`exam_history`**, `custom_vocab` (`lesson = 0`), `user_notes`, `search_history`, 14-day review forecast, maturity stats, `undo_stack`, Streak Freeze shields, `export_anki_tsv`, and `SYNCABLE_SETTINGS`. |
| **Modular Backup & LWW Sync** | `src/db/backup/{mod.rs, codec.rs, merge.rs}` | `mod.rs`: wire schemas (`BackupPayload`, `BackupKanjiSrs`, `BackupKanjiReviewLog`, `BackupExamHistory`, etc.) & `merge_cloud_backup_and_export`. `codec.rs`: `KOTOENC2:` (PBKDF2-HMAC-SHA256 600k + AES-256-GCM) / `KOTOENC1:` / gzip envelope codec & validation. `merge.rs`: SQLite LWW 2-way merge across all tables incl. `kanji_srs`, `kanji_review_logs`, and `exam_history` (backward compatible via `#[serde(default)]`). |
| **Kanji FSRS v5** | `src/db/kanji_srs.rs` | `kanji_due_count`, `get_due_kanji_cards`, `list_kanji_by_level`, `submit_kanji_review` (FSRS v5 scheduling, `best_stroke_score` high-water mark, review logging fed into daily streak/heatmap/retention stats). |
| **JLPT Mock Exam & Placement Test** | `src/db/exam.rs` | Strict per-level pools for `quick` (20 Qs / 900s) and `full` (40 Qs / 2100s) 4-section JLPT mock exams across N5–N1, transparent **`"Nghe hiểu · TTS (聴解)"`** section label, full-sentence `example_jp` priority, automatic persistence to **`exam_history`** (`record_exam_history`, `grade_jlpt_mock_exam`, `get_exam_history`), and 10-question Placement Test (`BEGINNER`..`N1`). |
| **Interactive KanjiVG Stroke Grader** | `src/kanji_draw.rs` | Pure-Rust SVG path parser (`M/L/H/V/C/S/Q/T/Z`) on the 109×109 grid, Bezier flattening, 24-point resampling, tap rejection, reversed-stroke detection, zero-panic handling, Vietnamese feedback (`evaluate_kanji_stroke`). |
| **Kana Starter Data** | `src/kana.rs` | `list_kana_chart(script)` returning 71 Hiragana, 71 Katakana, or 142 combined `KanaItem` entries with romaji, group name, and Vietnamese mnemonics. |
| **Japanese NLP & Sync Crypto** | `src/romaji.rs`, `src/deinflect.rs`, `src/conjugate.rs`, `src/sync.rs` | Live Hepburn/Kunrei Romaji → Hiragana IME, recursive verb/adjective deinflection, 10-form conjugation tables, gzip + AES-256-GCM (`AAD = "kotojp-sync-v1"`) LAN sync encryption. |
| **Spaced Repetition** | `src/fsrs.rs` | FSRS v5 19-weight scheduler (`New`, `Learning`, `Review`, `Relearning`) shared by **Vocabulary, Grammar, and Kanji** cards, configurable target retention (`85% / 90% / 94%`), fractional `elapsed_days`, interval previews, and `>= 14`-day mastery. |
| **Japanese Text** | `src/japanese.rs` | NFC/NFD Vietnamese & macron diacritic stripping, Romaji normalization, Katakana→Hiragana folding, and okurigana/bracket-aware Furigana ruby segmentation. |
| **Data Models & Errors** | `src/models.rs`, `src/error.rs` | Streamlined UniFFI records/enums (`DailyPlanStatus` incl. `kanji_due`/`kanji_reviewed_today`, `KanjiCardEntry`, `ExamHistoryRecord`, `LevelProgressSummary`) and Vietnamese user-friendly `KotoJpError`. |
| **UniFFI Exports** | `src/lib.rs`, `src/bin/uniffi_bindgen.rs` | Generates Kotlin bindings (`uniffi.kotojp_core`) and Swift bindings (`Sources/KotoJPCoreGenerated/`), plus single-source-of-truth `third_party_licenses_text()` (`MIT` code / `CC-BY-SA 4.0` data / `LICENSES/`) and `privacy_policy_vi_text()` (local TTS & VOICEVOX `127.0.0.1` only). |

### Key UniFFI APIs Added / Updated in v4.4.0
- Updated struct: `DailyPlanStatus` (+`kanji_due`, `kanji_reviewed_today`)
- New structs: `KanjiCardEntry`, `ExamHistoryRecord`, `LevelProgressSummary`
- New methods on `KotoJpCore`:
  - `get_level_progress_summary(jlpt_level)` & `get_all_level_progress()` (N5–N1, 5 pillars: vocab, kanji, grammar, reading, best mock score)
  - `get_daily_plan_status_for_level(jlpt_level)` (wrapper `get_daily_plan_status()` preserved)
  - `get_due_kanji_cards(jlpt_level, new_limit, total_limit)`, `list_kanji_by_level(jlpt_level, limit)`, `submit_kanji_review(kanji_char, rating, stroke_score, duration_ms)`
  - `grade_jlpt_mock_exam(level, preset, questions, selected_indices)` & `get_exam_history(jlpt_level, limit)` (`evaluate_jlpt_mock_exam` preserved & also persists to `exam_history`)

### Single Source of Truth Datasets (v4.4.0 — `CC-BY-SA 4.0`)
- `data/vocab_data.json.gz` (**770.9 KB**, 789,354 B, sha256 `d1a1ded8f171...`) — **7,115 JLPT N5–N1 entries across 238 bilingual `JP (VI)` lessons** (`N5: 666/27`, `N4: 601/23`, `N3: 807/20`, `N2: 1,737/61`, `N1: 3,304/107`), **7,115/7,115 (100%) `exampleRomaji`**, pure-Vietnamese unified `note` (`Hán Việt:` / `Trọng âm`, **0 `EN:`**, **0 `HV:`**, 119 boilerplate N3 notes rewritten clean-room, 6 upstream Tatoeba translations fixed, **0 placeholders**), open-license `hanvietMap` (10,008 entries).
- `data/dict_core.json.gz` (**2,715.8 KB**, 2,781,015 B, sha256 `7362717d442d...`) — **23,000 entries**, `100.0%` Vietnamese meanings (`kotojp-cleanroom`: 14,091, `vocab_data`: 7,230, `meiiie/Tatoeba`: 1,679), `100.0%` JP+VI examples (`kotojp-cleanroom`: 14,176, `vocab_data`: 7,118, `meiiie/Tatoeba`: 1,705, `grammar_n5_n1`: 1), **0 placeholders**, **18,068** Kanjium pitch accents, **452** Gairaigo origins.
- `data/kanji_joyo.json.gz` (**927.3 KB**, 949,525 B, sha256 `83364736981f...`) — **2,136 Jōyō Kanji**, `100.0%` `orme-jp` `meaningVi`, `100.0%` MIT Hán Việt (`neko_kanji`: 1,903, `hanviet_overrides`: 164, `kanjidic_vn`: 69), **2,136/2,136** KanjiVG stroke diagrams, **2,136/2,136** valid JLPT tags (`N5`: 79, `N4`: 166, `N3`: 367, `N2`: 367, `N1`: 1,157).
- `data/cleanroom_vi_overrides.json.gz` (**1,070.9 KB**, 1,096,599 B) — Build-time `kotojp-cleanroom` overlay (`14,176` entries; excluded from Android APK runtime assets).
- `data/grammar_n5_n1.json.gz` (**70.3 KB**, 72,036 B) — **450 Vietnamese JLPT N5–N1 grammar patterns** (`N5: 80, N4: 85, N3: 105, N2: 100, N1: 80`), **450/450 (100.0%) `blankPromptJp`**.
- `data/reading_n5_n1.json.gz` (**41.9 KB**, 42,882 B) — **50 original Dokkai reading passages** (10/level N5–N1) and **112 MCQ comprehension questions**.
- Combined `vocab_data` + `dict_core` + `kanji_joyo`: **4.31 MB** (`4,519,894 B`). Strict open-license verification + `*.provenance.json` SHA-256 sidecars enforced on all builds.
- Note: Dataset license texts (`CC-BY-SA-4.0.txt`, `OFL-1.1.txt`, `Apache-2.0.txt`, `MPL-2.0.txt`, `BSD-3-Clause.txt`) live under `LICENSES/` and are bundled into release packages.

---

## 2. Shared Rust UI & Cross-Platform Desktop (`kotojp-ui/` + `apppc-rs/`)

- **UI Framework:** Pure Rust **GPUI 0.3** (`gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, `gpui-component = "1.0.0"`) rendered via **Direct3D 11** on Windows and **Metal** on macOS.
- **Modularized Screens & State (`kotojp-ui/src/`):**
  - `screens/courses/` split into `{mod, vocab, kanji, grammar, reading, kana}.rs` (with interactive `kanji.rs` stroke-order + drawing grader + 4-button FSRS review).
  - `state/kanji.rs`, `screens/home.rs` (level-scoped target progress card + quick `N5..N1` switcher + scoped daily plan), `screens/practice/mock_exam.rs` (`"Nghe hiểu · TTS (聴解)"`, `grade_jlpt_mock_exam`), and `screens/stats.rs` (**Bản đồ làm chủ JLPT N5 → N1**, **Lịch sử Thi thử**, VOICEVOX loopback settings).
- **Windows Host (`platform_win.rs`, `tts_win.rs`, `diagnostics.rs`):**
  - Portable `KotoJP-windows-x64.zip`, Inno Setup installer (`packaging/windows/KotoJP.iss`), **Winget** (`packaging/winget/`), and **Scoop** (`packaging/scoop/kotojp.json`). All packages bundle `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt`, and `LICENSES/`.
  - **Local-only TTS:** Windows **OneCore / SAPI offline** (default) + opt-in **VOICEVOX Engine (`http://127.0.0.1:50021`)** loopback client with speaker ID selection, quick ping, and in-process **`rodio`** WAV playback (external `translate.google.com/translate_tts` and `prefetch_audio_pack` removed completely).
- **macOS Host (`platform_macos.rs`, `tts_macos.rs`, `updater/apply.rs`):**
  - Packaged as `KotoJP.app` / `KotoJP-macos.dmg` via `scripts/package-macos-dmg.sh` (with `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt`, `LICENSES/`) and **Homebrew Cask** (`packaging/homebrew/kotojp.rb`).
  - Native macOS `say` TTS worker, `libc::statvfs` disk-space check, `zip 9.10.1` updater archive handling (`entry.name()` Result API).
- **Shared LAN Sync & Auto-Updater (`lan_sync.rs`, `updater/`):**
  - Ephemeral Tokio **TLS** (`rcgen` + `tokio-rustls`, SHA-256 fingerprint pinned in QR) + AES-256-GCM 2-way merge across all 4 OSes.
  - Ed25519 manifest updater parsing `windows`, `android`, and optional `windows_installer` / `macos_dmg` / `ios_ipa` fields.

---

## 3. Android Client (`appandroid-kt/`)

- **Single GitHub APK (no Store flavors):** Removed `play`/`sideload` `productFlavors`, `src/play/`, `src/sideload/`, and `fastlane/`. Enables `ENABLE_SELF_UPDATER = true`, includes `net.i2p.crypto:eddsa` and `REQUEST_INSTALL_PACKAGES` directly in `main`, and publishes a single signed `KotoJP-android.apk`.
- **Modularized Controllers & Screens:**
  - `KotoJpViewModel.kt` (608 LOC) delegates to `PracticeController.kt`, `StudyContentController.kt`, `SyncBackupController.kt`, and `UpdaterController.kt`.
  - `ui/screens/courses/` split into `{CoursesScreen, VocabCourseTab, KanjiCourseTab, GrammarCourseTab, ReadingCourseTab, KanaCourseTab}.kt`.
- **N5–N1 Parity & Platform Features:** Wraps all 8 new UniFFI methods in `KotoRepository.kt`; level-scoped Home + quick `N5..N1` switcher; **Kanji N5–N1** tab with inline `KanjiStrokeDiagram` (`onPracticeScore`) & 4-button FSRS review; Mock Exam **`"Nghe hiểu · TTS (聴解)"`** + `gradeJlptMockExam`; Stats Mastery Map & `examHistory`; `QuickLookupActivity`, CameraX + ZXing QR scanner, Glance Widget, `SrsReminderWorker`, SAF 2-way Cloud sync, and Anki `.tsv` export.

---

## 4. iOS Client (`appios-swift/`)

- **Open-Source Sideload / Xcode Build:** Removed `fastlane/`; CI (`macos-15`) produces unsigned `KotoJP-ios-unsigned.ipa` for **AltStore / SideStore / TrollStore**, or users build directly via XcodeGen (`project.yml`) + `scripts/build-xcframework.sh` + UniFFI Swift bindings (`Sources/KotoJPCoreGenerated/`).
- **Modularized Views:** Split `Sources/Views/CoursesView.swift` → `Sources/Views/Courses/{CoursesView, VocabCourseView, KanjiCourseView, GrammarCourseView, ReadingCourseView, KanaCourseView}.swift`.
- **N5–N1 Parity & Services:** `CourseSegment.kanji`, `KanjiCourseView` + `KanjiStrokeView` (`onStrokeEvaluated`), level-scoped Home + `N5..N1` switcher, Mock Exam `gradeJlptMockExam`, Stats Mastery Map & `examHistory`, `AVSpeechSynthesizer`, `CloudFolderSyncManager` (iCloud Drive / Files security-scoped bookmark + `NSFileCoordinator`), TLS-pinned QR LAN sync, `KotoJPWidget`, and `KotoJPTests`.

---

## 5. Signed Auto-Update & Git-Based Release Architecture

- **Security:** `Cargo.lock` verified at **0 RustSec vulnerabilities** (`zip 9.10.1`, `rusqlite 0.44.0`, `curve25519-dalek 4.1.4`, `zbus 5.19.3/6.12.0`). All 54 GitHub Actions `uses:` lines in `ci.yml`, `release.yml`, and `security.yml` are pinned to verified full 40-char commit SHAs.
- **Publishing:** `.github/workflows/release.yml` validates version sync (`scripts/bump-version.py --check`), builds Windows (ZIP + Inno Setup), macOS (`macos-15` DMG), Android (single signed APK), and iOS (`macos-15` unsigned IPA), signs `manifest.json` + `SHA256SUMS.txt` with Ed25519, writes real SHA-256 digests into **Winget**, **Scoop**, and **Homebrew Cask** manifests under `release-meta/`, updates `updater-metadata`, and publishes the GitHub Release.
