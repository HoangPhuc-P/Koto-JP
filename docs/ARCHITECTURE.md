# Kiến trúc kỹ thuật KotoJP (v4.6.0)

KotoJP áp dụng kiến trúc **dùng chung lõi, giao diện bản địa** (100% mã nguồn mở miễn phí, phát hành trực tiếp qua GitHub): toàn bộ nghiệp vụ, lưu trữ SQLite, chuẩn hóa tìm kiếm tiếng Nhật, thuật toán lặp lại ngắt quãng (**FSRS v5 cho từ vựng, ngữ pháp & Kanji**), bảng chữ cái Kana, đọc hiểu Dokkai, thi thử JLPT (`exam_history`) & bài kiểm tra xếp lớp, chấm điểm nét vẽ KanjiVG, xuất Anki `.tsv`, tạo đề trắc nghiệm và gộp sao lưu 2 chiều có mã hóa `.kotojp`/`.kotojp.enc` đều nằm gọn trong 1 crate Rust (`kotojp-core`), được sử dụng gốc trên cả **Windows**, **macOS**, **Android** và **iOS**.

---

## 1. Lõi dùng chung (`kotojp-core/`)

| Mô-đun | Tệp | Trách nhiệm |
| :--- | :--- | :--- |
| **Cơ sở dữ liệu & Tìm kiếm (tách đọc/ghi WAL)** | `src/db/` (`mod.rs`, `vocab.rs`, `dict.rs`, `grammar.rs`, `reading.rs`, `kanji_srs.rs`, `exam.rs`, `srs.rs`, `quiz.rs`, `backup/{mod,codec,merge}.rs`) | SQLite nhúng (`WAL`, `busy_timeout = 5000`, `rusqlite 0.44.0` / `libsqlite3-sys 0.41.0`) kèm kết nối chỉ-đọc riêng (`SQLITE_OPEN_READ_ONLY \| SQLITE_OPEN_NO_MUTEX`, `query_only = ON`, fallback `:memory:`). Nạp dữ liệu hàng loạt qua `BulkImportGuard`. Chứa 23.000 mục từ điển, 2.136 Kanji Jōyō có nhãn JLPT (**`kanji_srs`**, **`kanji_review_logs`**), 450 mẫu ngữ pháp (`grammar_srs`, `grammar_review_logs`, 450/450 `blank_prompt_jp`), 50 bài Dokkai (`reading_entries`, `reading_progress`), **`exam_history`**, `custom_vocab` (`lesson = 0`), `user_notes`, `search_history`, dự báo ôn tập 14 ngày, thống kê mức độ thành thạo, `undo_stack`, khiên Streak Freeze, `export_anki_tsv` và `SYNCABLE_SETTINGS`. |
| **Sao lưu mô-đun & Đồng bộ LWW** | `src/db/backup/{mod.rs, codec.rs, merge.rs}` | `mod.rs`: cấu trúc dữ liệu (`BackupPayload`, `BackupKanjiSrs`, `BackupKanjiReviewLog`, `BackupExamHistory`, ...) & `merge_cloud_backup_and_export`. `codec.rs`: đóng/mở phong bì `KOTOENC2:` (PBKDF2-HMAC-SHA256 600k vòng + AES-256-GCM) / `KOTOENC1:` / gzip. `merge.rs`: gộp 2 chiều LWW trên SQLite cho toàn bộ bảng kể cả `kanji_srs`, `kanji_review_logs` và `exam_history` (tương thích ngược qua `#[serde(default)]`). |
| **Kanji FSRS v5** | `src/db/kanji_srs.rs` | `kanji_due_count`, `get_due_kanji_cards`, `list_kanji_by_level`, `submit_kanji_review` (lập lịch FSRS v5, lưu điểm nét cao nhất `best_stroke_score`, ghi log vào thống kê ngày/streak/heatmap/tỷ lệ nhớ). |
| **Thi thử JLPT & Xếp lớp** | `src/db/exam.rs` | Kho câu hỏi tách riêng cho từng cấp N5–N1 ở chế độ `quick` (20 câu / 900s) và `full` (40 câu / 2100s), nhãn nghe minh bạch **`"Nghe hiểu · TTS (聴解)"`**, ưu tiên câu ví dụ đầy đủ `example_jp`, tự động lưu vào **`exam_history`** (`record_exam_history`, `grade_jlpt_mock_exam`, `get_exam_history`), cùng bài xếp lớp 10 câu (`BEGINNER`..`N1`). |
| **Chấm điểm nét viết KanjiVG** | `src/kanji_draw.rs` | Bộ đọc đường dẫn SVG thuần Rust (`M/L/H/V/C/S/Q/T/Z`) trên lưới 109×109, làm phẳng đường cong Bezier, lấy mẫu lại 24 điểm, loại bỏ thao tác chạm nhầm, phát hiện nét viết ngược, phản hồi tiếng Việt (`evaluate_kanji_stroke`). |
| **Dữ liệu bảng chữ cái Kana** | `src/kana.rs` | `list_kana_chart(script)` trả về 71 Hiragana, 71 Katakana hoặc đủ 142 `KanaItem` kèm Romaji, nhóm hàng và mẹo nhớ tiếng Việt. |
| **Xử lý tiếng Nhật & Mã hóa đồng bộ** | `src/romaji.rs`, `src/deinflect.rs`, `src/conjugate.rs`, `src/sync.rs` | Chuyển đổi trực tiếp Romaji → Hiragana (Hepburn/Kunrei), tách thể động từ/tính từ đệ quy, bảng chia 10 thể, nén gzip + mã hóa AES-256-GCM (`AAD = "kotojp-sync-v1"`) cho đồng bộ LAN QR. |
| **Thuật toán lặp lại ngắt quãng** | `src/fsrs.rs` | Bộ lập lịch FSRS v5 19 trọng số (`New`, `Learning`, `Review`, `Relearning`) dùng chung cho **Từ vựng, Ngữ pháp và Kanji**, tùy chỉnh tỷ lệ nhớ mục tiêu (`85% / 90% / 94%`), `elapsed_days` phân số và ngưỡng thành thạo `>= 14` ngày. |
| **Chuẩn hóa văn bản tiếng Nhật** | `src/japanese.rs` | Bỏ dấu tiếng Việt NFC/NFD và macron, chuẩn hóa Romaji, chuyển Katakana→Hiragana, phân tách Furigana theo okurigana/dấu ngoặc. |
| **Mô hình dữ liệu & Lỗi** | `src/models.rs`, `src/error.rs` | Các struct/enum UniFFI (`DailyPlanStatus` gồm `kanji_due`/`kanji_reviewed_today`, `KanjiCardEntry`, `ExamHistoryRecord`, `LevelProgressSummary`) và lỗi tiếng Việt dễ hiểu `KotoJpError`. |
| **Xuất UniFFI** | `src/lib.rs`, `src/bin/uniffi_bindgen.rs` | Sinh binding Kotlin (`uniffi.kotojp_core`) và Swift (`Sources/KotoJPCoreGenerated/`), đồng thời cung cấp `third_party_licenses_text()` và `privacy_policy_vi_text()`. |

