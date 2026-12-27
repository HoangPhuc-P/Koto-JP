# KotoJP Technical Architecture (v4.1.0)

KotoJP follows a **shared-core, native-shell** architecture: all domain logic, persistence, Japanese search normalization, spaced repetition, Kana starter data, grammar progress, Anki TSV export, quiz generation, and `.kotojp` backup merging live in a single Rust crate (`kotojp-core`), consumed natively across **Windows**, **macOS**, **Android**, and **iOS**.

---

## 1. Core Engine (`kotojp-core/`)

| Module | File | Responsibility |
| :--- | :--- | :--- |
| **Database & Search** | `src/db/` (`mod.rs`, `vocab.rs`, `dict.rs`, `grammar.rs`, `srs.rs`, `quiz.rs`, `backup.rs`) | Embedded SQLite (`WAL`, `busy_timeout = 5000`) with FTS5 + `idx_vocab_level` / `idx_dict_level` indexes; 23,000-entry offline dictionary, 2,136 Jōyō Kanji, 150 grammar patterns; `grammar_progress` table (LWW merge by `updated_at`), `custom_vocab` (`lesson = 0`), `user_notes`, `search_history`, 14-day review forecast, maturity stats, `undo_stack`, `export_anki_tsv`, and `SYNCABLE_SETTINGS` (`target_jlpt_level`, `reminder_hour`, `reminder_minute`, `audio_online_fallback`) |
| **Kana Starter Data** | `src/kana.rs` | `list_kana_chart(script)` returning 71 Hiragana, 71 Katakana, or 142 combined `KanaItem` entries with romaji, group name, and Vietnamese mnemonics |
| **Japanese NLP & Sync Crypto** | `src/romaji.rs`, `src/deinflect.rs`, `src/conjugate.rs`, `src/sync.rs` | Live Hepburn/Kunrei Romaji → Hiragana IME, recursive verb/adjective deinflection (incl. Latin input), 10-form conjugation tables, and gzip + AES-256-GCM (`AAD = "kotojp-sync-v1"`) payload encryption/decryption shared across all 4 OSes |
| **Spaced Repetition** | `src/fsrs.rs` | FSRS v5 19-weight scheduler (`New`, `Learning`, `Review`, `Relearning`), configurable target retention (`85% / 90% / 95%`), fractional `elapsed_days`, pre-update `D` transitions, interval previews, and `>= 14`-day mastery |
| **Japanese Text** | `src/japanese.rs` | NFC/NFD Vietnamese & macron diacritic stripping, Romaji normalization, Katakana→Hiragana folding, and okurigana/bracket-aware Furigana ruby segmentation |
| **Data Models & Errors** | `src/models.rs`, `src/error.rs` | Streamlined UniFFI records/enums (`KanaItem`, etc.) and Vietnamese user-friendly `KotoJpError` |
| **UniFFI Exports** | `src/lib.rs`, `src/bin/uniffi_bindgen.rs` | Generates Kotlin bindings (`uniffi.kotojp_core`) for Android and Swift bindings (`Sources/KotoJPCoreGenerated/`) for iOS |

### New v4.1.0 UniFFI APIs (100% backward-compatible)
- Top-level function: `list_kana_chart(script: String) -> Vec<KanaItem>`
- Methods on `KotoJpCore`: `get_due_cards_by_level`, `generate_quiz_by_level`, `quick_lookup_with_level`, `toggle_grammar_mastered`, `list_mastered_grammar_ids`, `generate_grammar_quiz`, `export_anki_tsv`

### Single Source of Truth Datasets (v4.1.0)
- `data/vocab_data.json.gz` (811.4 KB) — **7,115 JLPT N5–N1 entries across 237 contiguous thematic lessons (`1..237`)**:
  - N5: 666 words, 27 lessons (`1..27`), `exampleRomaji`: `664/666 (99.7%)`
  - N4: 601 words, 23 lessons (`28..50`), `exampleRomaji`: `598/601 (99.5%)`
  - N3: 807 curated words, 20 lessons (`51..70`, exact IDs preserved, SHA-256 `f1b8d98fdfbe41e018099d4501537abe95b8482d30f92640948ffa08f68b965a`), `exampleRomaji`: `807/807 (100.0%)`
  - N2: 1,737 words, 61 lessons (`71..131`), `exampleRomaji`: `1,709/1,737 (98.4%)`
  - N1: 3,304 words, 106 lessons (`132..237`), `exampleRomaji`: `3,217/3,304 (97.4%)`
- `data/dict_core.json.gz` (1,913.4 KB) — **23,000 entries**, `100.0%` Vietnamese meanings, **0** EN leaks, **8,788** JP+VI examples, **17,865** Kanjium pitch accents, **503** Gairaigo origins, **7,115/7,115** vocab IDs synced.
- `data/kanji_joyo.json.gz` (927.7 KB) — **2,136 Jōyō Kanji**, `100.0%` Vietnamese meanings, `100.0%` normalized uppercase NFC Hán Việt, **2,136/2,136** KanjiVG stroke diagrams.
- `data/grammar_n5_n1.json.gz` (22.0 KB) — **150 Vietnamese JLPT N5–N1 grammar patterns** (`N5: 40, N4: 35, N3: 30, N2: 25, N1: 20`).
- Combined vocab + dict + kanji: **3.57 MB**. Audited for **0** NFD strings, **0** mojibake `?`, **0** pure Katakana noun POS bugs, and **0** robotic `"Từ vựng N*"` notes.
- Exported version constants in `kotojp-core/src/lib.rs`:
  - `VOCAB_DATASET_VERSION = "2026-12-27-v4.1.0-n5-n1-themed-gz"`
  - `DICT_PACK_VERSION = "2026-12-27-jmdict-vi-23k-kvg-v41"`
  - `GRAMMAR_PACK_VERSION = "2026-12-27-grammar-vi-150-v41"`

