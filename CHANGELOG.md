# Lịch sử cập nhật (Changelog)

Mọi thay đổi đáng chú ý của **KotoJP** đều được ghi lại tại đây.
Định dạng tuân theo [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) và [Semantic Versioning](https://semver.org/).

---

## [Chưa phát hành]

---

## [4.6.0] - 2027-01-02

### Khôi phục tự cập nhật trên cả 4 hệ điều hành (P0)
- **Android (`UpdateVerifier.kt`, `GithubAppUpdater.kt`):** Khắc phục triệt để lỗi **`"Từ chối chuyển hướng tới địa chỉ không an toàn."`** bằng cách chỉ kiểm tra `%2e`/`%2f`/`%5c` trên `uri.rawPath` (thay vì toàn bộ URL gồm cả query redirect `302` của GitHub CDN vốn luôn chứa `%2F`), bổ sung `github-releases.githubusercontent.com` vào allowlist, đảo thứ tự ưu tiên tải `manifest.json` từ nhánh `updater-metadata` và ghi log chẩn đoán khi từ chối chuyển hướng. Thêm unit test hồi quy URL `302` thật.
- **Windows (`apppc-rs/src/updater/`):** Sửa lỗi rollback âm thầm do truyền nhầm SHA-256 của `.zip` vào bước kiểm tra `KotoJP.exe` trong `apply-update.ps1`. Bổ sung `exe_sha256` vào `manifest.json` (`--windows-exe` trong `sign-release-manifest.py`), đối chiếu SHA-256 của `KotoJP.exe` sau giải nén và ghi lỗi vào `update-apply.log` trước khi rollback.
- **macOS (`release.yml`, `updater/mod.rs`):** Thêm bước cross-compile `aarch64-apple-darwin` + `x86_64-apple-darwin` và gộp `lipo -create` thành **Universal DMG (`arch: "universal"`)** trên `macos-15-intel` (kèm fallback an toàn sang `x64` với `dist/macos-arch.txt`). Cập nhật bộ chọn gói macOS để Apple Silicon chấp nhận `universal`/`arm64`.
- **iOS (`GithubAppUpdater.swift`, `KotoViewModel+Updater.swift`):** Bổ sung trình kiểm tra cập nhật Ed25519 dùng `CryptoKit` cho iOS kèm nút mở **AltStore / SideStore / GitHub Release**; cập nhật `release.yml` truyền `--ios-ipa` khi ký manifest và `bump-version.py` đồng bộ repo/khóa công khai sang Swift.

### Lõi học tập & UniFFI (`kotojp-core`)
- **Hoàn tác SRS an toàn cho đồng bộ LWW 2 chiều:** Sửa `undo_last_review` bảo toàn `is_mastered`/`mastered_updated_at` và ghi tombstone đơn điệu (`updated_at = now_unix_ms().max(cur_updated_at + 1)`), kết hợp sắp xếp lại `srs_progress_key = (updated_at, reps, last_review, s_norm)` trong `backup/import.rs`. Mở rộng `UndoTarget` hỗ trợ Undo cho cả **Kanji SRS** và **Ngữ pháp SRS**.
- **Chuẩn hóa chấm điểm Gõ đáp án:** Xuất hàm `check_typing_answer(user_input, expected_kanji, expected_hiragana)` (hỗ trợ ngoặc chú thích, nhiều nghĩa, Katakana↔Hiragana, Romaji fallback) và nối thống nhất vào Desktop, Android và iOS.
- **Nhập thẻ Anki (`.tsv`):** Xuất `KotoJpCore::import_anki_tsv(tsv_content)` (giới hạn 16 MB / 10.000 dòng, khử trùng lặp `(kanji, hiragana)`, chèn vào `lesson = 0`) và nối nút **Nhập thẻ Anki (`.tsv`)** trên cả 3 nền tảng.
- **Loại bỏ panic rủi ro:** Gỡ `.unwrap()` tại `kotojp-ui/src/state/kana_grammar.rs` và `sharedCore!!` tại `KotoCoreInitializer.kt`.

### Nội dung, Giao diện & Kiểm thử
- **Mở rộng Đọc hiểu Dokkai (100 → 120 bài, 317 câu trắc nghiệm):** Bổ sung 20 bài đọc gốc `CC-BY-SA 4.0` (`N3: +4`, `N2: +8`, `N1: +8`), kiểm chứng nghiêm ngặt qua `scripts/build-reading-pack.py` (`data/reading_n5_n1.json.gz`: `120,5 KB`, cập nhật `READING_PACK_VERSION`). Giữ nguyên `data/vocab_data.json.gz` (chỉ có 1 mục cơ bản rõ ràng `n1_2448` `乗り換え`) để bảo toàn toàn bộ phạm vi 238 bài và mã băm nguồn gốc SHA-256.
- **Tách riêng màn hình Cài đặt & Đồng bộ trên cả 3 nền tảng:** Giữ nguyên 5 tab học tập chính; chuyển Cài đặt, Đồng bộ/Sao lưu, Anki Import/Export, Cập nhật và Giới thiệu/Giấy phép vào nút bánh răng **⚙️** (`Sidebar` trên Desktop, `TopAppBar` trên Android `SettingsSyncScreen.kt`, toolbar trên iOS `SettingsSyncView.swift`).
- **Cải thiện UX:** Rút gọn placeholder tìm kiếm Từ điển, giảm chip lịch sử inline từ 5 → 3, bổ sung trợ từ mờ `が` ở `koto_pitch_accent`, hiển thị số từ mới còn lại khi `due == 0` ở màn hình Hôm nay, thêm `example_romaji` và chip **`Kanji trong câu`** bấm được ở Từ điển.
- **Kiểm thử & tách mô-đun:** Tách `kotojp-core/tests/core_tests.rs` thành 4 tệp theo miền (`common/mod.rs`, `srs_fsrs_tests.rs`, `backup_sync_tests.rs`, `dict_kanji_tests.rs`, `exam_reading_tests.rs` — tổng 64 test). Thêm `KotoJpInstrumentedSmokeTest.kt` cho Android và mở rộng `KotoJPTests.swift` cho iOS.

---

## [4.5.0] - 2027-01-02

### Tính năng mới & Mở rộng nội dung
- **Mở rộng kho Đọc hiểu Dokkai gấp đôi (50 → 100 bài, 256 câu trắc nghiệm):** Bổ sung 50 bài đọc hiểu gốc sạch bản quyền (`CC-BY-SA 4.0`, +10 bài/cấp N5–N1: email công sở, thông báo, hội thoại, đoạn văn ngắn/trung bình và bài nghị luận N2–N1). Tổng **100 bài đọc (20 bài/cấp N5–N1)** và **256 câu hỏi trắc nghiệm** có giải thích tiếng Việt, **100%** khớp Furigana nội dòng, chuẩn Unicode NFC (`data/reading_n5_n1.json.gz`: `85,6 KB`). Nâng giới hạn tải danh sách đọc hiểu trên cả 4 nền tảng từ `100` lên `200`.
- **Tách dữ liệu bài học tĩnh khỏi mã Python (`.py` → `data/sources/*.json`):** Đưa toàn bộ 450 mẫu ngữ pháp và 100 bài đọc hiểu Dokkai ra `data/sources/grammar_n5_n1.json` và `data/sources/reading_n5_n1.json`. Rút gọn `scripts/build-grammar-pack.py` (giữ nguyên SHA-256 đầu ra byte-for-byte) và `scripts/build-reading-pack.py` chỉ còn kiểm tra, chuẩn hóa NFC và đóng gói.
- **Ảnh chụp màn hình thực tế trong `README.md`:** Bổ sung bộ ảnh chụp Desktop (Sáng & Tối) tại `docs/screenshots/` để người học xem trước giao diện ngay trên GitHub.

### Sửa lỗi & Cải tiến chất lượng
- **Sửa triệt để lỗi vỡ layout & độ tương phản Dark/Light trên cả 3 nền tảng (Desktop, Android, iOS):**
  - **Desktop (`kotojp-ui`):** Thêm `flex_shrink_0()` cho `koto_chip` / `koto_button`, thêm `flex_1().min_w(0)` cho cột nhãn bên trái trong `stats/settings.rs` (sửa triệt để nút `"Đang tắt"` ở dòng **VOICEVOX** bị cắt cạnh phải), bọc `flex_wrap()` trên các tiêu đề hẹp, tăng độ rõ nét khung hướng dẫn nét KanjiVG ở chế độ Tối và mở rộng kiểm thử WCAG 2.1 trong `theme.rs`.
  - **Android (`appandroid-kt`):** Bổ sung `accentSecondary` (`#BE123C` Sáng / `#FB7185` Tối — ~6,8:1 trên `#111827`); thay thế toàn bộ chỗ dùng `colorScheme.primary`/`secondary` làm chữ, icon, nét vẽ KanjiVG, biểu đồ Pitch Accent, Forecast, `LinearProgressIndicator` và viền bằng `kotoColors.accentText` / `accentSecondary`; cấu hình tường minh màu `TopAppBar` & `NavigationBar`; sửa layout điện thoại hẹp `360dp` (dãy chip `N5..N1`, `FlowRow` cho bản đồ làm chủ và cột `weight(1f)` ở cài đặt). Thêm unit test WCAG 2.1 trong `KotoJpUnitTest.kt`.
  - **iOS (`appios-swift`):** Gắn tường minh `.tint(palette.primaryButton)` cho toàn bộ **20/20** nút `.buttonStyle(.borderedProminent)` (khắc phục lỗi tương phản trắng trên `#818CF8` 2,98:1 ở chế độ Tối), tăng độ rõ nét khung vẽ KanjiVG và thêm unit test WCAG 2.1 trong `KotoJPTests.swift`.
- **Chia nhỏ toàn bộ 9 tệp mã nguồn > 1.000 dòng:** Đưa 100% tệp mã nguồn production (`*.rs`, `*.kt`, `*.swift`, trừ test/file sinh tự động) về dưới **1.000 dòng** (`backup/{export,import}.rs`, `dict/{mod,lookup,kanji_mine}.rs`, `stats/{mod,overview,mastery_map,settings,sync_backup}.rs`, `home/{mod,hero,progress}.rs`, `state/{mod,kana_grammar,settings}.rs`, `app/{mod,render}.rs`, Android `ui/screens/stats/*`, iOS `KotoViewModel+*.swift` & `Views/Practice/*`).
- **Tối ưu CI/CD, `Security Audit` & Release:**
  - Sửa cảnh báo `clippy::needless-return` trên macOS tại `apppc-rs/src/updater/mod.rs` và bổ sung cờ `--no-format` vào `uniffi-bindgen generate` trong `appios-swift/scripts/build-xcframework.sh`.
  - Chuyển runner Apple CI/Release sang **`macos-15-intel`** để vượt qua tình trạng quá tải hàng đợi arm64 trên GitHub Actions.
  - Bổ sung trigger `push` vào `.github/workflows/security.yml` (`Cargo.lock`, `**/Cargo.toml`, `.github/workflows/**`).
  - Gộp 5 tệp manifest trình quản lý gói (`winget`, `scoop`, `homebrew`) vào 1 tệp nén **`KotoJP-package-manifests.zip`** và liên kết trực tiếp `KotoJP-ios-unsigned.ipa` trên trang GitHub Release khi bản dựng khả dụng.

---

## [4.4.0] - 2027-01-01

### Tính năng mới
- **Tách bạch giấy phép mã nguồn mở & bộ `LICENSES/`:** Tách rõ giấy phép của repo — **MIT** cho mã nguồn gốc (`LICENSE`) và **CC-BY-SA 4.0** cho toàn bộ gói dữ liệu offline (`data/*.json.gz`). Bổ sung đầy đủ 5 toàn văn giấy phép trong `LICENSES/` (`CC-BY-SA-4.0.txt`, `OFL-1.1.txt`, `Apache-2.0.txt`, `MPL-2.0.txt`, `BSD-3-Clause.txt`) và đóng gói kèm trong Windows ZIP, bộ cài Inno Setup và macOS DMG.
- **Tích hợp VOICEVOX nội bộ (`http://127.0.0.1:50021`):** Thay thế hoàn toàn cơ chế gọi TTS bên ngoài bằng kết nối tùy chọn chỉ trên máy cục bộ (`127.0.0.1`) tới **VOICEVOX Engine** mã nguồn mở miễn phí (chọn ID giọng đọc, kiểm tra kết nối nhanh, phát WAV trực tiếp qua `rodio`, không gửi dữ liệu ra internet).
- **Ôn Kanji FSRS v5 (`kanji_srs`, `kanji_review_logs`) & Lịch sử Thi thử (`exam_history`):** Thêm các bảng SQLite, chỉ mục, lịch ôn FSRS v5, lưu điểm nét vẽ cao nhất (`best_stroke_score`) và đồng bộ 2 chiều LWW (`.kotojp`, `KOTOENC2:`, QR LAN) cho Kanji và lịch sử thi thử — đồng thời bổ sung mục **Kanji N5–N1** trong màn hình **Khóa học** trên cả Desktop (GPUI), Android (Compose) và iOS (SwiftUI).
- **Màn hình Hôm nay theo đúng cấp mục tiêu & Bản đồ làm chủ JLPT N5 → N1:** Thêm các API UniFFI (`get_level_progress_summary`, `get_all_level_progress`, `get_daily_plan_status_for_level`, `get_due_kanji_cards`, `submit_kanji_review`, `list_kanji_by_level`, `get_exam_history`, `grade_jlpt_mock_exam`). Màn hình **Hôm nay** hiển thị tiến độ riêng cho từng cấp (`N5`–`N1`) kèm nút chuyển nhanh; **Thống kê** hiển thị **Bản đồ làm chủ JLPT N5 → N1** (5 hàng × 5 trụ cột) cùng lịch sử thi thử gần đây.
- **Manifest cài đặt qua trình quản lý gói Git:** Bổ sung **Scoop** (`packaging/scoop/kotojp.json`) và **Homebrew Cask** (`packaging/homebrew/kotojp.rb`) bên cạnh **Winget** (`packaging/winget/*.yaml`), tự động cập nhật mã băm SHA-256 và số phiên bản trong `release.yml` và `scripts/bump-version.py`.

### Cải tiến & Sửa lỗi
- **Đồng đều dữ liệu N5–N1 100% (tổng 3 gói lõi `4,31 MB`, 0 dòng mẫu rỗng):**
  - `data/vocab_data.json.gz` (770,9 KB, 7.115 từ / 238 bài học): **100%** `exampleRomaji` (7.115/7.115), **238/238** tiêu đề bài học song ngữ Nhật–Việt, ghi chú thuần Việt thống nhất (0 `EN:`, 0 `HV:`, viết lại sạch 119 ghi chú N3 trùng lặp, sửa 6 bản dịch Tatoeba nguồn, sửa dòng mẫu `n1_1759`).
  - `data/grammar_n5_n1.json.gz` (70,3 KB, 450 mẫu ngữ pháp): **450/450 (100,0%)** `blankPromptJp` (+55 câu mới; N5: 80, N4: 85, N3: 105, N2: 100, N1: 80; giữ nguyên byte-for-byte toàn bộ 450 ID).
  - `data/dict_core.json.gz` (2.715,8 KB, 23.000 mục từ): **0** câu ví dụ mẫu/lệch đồng âm (`exampleJpVi`: `kotojp-cleanroom` 14.176 / `vocab_data` 7.118 / `meiiie/Tatoeba` 1.705 / `grammar_n5_n1` 1); kiểm tra nghiêm ngặt bằng `--verify`.
  - `data/kanji_joyo.json.gz` (927,3 KB, 2.136 chữ Kanji Jōyō): **2.136/2.136** có nhãn JLPT hợp lệ (`N5`: 79, `N4`: 166, `N3`: 367, `N2`: 367, `N1`: 1.157; không còn chữ thiếu nhãn).
- **Thi thử theo đúng cấp độ & nhãn nghe hiểu minh bạch:** Đổi nhãn phần nghe thành **`"Nghe hiểu · TTS (聴解)"`**, tách kho câu hỏi riêng cho từng cấp N5–N1 ở chế độ `quick` (20 câu) và `full` (40 câu), ưu tiên câu ví dụ đầy đủ `example_jp` và tự động lưu mọi bài thi vào `exam_history`.
- **Gỡ bỏ TTS bên thứ ba & hạ tầng kho ứng dụng thương mại:** Xóa `translate.google.com/translate_tts` và `prefetch_audio_pack` khỏi `tts_win.rs` (không còn gọi TTS ra ngoài). Gộp Android thành **1 APK GitHub duy nhất** (xóa flavor `play`/`sideload`, `src/play/`, `src/sideload/`, `appandroid-kt/fastlane/`, đưa `net.i2p.crypto:eddsa` và `REQUEST_INSTALL_PACKAGES` vào `main`). Xóa `appios-swift/fastlane/` (xuất `.ipa` chưa ký cho AltStore/SideStore/Xcode).
- **Tăng cường bảo mật — 0 lỗ hổng RustSec:** Nâng cấp `zip` (`2.6.1` → `9.10.1`, cập nhật API `entry.name()` trong `updater/apply.rs`), `rusqlite` (`0.32.1` → `0.44.0`, `libsqlite3-sys` `0.41.0`), `curve25519-dalek` (`4.1.4`), `zbus` (`5.19.3` / `6.12.0`), `zgvariant` (`2.1.0`), `zvariant` (`5.15.3`). Ghim toàn bộ 54 tham chiếu GitHub Actions `uses:` trong `ci.yml`, `release.yml`, `security.yml` về commit SHA 40 ký tự; chuyển runner macOS từ `macos-latest` sang `macos-15` có giới hạn timeout rõ ràng.
- **Chia nhỏ 5 tệp mã nguồn lớn:** Tách `kotojp-core/src/db/backup.rs` → `backup/{mod,codec,merge}.rs`; `kotojp-ui/src/screens/courses.rs` → `courses/{mod,vocab,kanji,grammar,reading,kana}.rs`; `appandroid-kt/.../KotoJpViewModel.kt` (1.702 → 608 dòng) + `PracticeController`, `StudyContentController`, `SyncBackupController`, `UpdaterController`; `CoursesScreen.kt` → `courses/{CoursesScreen,VocabCourseTab,KanjiCourseTab,GrammarCourseTab,ReadingCourseTab,KanaCourseTab}.kt`; `appios-swift/Sources/Views/CoursesView.swift` → `Sources/Views/Courses/`.
- **Cập nhật thông báo giấy phép & quyền riêng tư:** Sửa `third_party_licenses_text()` (ghi đúng `rodio` là `MIT OR Apache-2.0`, `hound` là `Apache-2.0`, bổ sung `gpui-component`, `rusqlite`, `ring`, `rustls`, `ed25519-dalek`, `tokio`, `CameraX`, `ZXing`, `net.i2p.crypto:eddsa`) và đồng bộ `privacy_policy_vi_text()` với TTS cục bộ / VOICEVOX (`127.0.0.1`).

---

> *Các phiên bản trước v4.4.0 được giữ nguyên bản ghi lịch sử phát hành gốc.*

## [4.3.0] - 2026-12-29

### Added
- **Clean-Room 23,000-Entry Offline Dictionary (`data/cleanroom_vi_overrides.json.gz`, MIT):** Authored 14,176 original clean-room Vietnamese glosses & JP–VI example pairs (14,091 `meaningVi`, 11,050 merged JP–VI examples) raising `data/dict_core.json.gz` (2,741.7 KB) to **100.0% Vietnamese meanings and 100.0% JP–VI examples (23,000/23,000)** with zero EN leaks, zero NFD, and zero duplicate-case glosses. Combined 3-pack size: **4.38 MB**.
- **Strict SHA-256 Provenance Sidecars:** Added `packSha256` & `entryCount` sidecar verification for `vocab_data.json.gz`, `dict_core.json.gz`, and `kanji_joyo.json.gz` (enforced by default in `scripts/build-dictionary-pack.py --verify`), plus fail-closed `scripts/export-cleanroom-gaps.py`.
- **Upgraded Encrypted Backup Format (`KOTOENC2:`):** Migrated passphrase-protected cloud backups to pure-Rust **PBKDF2-HMAC-SHA256 (600,000 iterations)** + AES-256-GCM + AAD with volatile key zeroization, preserving full read compatibility with legacy `KOTOENC1:` backups.
- **iOS App Store Privacy Manifests & Consent:** Added `PrivacyInfo.xcprivacy` (`CA92.1`) to both `KotoJP` and `KotoJPWidget` targets, declared `ITSAppUsesNonExemptEncryption`, and added explicit user confirmation sheet for `kotojp://sync` deep links.
- **Dependency & License Hygiene:** Added `license = "MIT"` across all 3 Rust crates, removed direct dependencies `thiserror`, `hex`, and `semver`, gated `uniffi/cli` behind optional feature `bindgen-cli`, isolated `net.i2p.crypto:eddsa` (and its ProGuard rules) strictly to Android's `sideload` flavor, and excluded `cleanroom_vi_overrides.json.gz` (**-1.05 MB**) from Android APK/AAB runtime assets.

### Changed & Fixed
- **100% Zero Ambiguous-License Data Sources:** Removed `vanvuvuong/hanviet.json` from `scripts/build-vocab-curriculum.py` (as well as `jdict.zip`, `javidic.zip`, and `hanviet.json` from `scripts/build-dictionary-pack.py`). Rebuilt `vocab_data.json.gz` (812.0 KB, 7,115 entries), `dict_core.json.gz` (2,741.7 KB), and `kanji_joyo.json.gz` (927.8 KB) purely from MIT, CC-BY-SA, CC-BY, and KotoJP-authored sources. Updated `THIRD_PARTY_NOTICES.md` and `third_party_licenses_text()` (using `env!("CARGO_PKG_VERSION")`) to credit `neko_kanji`, `kanjidic_vn`, `kotojp-cleanroom`, and all core crate licenses.
- **Core Data Safety & Linguistics (`kotojp-core`):** Fixed `toggle_mastered` wiping FSRS state (added `mastered_updated_at` LWW column/sync); rejected empty `{}` / unversioned backup JSONs; paired `(best_score, total_questions)` on reading progress merges; capped same-day FSRS `Good`/`Easy` cram stability inflation; preserved manual `is_mastered` on `Hard`/`Good`/`Easy`; fixed streak-freeze double counting; deleted zeroed ghost rows on `undo_last_review`; added `v5aru` / `vs-s` / `v5r-i` conjugation rules and exact tag matching; fixed mid-phrase `〔...〕` bracket furigana; switched `BulkImportGuard` to `PRAGMA synchronous = NORMAL`; preserved safe structured error codes in `error.rs`.
- **Desktop Security, Performance & UX (`apppc-rs`, `kotojp-ui`):** Hardened Windows elevated updater against TOCTOU (CSPRNG staging dir, elevated SHA-256 & Authenticode thumbprint re-verify, strict filename allowlist, fail-fast rollback, 15s Authenticode timeout, exact macOS arch matching); fixed LAN sync Slowloris with overall `timeout_at`, post-lockout `spawn_blocking` re-check, and 2 MB/32 MB/16 B bounded reads; reused a single `reqwest::Client` and fixed `O(N²)` cache cap in Windows TTS; reaped macOS `say` children safely; expanded `diagnostics.rs` secret/home-path redaction; moved auto-backup & `tts_cache_stats` off the UI thread; moved Spotlight focus out of `render()`; implemented capped `quiz_audio_loop` replay timer; unified grammar filter limit to 500.
- **Android Stability & Security (`appandroid-kt`):** Fixed Mock Exam timeout scoring 0/100 (`rememberUpdatedState`) and hoisted `MockExamUiState` across rotations; eliminated close-while-IO-in-flight crash and duplicate SQLite handle via ref-counted `KotoCoreHolder`; moved `passphraseDraft` off `rememberSaveable`; guarded `undoFlashcardReview` & `triggerAutoBackup` against races; hardened `ApkInstaller` (`apkContentsSigners`), `GithubAppUpdater` (asset URL binding + versioned filenames), `UpdateVerifier` (`java.net.URI`), and `LanSyncClient` (TLS 1.2/1.3, `host == ip`, leading-zero IPv4 reject); optimized `KanjiStrokeDiagram` & `QrScannerSheet`.
- **iOS Stability & Security (`appios-swift`):** Replaced silent `kotojp://sync` auto-POST with explicit user confirmation; fixed nested Dokkai lookup `.sheet` & hid empty Furigana toggle; moved `CloudFolderSyncManager` off `@MainActor` with 32 MB cap and `KOTOENC1:/2:` detection; streamed `LanSyncClient` responses with 16 MB abort cap; guarded `QrScannerView` state with `stateLock` & cleaned up `previewLayer`; cached parsed KanjiVG strokes; switched Mock Exam timer to wall-clock `endDate`; fixed `JapaneseTtsService` utterance race; removed unused `UIFileSharingEnabled`.
- **CI, Packaging & Repo Cleanup:** Eliminated raw `${{ ... }}` expressions from `run:` blocks in `release.yml`, added `if: always()` signing secret/profile cleanup, pinned tool versions (`cargo-ndk`, `cargo-audit`, `innosetup`, `fastlane`), added `jarsigner` AAB verification, enabled iOS `--regen-bindings` check in `ci.yml`, hardened `KotoJP.iss` (required notices + `HuongDanSuDung.txt`, per-user writable install), synced `README.md` / `docs/*` / Winget manifests, allowed `sign-and-publish` to continue with warnings when `macos-latest` runners cancel on queue timeout, and removed stale `PLAN.md` and `target/cleanroom/`.

---

## [4.2.0] - 2026-12-27

### Added
- **450 Grammar Patterns & FSRS v5 Grammar SRS:** Expanded `data/grammar_n5_n1.json.gz` (69.9 KB) from 150 to **450** curated Vietnamese JLPT patterns (`N5: 80, N4: 85, N3: 105, N2: 100, N1: 80`, all 150 legacy IDs preserved byte-for-byte), `blankPromptJp` on 395/450 (87.8%), dedicated `grammar_srs` / `grammar_review_logs` tables, 4-rating FSRS v5 review, and `Chọn nghĩa` / `Điền vào câu` Grammar Quiz modes across all 4 OSes.
- **50 Original Dokkai Reading Passages (`data/reading_n5_n1.json.gz`, 41.9 KB):** Added `scripts/build-reading-pack.py` generating 10 passages per JLPT level (N5–N1) and **112** MCQ comprehension questions with inline furigana, Vietnamese translations, clickable `keyVocab` quick-lookup chips, explanations, and LWW-synced `reading_progress`.
- **4-Section JLPT Mock Exam & 2-Minute Placement Test (`kotojp-core/src/db/exam.rs`):** Added timed `quick` (20 Qs / 15m) and `full` (40 Qs / 35m) mock exams across `moji_goi`, `bunpou`, `dokkai`, and `choukai` (JLPT-style `>=60%` overall + `>=32%` per-section cutoff, `+ Thêm câu sai vào SRS`) plus a 10-question adaptive Placement Test (`BEGINNER`–`N1`).
- **Interactive KanjiVG Stroke Grader (`kotojp-core/src/kanji_draw.rs`):** Shared pure-Rust SVG path grader (`evaluate_kanji_stroke`) with Bezier flattening, 24-point resampling, tap rejection, reversed-stroke detection, and Vietnamese feedback wired into `Xem nét | Tập viết` canvases on Desktop (GPUI), Android (Compose), and iOS (SwiftUI).
- **Beginner Retention & Shadowing Upgrades:** Added 3-step Daily Checklist (`get_daily_plan_status`), Streak Freeze shields (1 per 7 streak days, max 3), collapsible `Cài đặt SRS nâng cao` (`advanced_srs_expanded`), and `0.75x / 1.0x`, replay, and hide-text Listening/Shadowing toggles.
- **True 2-Way Cloud Folder Sync & Optional Encryption:** Replaced 1-way auto-backup overwrite with atomic `Read → LWW Merge → Write` across Desktop, Android SAF, and iOS iCloud Drive (`CloudFolderSyncManager.swift`), supporting `grammar_srs`, `grammar_review_logs`, `reading_progress`, and optional passphrase-protected **`KOTOENC2:`** (PBKDF2-HMAC-SHA256 600k iterations + AES-256-GCM, `.kotojp.enc`) with **`KOTOENC1:`** read compatibility.
- **In-App Legal & Privacy Transparency:** Exported `third_party_licenses_text()` and `privacy_policy_vi_text()` from `kotojp-core` and added a scrollable **Giới thiệu, Giấy phép & Quyền riêng tư** modal/sheet on Desktop, Android, and iOS.
- **Android Play Store vs Sideload Flavors:** Split Gradle `productFlavors` into `play` (`app-play-release.aab`, zero `REQUEST_INSTALL_PACKAGES` verified in CI/Release) and `sideload` (`KotoJP-android.apk`, retains Ed25519 APK self-updater).
- **Local Diagnostic Log Exporter:** Added zero-telemetry rotating diagnostic loggers (`apppc-rs/src/diagnostics.rs`, `DiagnosticLogger.kt`) with secret/passphrase redaction and user-triggered file export.

### Changed & Fixed
- **Dictionary & Curriculum Cleanup (Strict Open-License Default):**
  - `data/dict_core.json.gz` (2,741.7 KB, 23,000 entries): eliminated all 203 duplicate-case glosses, fixed EN/CSV/POS leaks, and raised JP+VI example coverage to **100.0% (23,000/23,000)** using strict open-license sources + MIT `data/cleanroom_vi_overrides.json.gz` (1,070.9 KB, excluded from Android APK/AAB runtime assets). Enforced SHA-256 + `entryCount` `*.provenance.json` sidecar verification; removed `vanvuvuong/hanviet.json`, `jdict`, and `javidic` completely.
  - `data/vocab_data.json.gz` (812.0 KB, 7,115 entries / 238 lessons): rebuilt `hanvietMap` (10,008 entries) purely from MIT `neko_kanji`, `kanjidic_vn`, and `hanviet_overrides` (zero `hanviet.json`/`vanvuvuong`), fixed Ateji notes (incl. `饂飩` keeping `うどん`) and `投入` gloss while preserving exact 807 N3 IDs (SHA-256 `f1b8d98fdfbe41e018099d4501537abe95b8482d30f92640948ffa08f68b965a`).
  - `data/kanji_joyo.json.gz` (927.8 KB, 2,136 Jōyō Kanji): verified 100% `orme-jp` `meaningVi`, 100% MIT Hán Việt (`neko_kanji` / `hanviet_overrides` / `kanjidic_vn`), and 100% KanjiVG stroke paths.
  - Hardened `.github/workflows/{ci,release,security}.yml` (expression injection fixes, `if: always()` signing secret cleanup, pinned tool versions, `jarsigner -verify` for AAB, iOS `--regen-bindings` staleness check, `build-ios` tag-release gate), `packaging/windows/KotoJP.iss` (per-user writable install, required notices + `HuongDanSuDung.txt`), and Winget manifests.
  - Upgraded `kotojp-core/src/db/quiz.rs` with word-type/length tiered smart distractors and **96.56% (6,870/7,115)** `fill_blank` eligibility.
- **Native Rust `rodio` Audio & Cache (Windows):** Removed all PowerShell WPF MP3 spawning from `apppc-rs/src/tts_win.rs` in favor of in-process `rodio` (`set_speed 0.65–1.25`, instant cancel, headless CI safe), prioritized Windows **OneCore** Japanese voices before legacy `SPCAT_VOICES`, and added a 100 MB opt-in offline audio cache manager.
- **Core Concurrency, Seeding & macOS Fix:** Added read-only WAL `read_db` split in `kotojp-core`, `BulkImportGuard` Drop guard restoring `PRAGMA synchronous = NORMAL` across all 5 pack importers, and replaced the macOS `available_disk_space` stub with real `libc::statvfs` in `apppc-rs/src/updater/apply.rs`.

---

## [4.1.0] - 2026-12-27

### Added
- **Beginner UX, Kana & Interactive Grammar:**
  - Interactive **Bảng chữ cái** tab (`list_kana_chart`: 142 Hiragana/Katakana characters with Vietnamese mnemonics, audio, and mini-quiz).
  - Grammar mastery tracking (`grammar_progress` SQLite table with LWW backup/sync merge), live search on PC/Android/iOS, and Grammar Quiz (`generate_grammar_quiz`).
  - Target JLPT onboarding selector (`BEGINNER` / `N5`–`N1` / `ALL`), fixed Day-0 Hero banner, JLPT filter chips across Search and Practice, and grouped 237-lesson picker.
  - Custom daily reminder time picker (`reminder_hour:reminder_minute`) on Android & iOS, automatic `.kotojp` backup to a user-chosen cloud-synced folder, 1-tap Anki `.tsv` export (`export_anki_tsv`), Windows `ms-settings:speech` shortcut + opt-in cached online TTS fallback (off by default), and passive daily update check.
- **macOS & iOS Support (CI-built):**
  - Added macOS desktop host (`apppc-rs/src/platform_macos.rs`, `tts_macos.rs` using built-in `say`, `ifconfig` LAN IP discovery, `.dmg` packager `scripts/package-macos-dmg.sh`). Global hotkey and online TTS fallback toggle are hidden on macOS where they are not used.
  - Added SwiftUI iOS client (`appios-swift/`, `project.yml`, `build-xcframework.sh`, WidgetKit, `AVSpeechSynthesizer`, TLS-pinned QR LAN sync, iCloud Drive backup/Anki export, XCTest). *Requires macOS CI runner for `xcodebuild`.*
- **Packaging & Tooling:**
  - Added Inno Setup script (`packaging/windows/KotoJP.iss`), Winget manifests (`packaging/winget/`), Play Store / App Store Fastlane metadata, `scripts/requirements-dev.txt`, and CI/Release jobs for macOS & iOS.

### Changed & Fixed
- **Data Pack Cleanup (`data/*.json.gz`):**
  - `vocab_data.json.gz` (811.4 KB): **7,115 entries across 237 thematic lessons (`1..237`)** (N5: 666/`1..27`, N4: 601/`28..50`, N3: 807/`51..70` preserving exact IDs, N2: 1,737/`71..131`, N1: 3,304/`132..237`); removed robotic `"Từ vựng N*"` notes.
  - Fixed Hán Việt overrides (`会 → HỘI`, `会社 → HỘI XÃ`, `社会 → XÃ HỘI`, etc.), fixed Katakana noun POS mislabels, normalized all 4 packs to Unicode NFC (`0` NFD), fixed mistranslations (`愚図愚図`, `お愛想お願いします`, `マイナス`), tightened Vietnamese word-boundary theme rules (`い` stomach, `亜科` subfamily), and merged split date/weekday furigana segments for cleaner Romaji (`金曜日` → `kinyoubi`, `誕生日` → `tanjoubi`, `十一月十日` → `juuichigatsu tooka`).
  - `dict_core.json.gz` (1,913.4 KB, 23,000 entries, 8,788 JP+VI examples), `kanji_joyo.json.gz` (927.7 KB, 2,136 KanjiVG), `grammar_n5_n1.json.gz` (22.0 KB, 150 patterns).
- **Code Audit & Bugfixes:** Fixed core quiz 1k-word truncation, FSRS NaN/Inf guards, irregular conjugation/deinflection rules, backup `undo_stack`/canonical-vocab safety, `dict_fts` migration repopulation, Win32 clipboard `GlobalSize` bounds, TTS spawn error handling, updater shutdown timing & Zip-Slip symlink/ADS checks, LAN sync `OsRng`/timeouts/4xx fail-fast, Android camera `rowStride`/lifecycle & ViewModel concurrency, and iOS 16 `.fileExporter` conflict.
- **Release Tooling & Docs:** Updated `scripts/bump-version.py` (`--set-version`, `tokens.json`, `project.yml`, Winget YAMLs), `scripts/sign-release-manifest.py` (optional `--windows-installer`, `--macos-dmg`, `--ios-ipa`), and toned down docs for `v4.1.0`.

---

## [4.0.0] - 2026-12-26

### Added
- **Unified Full-Color Brand Icon (PC Inside/Outside ↔ Android):** Removed mismatched translucent sheen and aligned Torii + Sakura geometry (`1.35x` optical zoom matching Android Adaptive Icon crop) across `shared-design/app-icon.svg`, `apppc-rs/icons/icon.ico`, `shared-design/icons/app-icon.png` (rendered natively via `gpui::img` in PC TitleBar), and `appandroid-kt/.../drawable/ic_brand_badge.xml` (TopAppBar). Added Win32 `SetCurrentProcessExplicitAppUserModelID("vn.kotojp.desktop")`, `EnumThreadWindows`, `WM_SETICON` (`ICON_SMALL`/`ICON_BIG`/`ICON_SMALL2`), and `SetClassLongPtrW` (`GCLP_HICON`/`GCLP_HICONSM`) with delayed post-frame binding.
- **1-Tap Offline QR Code LAN Sync (2-Way, AES-256-GCM):** Added `kotojp-core/src/sync.rs` (gzip + AES-256-GCM with AAD), `apppc-rs/src/lan_sync.rs` (ephemeral Tokio HTTP LAN host + `qrcode` matrix + 3-minute timeout), native GPUI QR renderer (`koto_qr_matrix`), Android CameraX + ZXing pure-offline QR scanner (`QrScannerSheet.kt`), and `LanSyncClient.kt` (RFC1918 private-IP enforcement + multi-IP fallback + manual entry tab). Syncs FSRS cards, review logs, favorites, settings, mined custom words, and personal notes in `<1s`.
- **Extended 100% Offline Dictionary (23,000 Words + 2,136 Jōyō Kanji):** Added reproducible `scripts/build-dictionary-pack.py` generating `data/dict_core.json.gz` (1.23 MB: 807 curated N3 + 22,193 JMdict Common words with 17,182 Kanjium pitch accents & 577 Gairaigo origins) and `data/kanji_joyo.json.gz` (91 KB: 2,136 Jōyō Kanji with 1,900 Hán Việt readings, On/Kun, radicals, strokes, JLPT).
- **Latin Lookup, Live Romaji IME, Deinflection & Conjugation Engine:** Added `romaji.rs`, `deinflect.rs`, and `conjugate.rs` supporting Romaji, accent-stripped Vietnamese, English, Gairaigo loanword origin, recursive verb/adjective deinflection (e.g. `tabenakatta` → `食べる`), and 10-form conjugation tables with per-row TTS.
- **Quick Dictionary 2.0 (PC & Android):** Upgraded PC Spotlight into a 2-pane live dictionary popup (deinflection banner, history, Pitch Accent contour, Kanji breakdown, `+ Thêm vào SRS`) plus zero-polling Win32 global hotkey `Ctrl+Shift+J` reading short clipboard text. Added Android `QuickLookupActivity` (`ACTION_PROCESS_TEXT` "Tra KotoJP" & `ACTION_SEND`) and TopAppBar quick-search button.
- **Active Recall Typing Mode, Mine-to-SRS, Personal Notes & SRS Forecast:** Added 3rd Practice mode (**Gõ đáp án** with live Romaji→Hiragana conversion into FSRS v5), `lesson = 0` ("Từ của tôi") mining, QR-synced personal notes, 14-day SRS Review Forecast chart, Card Maturity stacked bar, FSRS retention target (`85% / 90% / 95%`), new cards/day cap, and auto-speak toggle.
- **6 New Unified UI Icons:** Added `qr-code`, `keyboard`, `history`, `plus`, `edit`, and `kanji` across `shared-design/icons/*.svg` and Android VectorDrawables (`32` total).

---

## [3.1.0] - 2026-12-25

### Added
- **Flashcard Undo (`Hoàn tác`):** Added session `undo_stack` in `kotojp-core` (`can_undo_review`, `clear_review_undo`, `undo_last_review`) preserving favorite toggles, wired to UI buttons on both PC & Android plus `Z` / `Backspace` shortcuts on Windows.
- **Quiz Integrated With Progress & SRS:** Added `submit_quiz_answer` in `kotojp-core` so every **Trắc nghiệm** answer (correct → `Good`, wrong → `Again`) counts toward daily goal, streak, 30-day heatmap, and review scheduling without interfering with the flashcard undo stack.
- **Cross-Device Favorite Timestamp Sync:** Added `favorite_updated_at` column migration and timestamp-based conflict resolution in `import_backup_json` so both favorites and unfavorites propagate cleanly between PC and Android.
- **Unified 26-Icon System & Brand Emblem Sync:** Added 7 new vector icons (`app-mark`, `speaker-slow`, `sparkles`, `target`, `undo`, `quiz`, `chevron-down`) in `shared-design/generate_icons.py` with a pure-Python stdlib PNG/ICO renderer fallback (no Pillow required). Synced `ic_ui_app_mark` across Android TopAppBar, Glance Widget, and notifications.
- **Warm Persistent Windows TTS Worker:** Replaced cold per-click `powershell.exe` spawning with a single persistent hidden `System.Speech` worker receiving `rate|base64(utf8)` payloads over stdin (`<20ms` repeat latency, instant cancel-on-reclick) and emitting a friendly dismissible notice when no Japanese voice pack is installed.
- **Exported `VOCAB_DATASET_VERSION`:** Single source of truth dataset version (`2026-12-25-v3.1.0`) exported from `kotojp-core` via UniFFI for both PC and Android.

### Changed
- **Curated Pure JLPT N3 Dataset (`data/vocab_data.json`):** Streamlined to **807 unique pure-N3 words across 20 sequential lessons (`Bài 1 → Bài 20`)**: removed 10 stray N4/N5 entries and 7 duplicate kanji entries, merged tiny lessons + added 17 core N3 compound verbs, stripped redundant `"Bài XX - "` prefixes, filled **100%** of `exampleJp`, `exampleRomaji`, `exampleVi`, and `note`, and fixed romanization typos while preserving all 790 retained word IDs.
- **Consumer-Friendly Vietnamese UI (PC & Android):** Removed technical jargon (`FSRS v5`, `Ed25519`, `SHA-256`, `GitHub`, `.kotojp`, `1.0x`/`0.7x`, `90%`, `UAC`, `manifest`, `APK`, raw paths, Romaji filter chip on PC Dictionary, and duplicate sidebar version footer) in favor of plain learner-friendly Vietnamese copy. Moved PC keyboard shortcuts into hover tooltips and unified the Romaji toggle in **Thống kê → Cài đặt học tập**.
- **Performance & Schema Hygiene:** Eliminated N+1 SQL `julianday` loop in `get_dashboard_stats()` using pure-Rust `parse_ymd_to_days()`, and removed unused `pitch_accent` / `furigana_json` columns from fresh SQLite schemas.
- **Documentation & Packaging:** Added direct latest-release download buttons and logo header to `README.md`, download links to `docs/USER_GUIDE_VI.md`, updated `docs/ARCHITECTURE.md` to v3.1.0, and updated `scripts/package-windows-zip.py` quick guide (`20 bài`, clean consumer copy).

### Fixed
- **GPUI Brand Mark & Windows Taskbar Icon:** Fixed the solid-square `APP_MARK` alpha-mask tinting bug in GPUI 0.3 by switching to a transparent 24×24 `app-mark.svg` silhouette; pinned Win32 icon resource ID `"1"` in `apppc-rs/build.rs` and bound `WM_SETICON` on the active window (`std::ptr::without_provenance::<u16>(1)`).
- **Automated Quality Invariants:** Updated Rust core tests (14 tests), headless GPUI E2E tests (7 tests), and Android unit tests (checking all 26 vector drawables and 807-word dataset invariants).

---

## [3.0.0] - 2026-12-24

### Added
- **Zen-Clean UX/UI Overhaul (1:1 PC GPUI 0.3 & Android Jetpack Compose):**
  - Eliminated duplicate KPIs, headers, and heatmaps: **Hôm nay** now centers on 1 Hero card + 1 primary CTA + 3 KPI cards + smart lesson suggestions; **Thống kê** owns the sole 30-day heatmap, clickable Leech words, Study Settings (`Mục tiêu ngày`, `Romaji`, Android `Nhắc ôn hàng ngày`), `.kotojp` Backup & Restore, and Ed25519 Updater.
  - Added full **4-mode Quiz parity** (`Chọn nghĩa`, `Chọn cách đọc`, `Nghe hiểu` with auto-play TTS, `Điền vào câu`) + lesson filter on both PC and Android, plus keyboard shortcuts (`1–4`, `Enter`/`Space`) on PC and `↑`/`↓` navigation in Spotlight (`Ctrl+K`).
  - Added free-practice fallback (`get_lesson_practice_cards`) so **Ôn lại bài** always opens cards even when `due == 0`.
  - Restored streamlined **`.kotojp` Backup & Restore** (native `rfd` dialogs on Windows, SAF on Android) with favorite-safe transaction merge.
- **Single Source of Truth Dataset:** Consolidated `vocab_data.json` (807 words, 22 lessons) into `data/vocab_data.json`, shared by both Rust embedding and Android Gradle `assets.srcDirs`.

### Fixed
- **Critical Android Bugs & Dark Mode WCAG:**
  - Fixed Flashcard session hijacking and every-2nd-card skipping after rating/favorite taps; fixed Dictionary filter wiping & stale bottom-sheet state; added 150ms debounced/cancellable search.
  - Fixed Dark Mode primary button contrast (**2.98:1 → 6.29:1 AA+**) and dynamic light/dark system bar icons.
  - Fixed `KotoJpCore` native handle leaks, swallowed `CancellationException`, missing `POST_NOTIFICATIONS` permission check, widget refresh after reviews, narrow-screen 2×2 FSRS buttons, `Quiz` initial `0/0` flash, and `UpdateVerifier`/`ApkInstaller` `versionCode` alignment.
- **Core Engine (`kotojp-core`) Hardening:**
  - Fixed FSRS v5 `Review` branch to use pre-update `D`, fractional `elapsed_days`, `saturating_add` overflow guards, realistic `>= 14` day auto-mastered threshold, and rounded month interval formatting.
  - Fixed **35-day streak truncation** (now unlimited accurate calendar streak via grouped SQL), **Quiz 700-word cutoff** (now all 807 words with deduplicated options and non-leaking `fill_blank`), `toggle_mastered` SRS fields, Katakana↔Hiragana & NFD diacritic/macron search, escaped `%`/`_` wildcards, `0.0%` retention when no logs exist, and `PRAGMA busy_timeout = 5000`.
- **Windows Desktop (`apppc-rs`) Security & Reliability:**
  - Eliminated PowerShell TTS string-interpolation injection by passing text/rate via environment variables; fixed shutdown/zombie child race.
  - Fixed elevated UAC updater path quoting on paths with spaces (`C:\Program Files\...`), UAC cancel handling, non-elevated relaunch, `--self-test` pipe deadlock (`Stdio::null()` + `wait()`), in-flight lock, filename traversal check, `api.github.com/repos/` allowlist, disk checks on target drive, WAL/SHM legacy DB migration, and native Win32 error dialog on startup failure.
- **CI/CD & Scripts:**
  - Fixed `sign-windows.ps1` ignoring `signtool verify` exit code, `generate-android-keystore.sh` SIGPIPE, `release.yml` concurrency + `updater-metadata` worktree + `env:` passing, and updated `package-windows-zip.py` / `bump-version.py` for v3.0.0.

### Removed
- Permanently removed dead modules, scripts, icons, dependencies, and duplicate datasets from pre-v2.8 features (`kanji.rs`, `confusables.rs`, `sync.rs`, `kotojp-core/data/`, `appandroid-kt/app/src/main/assets/`, 6 unused PC tray/Tauri icons, 9 unused SVGs/drawables, `extract_soumatome.py`, `build_kanji_dataset.py`, `open-lan-sync-firewall.ps1`, `navigation-compose`, `glance-material3`, and ~1,000+ lines of dead UI state/components).

---

## [2.8.0] - 2026-12-23

### Added
- **206 New N3 Vocabulary Words (`601 → 807` words, `22` lessons):**
  - Added vocabulary extracted from textbook photos across **Bài 31** (38), **Bài 33** (30), **Bài 34** (21), **Bài 35** (25), **Bài 36** (7, right page), **Bài 37** (3, right page), **Bài 39** (38), and **Bài 40** (44) in both `vocab_data.json` and Android `assets/vocab_data.json`.
  - Auto-upgrades existing SQLite databases to dataset version `2026-12-23-v2.8.0` on startup (`INSERT OR IGNORE`) while preserving all user FSRS review progress.

### Changed
- **Streamlined PC Desktop (`kotojp-ui`) & Android (`appandroid-kt`) UI:**
  - Removed non-core/cluttered features (offline AI assistant, Kanji N3 tab/writing/handwriting, confusable pairs, pitch accent/12-form conjugation bloat, typing mode, LAN Wi-Fi sync, and manual backup/restore).
  - Retained **100% of the Ed25519 GitHub Auto-Updater** (`HoangPhuc-P/kotojp-releases`) along with core learning flows: Vocab Dictionary, 22 Lessons, Flashcard SRS (shuffle, Furigana/Kanji/Meaning/Hán Việt toggles, VN-JP/JP-VN direction), Quiz, and Stats/Leech Words.

### Fixed
- **Backward-Compatible Android Auto-Update Manifest (`.github/workflows/release.yml`):**
  - Restored `manifest.json` and `manifest.json.sig` in GitHub Release Assets alongside the `updater-metadata` branch so older Android builds (`v2.4.0`–`v2.6.0`) no longer fail with *"thiếu manifest.json hoặc chữ ký số manifest.json.sig"* when checking for updates.

---

## [2.7.0] - 2026-12-16

### Fixed
- **GPUI Scrollbars & Responsive Multi-Viewport PC Layout (`kotojp-ui`):**
  - Enabled always-visible high-contrast scrollbars (`ScrollbarMode::Always` with crisp track/thumb contrast in Light & Dark modes) across `Theme::update`, and fixed `.overflow_y_scrollbar().id(...)` wiring + bounded `.flex_1().min_h(0).overflow_hidden()` containers so each tab and pane scrolls independently without pushing siblings off-screen.
  - Added vertical scrollbar to **Hỏi nhanh ngữ pháp** (`dict-assistant-scroll`) and **Gợi ý vẽ tay** (`hw-candidates-scroll`), and added padding clearance so scrollbars never overlap text or buttons.
  - Made every screen & modal responsive (`Home` 1/2/4-col KPI & 1/2/3-col lessons, `Dictionary` fluid split + truncated lesson selector + collapsible confusable comparison cards, `Practice` flexible Flashcard height & 2×2 FSRS buttons + single-column Quiz/Writing on narrow windows, `Courses` dynamic 1..3-col lessons & 3..8-col Kanji tiles, `Stats` 2-col -> 1-col collapse, flexible modals), verified at `1280×800`, `960×680`, and `780×580` in `flow_17` & `flow_18`.

### Changed
- **Zero Background Tasks / Clean Exit (`apppc-rs`):**
  - Completely removed System Tray (`tray-icon`, `muda`) and OS-wide global hotkey (`global-hotkey`) along with `Box::leak` and 60ms background polling loops.
  - Configured `QuitMode::LastWindowClosed` + `cx.on_app_quit(...)` cleanup and converted the Tokio runtime, TTS worker, and UI wakeup signal (`async-channel`) to lazy / event-driven execution (`0%` idle CPU, zero lingering background processes on exit). In-app `Ctrl+K` / `Ctrl+Shift+J` Spotlight shortcuts remain active.
- **Clean Portable Windows ZIP & Slim 2-Asset Releases (`scripts/package-windows-zip.py`, `.github/workflows/release.yml`, Auto-Updater):**
  - Packaged Windows desktop releases as **`KotoJP-windows-x64.zip`** extracting into a tidy `KotoJP/` folder (`KotoJP.exe`, `HuongDanSuDung.txt`, `open-lan-sync-firewall.ps1`, `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt`).
  - Slimmed public GitHub Release Assets down to **ONLY 2 clear downloads** (`KotoJP-windows-x64.zip` and `KotoJP-android.apk`); kept `KotoJP-android.aab` strictly as a CI Play Store build artifact and published signed `manifest.json` + `.sig` metadata on a dedicated `updater-metadata` branch (`raw.githubusercontent.com/<repo>/updater-metadata/`).
  - Upgraded both PC (`updater.rs` with pure-Rust `zip`, Zip-Slip/zip-bomb protection, PE + `--self-test` verification, and atomic `.bak` rollback) and Android (`UpdateVerifier.kt` + `GithubAppUpdater.kt`) to verify Ed25519 manifests from `updater-metadata` (with Release asset fallback).

---

## [2.6.0] - 2026-12-15

### Added
- **GPUI 0.3 Native Desktop UI (`kotojp-ui` + `apppc-rs`):**
  - Migrated PC Desktop UI from `egui` (`eframe` + `glow`) to **`gpui 0.3.0`** + **`gpui_platform 0.3.0`** + **`gpui-component 1.0.0`**, rendered natively with Windows Direct3D 11 shaders and DirectWrite text shaping.
  - Added integrated `TitleBar` + `Root` window chrome (eliminating duplicate app title in the sidebar corner), 224px sidebar across 5 unified tabs (`Hôm nay`, `Tra cứu`, `Luyện tập`, `Khóa học`, `Thống kê`), IME-aware `InputState` controls, `KotoAssets` (`AssetSource`) serving all 28+ SVG icons, and GPU `canvas` + `PathBuilder` rendering for Pitch Accent contours and 60fps KanjiVG stroke playback/drawing.
- **Full 16-Scenario E2E GPUI UX/UI Test Suite (`kotojp-ui/tests/e2e_ux_flows.rs`):**
  - Automated `#[gpui::test]` coverage from basic to detailed user flows: first-run daily goal onboarding, 5-tab rendering + DirectWrite VN/JP glyphs + SVG loading, Light/Dark theme persistence, FTS5 multi-mode search, filters/toggles/TTS `1.0x`/`0.7x`, confusable pairs & offline assistant, handwriting lookup modal, Kanji click-to-write cross-navigation, full FSRS Flashcard cycle + shortcuts, all 4 Quiz modes, live Romaji->Kana IME typing, KanjiVG stroke scoring + animation, Courses & Kanji N3 cross-navigation, Leech review + LAN Wi-Fi sync events, `.kotojp` Backup/Restore + Ed25519 Auto-Updater state machine, and Spotlight (`Ctrl+Shift+J` / `Ctrl+K` / `Esc`).

### Changed
- **WCAG 2.1 AA+/AAA High-Contrast Design System (PC ↔ Android 1:1):**
  - Upgraded [shared-design/tokens.json](shared-design/tokens.json) (`schemaVersion: 2`) for sharp Light/Dark surface separation, `>= 7.0:1` primary/secondary text contrast, `>= 5.5:1` interactive semantic pills/buttons, and `>= 3.5:1`–`4.5:1` crisp borders.
  - Synchronized PC ([theme.rs](kotojp-ui/src/theme.rs)) and Android Jetpack Compose ([Theme.kt](appandroid-kt/app/src/main/java/vn/kotojp/app/ui/theme/Theme.kt), `LocalKotoColors`, full-opacity `kotoCardBorder()`, high-contrast FSRS `OutlinedButton`s, and updated screens), enforced by automated WCAG contrast tests in both Rust and Kotlin (`KotoJpUnitTest`).

---

## [2.5.0] - 2026-12-14

### Added
- **Pure Rust `egui` (`eframe` + `glow`) Desktop UI (`kotojp-ui` + `apppc-rs`):**
  - Replaced Tauri v2, WebView2, and HTML/CSS/JS frontend with a native Rust `egui` UI rendered via `eframe` (`Renderer::Glow`, 4x multisampling).
  - Embedded SIL OFL fonts (**Be Vietnam Pro** + **Noto Sans JP**) with calibrated `FontTweak` baseline alignment, 30 native vector icons painted directly on `egui::Painter`, floating scrollbars, centered Furigana ruby rendering, Pitch Accent charts with beginner explanations, and interactive KanjiVG stroke playback animation.
  - Added `--self-test` verification for embedded Vietnamese/Japanese glyph coverage and headless rendering across all 5 tabs at both Desktop (`1280x800`) and Mobile (`390x844`) viewports.
- **Beginner-Friendly UX & 1:1 PC ↔ Android Unification:**
  - Removed the duplicate corner brand/app title block in the Desktop sidebar and Android `Hôm nay` TopAppBar.
  - Unified all 5 tabs (`Hôm nay`, `Tra cứu`, `Luyện tập`, `Khóa học`, `Thống kê`) and simplified technical jargon into learner-friendly Vietnamese copy (`Từ điển`, `Dễ nhầm`, `Hỏi nhanh`, `Thẻ ghi nhớ`, `Trắc nghiệm`, `Gõ tiếng Nhật`, `Tập viết Kanji`, `Quên rồi / Hơi khó / Nhớ tốt / Quá dễ`, `Từ hay quên` with 1-click practice, `Sao lưu tiến độ`).
  - Added first-run daily goal onboarding (`10 / 20 / 30` cards/day), `Romaji` visibility toggle, and clickable Furigana Kanji jump-to-write.

### Changed
- **Complete Rebrand (`nihongo` → `kotojp`):**
  - Renamed Rust core crate `nihongo-core` → `kotojp-core` (`KotoJpCore`, `KotoJpError`), desktop binary `kotojp-desktop`, Android package `com.nihongo.app` → `vn.kotojp.app` (`KotoJpViewModel`, `KotoJpWidget`, regenerated `uniffi.kotojp_core`), and backup format `.kotojp`.
  - Added automatic zero-data-loss database migration (`nihongo_data/nihongo.db` → `kotojp_data/kotojp.db` on Windows; `nihongo.db` → `kotojp.db` on Android).

---

## [2.4.0] - 2026-12-14

### Added
- **Zero-Input 1-Click Signed Auto-Updater (PC & Android):**
  - Centralized `release.config.json` injecting repository (`HoangPhuc-P/kotojp-releases`) and Ed25519 public key at build time for both desktop and Android.
  - PC (`apppc-rs`): Added `src-tauri/src/updater.rs` with `reqwest` (rustls), ETag caching, HTTPS GitHub host allowlist, Ed25519 manifest signature verification, SemVer anti-downgrade, disk space check, SHA-256 + PE validation, `--self-test` preflight on the downloaded executable, and atomic PowerShell swap with `.bak` automatic rollback.
  - Android (`appandroid-kt`): Added `UpdateVerifier.kt`, `ApkInstaller.kt`, and rewrote `GithubAppUpdater.kt` with Ed25519 signature verification, streaming SHA-256 check, anti-downgrade, `StatFs` free space check, ABI/minSdk check, and installed signing-certificate pinning.
  - Minimal 1-click **Cập nhật ứng dụng** UI card on both platforms (no manual repo/token fields).
- **Signing & Release Tooling (`scripts/`):**
  - Added `scripts/generate-update-keypair.py`, `scripts/sign-release-manifest.py`, `scripts/bump-version.py`, and `scripts/open-lan-sync-firewall.ps1`.
- **Production CI/CD & Repository Standards:**
  - Upgraded `.github/workflows/ci.yml` (`repo-hygiene`, `python-scripts`, `rust-core`, `desktop-windows`, `android-kt`), `.github/workflows/release.yml` (fail-fast secret & tag validation, `apksigner verify`, Authenticode signing, Ed25519 signed `manifest.json` & `SHA256SUMS.txt`), and added `.github/workflows/security.yml`, `.github/dependabot.yml`, and `.github/CODEOWNERS`.

### Removed
- Removed developer GitHub PAT / APK build / Wi-Fi APK OTA UI and commands from the end-user PC and Android apps (`WifiAppUpdater.kt`, `appandroid-kt/cap_nhat_wifi.bat`, `apppc-rs/mo_cong_firewall_wifi.bat`).

---

## [2.3.0] - 2026-04-01

### Added
- Repository-wide licensing (`MIT` + `THIRD_PARTY_NOTICES.md` covering KanjiVG CC BY-SA 3.0, kanji-data MIT, FSRS v5 MIT, and vendored dependencies).
- Android release signing configuration in `appandroid-kt/app/build.gradle.kts`, `proguard-rules.pro`, `keystore.properties.example`, Gradle Wrapper (`8.11.1`), and keystore generation scripts (`scripts/generate-android-keystore.*`).
- Windows Authenticode signing helper (`scripts/sign-windows.ps1`) and Tauri bundle metadata in `apppc-rs/src-tauri/tauri.conf.json`.
- GitHub Actions CI & Release workflows, issue/PR templates, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, and `docs/`.

### Changed
- Archived v1 prototypes (`apppc/` and `appandroid/`) under `legacy/` and updated legacy progress auto-import paths in `apppc-rs/src-tauri/src/lib.rs`.
- Resolved `cargo clippy --all-targets -- -D warnings` lints and applied `cargo fmt` across `nihongo-core` and `apppc-rs`.

---

## [2.1.0] - 2026-04-01

### Added
- **Shared Rust Core (`nihongo-core`):** SQLite FTS5 instant search, FSRS v5 scheduler, Romaji IME, Furigana parser, Pitch Accent analyzer, 12-form verb/adjective conjugation, 741 Kanji dataset with KanjiVG stroke paths, handwriting recognizer, 20+ confusable pairs, and LAN Wi-Fi two-way sync.
- **KotoJP Studio (`apppc-rs`):** Tauri v2 desktop app with 5 synchronized views, system tray, `Ctrl+Shift+J` global spotlight shortcut, offline Windows SAPI TTS, and standalone vendored `WebView2Loader.dll` (`--self-test` verified).
- **KotoJP Android (`appandroid-kt`):** Native Kotlin + Jetpack Compose Material 3 app with UniFFI `.so` (`arm64-v8a`, `x86_64`), Glance Home Widget, WorkManager SRS reminders, and Android TTS.
- **Unified Design System (`shared-design`):** Single source of truth for Aizome Indigo & Sakura Coral tokens and cross-platform vector/adaptive icons.

---

## [1.0.0] - Legacy Prototypes

- Initial standalone C# WPF prototype (`legacy/apppc/`) and Java `WebView` Android prototype (`legacy/appandroid/`).