### Các API UniFFI thêm mới / cập nhật trong v4.6.0
- Hàm tự do mới: `check_typing_answer(user_input, expected_kanji, expected_hiragana) -> bool` (chuẩn hóa dấu ngoặc `〔...〕`/`（...）`/`(...)`, nhiều nghĩa ngăn bởi `/`/`、` / `;`/`・`, chuyển đổi Katakana ↔ Hiragana & Romaji fallback dùng chung trên Desktop, Android và iOS).
- Phương thức mới trên `KotoJpCore`: `import_anki_tsv(tsv_content) -> Result<BackupImportResult, KotoJpError>` (giới hạn 16 MB / 10.000 dòng, bỏ qua dòng tiêu đề, khử trùng lặp `(kanji, hiragana)`, chèn vào `lesson = 0`).
- Mở rộng `undo_last_review()`: dùng `UndoTarget { Vocab, Kanji, Grammar }`, bảo toàn `is_mastered`/`mastered_updated_at` và ghi tombstone đơn điệu (`updated_at = now_unix_ms().max(cur_updated_at + 1)`), kết hợp thứ tự khóa LWW `srs_progress_key = (updated_at, reps, last_review, s_norm)` trong `backup/import.rs`.

### Các API UniFFI thêm mới / cập nhật trong v4.4.0
- Cập nhật struct: `DailyPlanStatus` (+`kanji_due`, `kanji_reviewed_today`)
- Struct mới: `KanjiCardEntry`, `ExamHistoryRecord`, `LevelProgressSummary`
- Phương thức mới trên `KotoJpCore`:
  - `get_level_progress_summary(jlpt_level)` & `get_all_level_progress()` (N5–N1, 5 trụ cột: từ vựng, Kanji, ngữ pháp, đọc hiểu, điểm thi thử cao nhất)
  - `get_daily_plan_status_for_level(jlpt_level)` (giữ nguyên hàm bọc `get_daily_plan_status()`)
  - `get_due_kanji_cards(jlpt_level, new_limit, total_limit)`, `list_kanji_by_level(jlpt_level, limit)`, `submit_kanji_review(kanji_char, rating, stroke_score, duration_ms)`
  - `grade_jlpt_mock_exam(level, preset, questions, selected_indices)` & `get_exam_history(jlpt_level, limit)` (`evaluate_jlpt_mock_exam` vẫn giữ và tự lưu vào `exam_history`)