---

## 2. Shared Rust UI & Cross-Platform Desktop (`kotojp-ui/` + `apppc-rs/`)

- **UI Framework:** Pure Rust **GPUI 0.3** (`gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, `gpui-component = "1.0.0"`) rendered via **Direct3D 11** on Windows and **Metal** on macOS.
- **Platform Bridge (`kotojp-ui/src/platform.rs`):** Defaulted hooks for `open_tts_settings`, `set_online_tts_fallback`, `pick_auto_backup_dir`, `write_auto_backup`, `is_macos`, and `export_tsv_dialog`.
- **Windows Host (`platform_win.rs`, `tts_win.rs`):**
  - Portable `KotoJP-windows-x64.zip` (`kotojp_data/` beside exe), Inno Setup installer (`packaging/windows/KotoJP.iss`), and Winget manifests (`packaging/winget/`).
  - Warm persistent SAPI Japanese TTS worker + 1-click `ms-settings:speech` shortcut + opt-in cached online fallback (`<data_dir>/tts_cache/`, OFF by default, 50 MB cap).
- **macOS Host (`platform_macos.rs`, `tts_macos.rs`):**
  - Packaged as `KotoJP.app` / `KotoJP-macos.dmg` via `scripts/package-macos-dmg.sh` (generates `AppIcon.icns`, writes `Info.plist` with `NSLocalNetworkUsageDescription`, optional `codesign` + `notarytool` + `stapler`).
  - Native macOS `say` TTS worker (prefers `Kyoko`/`Otoya`/`Eddy`) and `~/Library/Application Support/KotoJP` data directory.
- **Shared LAN Sync & Auto-Updater (`lan_sync.rs`, `updater/`):**
  - Ephemeral Tokio **TLS** (`rcgen` + `tokio-rustls`, SHA-256 fingerprint pinned in QR, `OsRng` keys/PIN, 3-min timeout) + AES-256-GCM 2-way merge across all 4 OSes.
  - Ed25519 manifest updater parsing `windows`, `android`, and optional `windows_installer` / `macos_dmg` / `ios_ipa` fields.

---

## 3. Android Client (`appandroid-kt/`)

- **UI:** Kotlin 2.x + Jetpack Compose + Material 3 (`vn.kotojp.app`), 1:1 Zen-Clean 5-tab layout + `Bảng chữ cái` starter tab + Grammar mastery/quiz.
- **Data & Native Bridge:** Shared `KotoCoreInitializer`, `libkotojp_core.so` (`arm64-v8a`, `x86_64`) via UniFFI Kotlin bindings (`uniffi/kotojp_core/kotojp_core.kt`).
- **Platform Features:** `QuickLookupActivity` (`ACTION_PROCESS_TEXT` **"Tra KotoJP"**), CameraX + ZXing QR scanner (`LanSyncClient.kt`), Glance Home Widget (`KotoJpWidget.kt`), custom-time daily `SrsReminderWorker` (`reminder_hour:reminder_minute`), SAF Cloud folder auto-backup (`OpenDocumentTree`), SAF Anki `.tsv` export (`CreateDocument`), passive 24h update check, and Play Store `fastlane/metadata/`.

---

## 4. iOS Client (`appios-swift/`)

- **Project & Core Bridge:** XcodeGen (`project.yml`) linking `KotoJPCore.xcframework` built by `scripts/build-xcframework.sh` (`aarch64-apple-ios`, `aarch64-apple-ios-sim`, `x86_64-apple-ios`) with UniFFI Swift bindings (`Sources/KotoJPCoreGenerated/`).
- **UI & Extensions:** Native Swift 5.9+ / SwiftUI (`iOS 16+`, bundle ID `vn.kotojp.app`) with all 5 Zen-Clean tabs, `KotoJPWidget` (WidgetKit App Group snapshot), and `KotoJPTests` (XCTest).
- **Platform Services:** `AVSpeechSynthesizer` (`ja-JP`), `URLSession` TLS-pinned QR LAN sync (`SecTrustCopyCertificateChain` + `CryptoKit.SHA256`), `AVCaptureSession` QR scanner, `UNCalendarNotificationTrigger` daily reminders, SwiftUI `FileDocument` for native **Files / iCloud Drive** `.kotojp` backup & Anki `.tsv` export, and App Store `fastlane/` setup + metadata.

---

## 5. Signed Auto-Update Architecture (`release.config.json`)

- **Manifest Schema:** Backward-compatible `schema_version: 1` supporting required/existing `windows` and `android` entries plus optional `windows_installer`, `macos_dmg`, and `ios_ipa` entries generated by `scripts/sign-release-manifest.py`.
- **Publishing:** `.github/workflows/release.yml` validates version sync (`scripts/bump-version.py --check`), builds all 4 OS targets in parallel, signs `manifest.json` + `SHA256SUMS.txt` with Ed25519, updates the `updater-metadata` branch, and publishes the GitHub Release (keeping `.aab` and unsigned `.ipa` as workflow artifacts).