### Bộ dữ liệu chuẩn duy nhất (v4.4.0 — `CC-BY-SA 4.0`)
- `data/vocab_data.json.gz` (**770.9 KB**, 789,354 B, sha256 `d1a1ded8f171...`) — **7.115 từ vựng N5–N1 qua 238 bài học song ngữ Nhật–Việt** (`N5: 666/27`, `N4: 601/23`, `N3: 807/20`, `N2: 1,737/61`, `N1: 3,304/107`), **100% `exampleRomaji`**, ghi chú thuần Việt thống nhất, 0 dòng mẫu rỗng, `hanvietMap` nguồn mở (10.008 mục).
- `data/dict_core.json.gz` (**2,715.8 KB**, 2,781,015 B, sha256 `7362717d442d...`) — **23.000 mục từ**, `100.0%` nghĩa tiếng Việt, `100.0%` ví dụ JP+VI, **0 dòng mẫu rỗng**, **18.068** pitch accent Kanjium, **452** nguồn gốc Gairaigo.
- `data/kanji_joyo.json.gz` (**927.3 KB**, 949,525 B, sha256 `83364736981f...`) — **2.136 Kanji Jōyō**, `100.0%` nghĩa Việt `orme-jp`, `100.0%` Hán Việt nguồn mở MIT, **2.136/2.136** nét vẽ KanjiVG, **2.136/2.136** gắn nhãn JLPT hợp lệ (`N5`: 79, `N4`: 166, `N3`: 367, `N2`: 367, `N1`: 1.157).
- `data/cleanroom_vi_overrides.json.gz` (**1,070.9 KB**, 1,096,599 B) — Lớp phủ `kotojp-cleanroom` dùng lúc biên dịch (`14.176` mục; loại khỏi tài nguyên runtime APK Android).
- `data/grammar_n5_n1.json.gz` (**70.3 KB**, 72,036 B) — **450 mẫu ngữ pháp N5–N1** (`N5: 80, N4: 85, N3: 105, N2: 100, N1: 80`), **450/450 (100.0%) `blankPromptJp`**.
- `data/reading_n5_n1.json.gz` (**120.5 KB**) — **120 bài đọc hiểu Dokkai** (`N5: 20, N4: 20, N3: 24, N2: 28, N1: 28`) và **317 câu hỏi trắc nghiệm**.
- Tổng 3 gói `vocab_data` + `dict_core` + `kanji_joyo`: **4.31 MB** (`4,519,894 B`). Toàn văn giấy phép được lưu tại `LICENSES/` và đóng gói kèm bản phát hành.

---

## 2. Giao diện Desktop Rust & Máy chủ cục bộ (`kotojp-ui/` + `apppc-rs/`)

- **Khung giao diện:** Thuần Rust **GPUI 0.3** (`gpui = "=0.3.0"`, `gpui_platform = "=0.3.0"`, `gpui-component = "1.0.0"`), dựng hình gốc bằng **Direct3D 11** trên Windows và **Metal** trên macOS.
- **Tách mô-đun màn hình & trạng thái (`kotojp-ui/src/`):**
  - `screens/courses/` chia thành `{mod, vocab, kanji, grammar, reading, kana}.rs` (trong đó `kanji.rs` tích hợp tập viết chấm điểm + ôn FSRS 4 mức).
  - `state/kanji.rs`, `screens/home.rs` (tiến độ theo cấp + nút chuyển nhanh `N5..N1`), `screens/practice/mock_exam.rs` (`"Nghe hiểu · TTS (聴解)"`, `grade_jlpt_mock_exam`) và `screens/stats.rs` (**Bản đồ làm chủ JLPT N5 → N1**, **Lịch sử Thi thử**, thiết lập VOICEVOX nội bộ).
- **Nền tảng Windows (`platform_win.rs`, `tts_win.rs`, `diagnostics.rs`):**
  - Đóng gói `KotoJP-windows-x64.zip`, bộ cài Inno Setup (`packaging/windows/KotoJP.iss`), **Winget** (`packaging/winget/`) và **Scoop** (`packaging/scoop/kotojp.json`). Đều kèm `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt` và `LICENSES/`.
  - **Giọng đọc chỉ cục bộ:** Mặc định **Windows OneCore / SAPI offline** + tùy chọn **VOICEVOX Engine nội bộ (`http://127.0.0.1:50021`)** phát WAV trực tiếp qua **`rodio`**.
- **Nền tảng macOS (`platform_macos.rs`, `tts_macos.rs`, `updater/apply.rs`):**
  - Đóng gói `KotoJP.app` / `KotoJP-macos.dmg` qua `scripts/package-macos-dmg.sh` và **Homebrew Cask** (`packaging/homebrew/kotojp.rb`).
  - Dùng giọng `say` bản địa, kiểm tra dung lượng đĩa bằng `libc::statvfs`, giải nén cập nhật bằng `zip 9.10.1`.
- **Đồng bộ LAN & Tự cập nhật dùng chung (`lan_sync.rs`, `updater/`):**
  - Máy chủ Tokio **TLS** tạm thời (`rcgen` + `tokio-rustls`, ghim dấu vân tay SHA-256 trong QR) + mã hóa AES-256-GCM 2 chiều cho cả 4 hệ điều hành.
  - Trình cập nhật Ed25519 kiểm tra các trường `windows` (kèm `exe_sha256` sau giải nén & ghi lỗi vào `update-apply.log` khi rollback), `android`, `macos_dmg`/`macos_arm64` (chấp nhận `arch: "universal"`/`"arm64"` trên Apple Silicon) và `ios_ipa`. Cả Windows/macOS/Android/iOS đều kiểm tra path-traversal chỉ trên `uri.path`/`rawPath` (cho phép `%2F` trong query redirect hợp lệ của GitHub CDN) và ưu tiên tải manifest từ nhánh `updater-metadata`.

---

## 3. Ứng dụng Android (`appandroid-kt/`)

- **1 APK GitHub duy nhất (không còn nhánh Store):** Đã gỡ `play`/`sideload` `productFlavors`, `src/play/`, `src/sideload/` và `fastlane/`. Bật `ENABLE_SELF_UPDATER = true`, đưa `net.i2p.crypto:eddsa` và `REQUEST_INSTALL_PACKAGES` thẳng vào `main`.
- **Tách controller & màn hình:**
  - `KotoJpViewModel.kt` (608 dòng) ủy quyền sang `PracticeController.kt`, `StudyContentController.kt`, `SyncBackupController.kt` và `UpdaterController.kt`.
  - `ui/screens/courses/` chia thành `{CoursesScreen, VocabCourseTab, KanjiCourseTab, GrammarCourseTab, ReadingCourseTab, KanaCourseTab}.kt`.
- **Tính năng & tương đồng N5–N1:** Bọc đủ 8 API UniFFI mới trong `KotoRepository.kt`; màn hình **Hôm nay** theo đúng cấp + chuyển nhanh `N5..N1`; tab **Kanji N5–N1** kèm `KanjiStrokeDiagram` (`onPracticeScore`) và ôn FSRS 4 mức; thi thử **`"Nghe hiểu · TTS (聴解)"`** + `gradeJlptMockExam`; Bản đồ làm chủ & `examHistory`; `QuickLookupActivity`, quét QR CameraX + ZXing, Glance Widget, `SrsReminderWorker`, đồng bộ Cloud 2 chiều SAF và xuất Anki `.tsv`.

---

## 4. Ứng dụng iOS (`appios-swift/`)

- **Phát hành không qua App Store:** Đã gỡ `fastlane/`; CI (`macos-15-intel`) xuất tệp chưa ký `KotoJP-ios-unsigned.ipa` cho **AltStore / SideStore / TrollStore**, hoặc tự biên dịch qua XcodeGen (`project.yml`) + `scripts/build-xcframework.sh` + binding Swift (`Sources/KotoJPCoreGenerated/`).
- **Tự cập nhật Ed25519 trên iOS:** Bổ sung `Sources/Services/GithubAppUpdater.swift` (dùng `CryptoKit.Curve25519.Signing.PublicKey`, kiểm tra allowlist chỉ trên `path`, chống hạ cấp phiên bản, ưu tiên nhánh `updater-metadata`) và `Sources/State/KotoViewModel+Updater.swift`, hiển thị trong `SettingsSyncView.swift` kèm nút mở AltStore/SideStore/GitHub Release.
- **Tách giao diện & tính năng:** Tách `Sources/Views/CoursesView.swift` → `Sources/Views/Courses/` và tách cài đặt/đồng bộ/Anki/cập nhật/giấy phép ra `Sources/Views/SettingsSyncView.swift` (mở từ nút bánh răng ⚙️ ở `StatsView`). Đồng bộ đầy đủ `CourseSegment.kanji`, `KanjiCourseView` + `KanjiStrokeView`, màn hình Hôm nay theo cấp, `gradeJlptMockExam`, Bản đồ làm chủ, `examHistory`, `AVSpeechSynthesizer`, `CloudFolderSyncManager` (iCloud Drive / Files), QR LAN TLS ghim dấu vân tay, `KotoJPWidget` và `KotoJPTests`.

---

## 5. Kiến trúc phát hành & tự cập nhật có chữ ký

- **Bảo mật:** `Cargo.lock` đạt **0 lỗ hổng bảo mật RustSec** (`zip 9.10.1`, `rusqlite 0.44.0`, `curve25519-dalek 4.1.4`, `zbus 5.19.3/6.12.0`). Toàn bộ 54 tham chiếu GitHub Actions `uses:` trong `ci.yml`, `release.yml` và `security.yml` đều ghim theo commit SHA 40 ký tự.
- **Xuất bản:** `.github/workflows/release.yml` kiểm tra đồng bộ phiên bản (`scripts/bump-version.py --check`), dựng Windows (ZIP + Inno Setup + chuyển tiếp `dist/KotoJP.exe` để ký `exe_sha256`), macOS (`macos-15-intel`, biên dịch Universal `x86_64` + `aarch64` qua `lipo -create`, fallback an toàn sang `x64` kèm `dist/macos-arch.txt`), Android (1 APK ký), và iOS (IPA chưa ký truyền qua `--ios-ipa`), ký Ed25519 cho `manifest.json` + `SHA256SUMS.txt`, điền mã băm SHA-256 thực vào manifest **Winget**, **Scoop**, **Homebrew Cask**, cập nhật nhánh `updater-metadata` và xuất bản GitHub Release.
