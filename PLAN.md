# KotoJP v4.4.0 — Kế hoạch Nâng cấp (GitHub-First Open-Source & Tương đồng N5–N1)

> **Định hướng chiến lược:** **100% Free Open-Source trên GitHub** (KHÔNG phát hành lên Google Play Store, Apple App Store hay Microsoft Store) & đảm bảo **trải nghiệm học tập tương đồng 100% cho cả 5 trình độ JLPT N5 → N1**.
>
> *Trạng thái:* **Đã hoàn thành cả 4 giai đoạn (Phases 1–4) & nâng phiên bản lên `v4.4.0` (GitHub-First Open-Source & N5–N1 Parity).** File `PLAN.md` cũ đã được dọn từ bản `v4.3.0`.

---

## 1. Ba Quyết định Nền tảng (ĐÃ CHỐT theo đề xuất mặc định)

| # | Hạng mục | Đề xuất mặc định (Recommended) | Phương án phụ (nếu cần) |
| :-: | :--- | :--- | :--- |
| **1** | **Giấy phép Code vs Data** (chống đối thủ fork gắn quảng cáo) | Mã nguồn giữ **`MIT`**; toàn bộ gói dữ liệu `data/*.json.gz` (kể cả `cleanroom_vi_overrides`, `vocab_data`, `dict_core`, `kanji_joyo`, `grammar_n5_n1`, `reading_n5_n1`) chuyển sang **`CC-BY-SA 4.0`** (tương thích ShareAlike với JMdict/KANJIDIC2/KanjiVG, buộc bản phái sinh phải ghi nguồn KotoJP và mở lại dữ liệu). | Đặt riêng 2 gói độc lập `grammar_n5_n1.json.gz` và `reading_n5_n1.json.gz` dưới **`CC-BY-NC-SA 4.0`** để cấm hẳn thương mại hóa (không dùng NC cho `dict_core`/`kanji_joyo` vì xung đột ShareAlike). |
| **2** | **TTS trực tuyến trên Windows** (`apppc-rs/src/tts_win.rs`) | **Gỡ bỏ hoàn toàn** endpoint không chính thức `translate.google.com/translate_tts?client=tw-ob` và hàm bulk-scrape `prefetch_audio_pack`. Thay bằng **Windows OneCore / SAPI offline** (mặc định) + tùy chọn **VOICEVOX Engine nội bộ (`http://127.0.0.1:50021`)** (miễn phí, mã nguồn mở, giọng Nhật neural tự nhiên 100% offline, 0 rủi ro ToS). | Giữ fallback trực tuyến nhưng bắt buộc bỏ `prefetch_audio_pack` và khai báo rõ trong `privacy_policy_vi_text()` việc gửi văn bản sang máy chủ bên thứ ba. |
| **3** | **Bỏ hẳn hạ tầng Big Tech Store** | **Android:** Gỡ `productFlavors` (`play`/`sideload`) và `appandroid-kt/fastlane/`, giữ **1 APK GitHub duy nhất** luôn bật Ed25519 self-updater & `REQUEST_INSTALL_PACKAGES`.<br>**iOS:** Xóa `appios-swift/fastlane/`, giữ `KotoJP-ios-unsigned.ipa` trên GitHub Releases (AltStore/SideStore/TrollStore & tự build Xcode).<br>**Windows/macOS:** Phân phối qua **GitHub Releases + Winget + Scoop + Homebrew Cask**. | Giữ `play` flavor nếu về sau muốn đổi ý nộp Play Store (tốn thêm thời gian CI & bảo trì nhánh code). |

---

## 2. Chi tiết 4 Giai đoạn Triển khai

### Phase 1 — Chốt Pháp lý, License, Privacy & Âm thanh Sạch *(Hoàn thành)*

- **`LICENSE`** — Giữ nguyên văn MIT cho mã nguồn, bổ sung mục phân tách phạm vi rõ ràng:
  - Mã nguồn gốc (`kotojp-core`, `kotojp-ui`, `apppc-rs`, `appandroid-kt`, `appios-swift`, `scripts`): **MIT License**.
  - Các gói dữ liệu trong `data/*.json.gz`: **CC-BY-SA 4.0** (kèm URL `https://creativecommons.org/licenses/by-sa/4.0/` và ghi rõ đã chỉnh sửa/tổng hợp theo §3(a)(1)(C)).
  - Font nhúng (`kotojp-ui/assets/fonts/`): **SIL OFL-1.1**.
- **Tạo thư mục `LICENSES/`** chứa toàn văn 5 giấy phép bắt buộc:
  - `LICENSES/CC-BY-SA-4.0.txt`
  - `LICENSES/OFL-1.1.txt`
  - `LICENSES/Apache-2.0.txt`
  - `LICENSES/MPL-2.0.txt`
  - `LICENSES/BSD-3-Clause.txt`
  - Cập nhật `packaging/windows/KotoJP.iss`, `scripts/package-windows-zip.py`, và `scripts/package-macos-dmg.sh` để đóng gói kèm `LICENSES/`, `LICENSE.txt`, và `THIRD_PARTY_NOTICES.txt`.
- **`THIRD_PARTY_NOTICES.md` & `kotojp-core/src/lib.rs`**:
  - Tách rõ ranh giới Code (`MIT`) vs Data (`CC-BY-SA 4.0`), liệt kê các chỉnh sửa đã thực hiện trên JMdict/KANJIDIC2/KanjiVG.
  - Sửa lỗi trong `third_party_licenses_text()`: đổi `rodio` về đúng **`MIT OR Apache-2.0`** (tách khỏi `symphonia`/`dwrote` `MPL-2.0`).
  - Bổ sung các thư viện lõi còn thiếu: `gpui-component`, `rusqlite`/SQLite, `ring`, `rustls`, `ed25519-dalek`, `tokio`, `CameraX`, `ZXing`, `net.i2p.crypto:eddsa`.
  - Cập nhật `privacy_policy_vi_text()` khớp 100% cơ chế TTS offline / VOICEVOX nội bộ (`127.0.0.1`).
- **`apppc-rs/src/tts_win.rs`, `apppc-rs/src/tts_macos.rs`, `kotojp-ui/src/screens/stats.rs`**:
  - Gỡ hoàn toàn URL `translate.google.com/translate_tts?ie=UTF-8&tl=ja&client=tw-ob` và `prefetch_audio_pack`.
  - Tích hợp client **VOICEVOX nội bộ** (`http://127.0.0.1:50021`, allowlist loopback, chọn speaker ID, ping nhanh, phát WAV trực tiếp qua `rodio`) kèm hướng dẫn tải miễn phí trong Cài đặt.

---

### Phase 2 — Chuẩn hóa Dữ liệu Tương đồng 100% cho N5 → N1 (`data/` & `scripts/`) *(Hoàn thành)*

| Hạng mục | Hiện trạng v4.3.0 | Mục tiêu v4.4.0 (N5–N1 đồng đều) |
| :--- | :--- | :--- |
| **Vocab `note`** | N3 có collocation tiếng Việt; N5/N4/N2/N1 là raw `EN: ah!`, lẫn lộn `HV:` / `Hán Việt:` | **100% format tiếng Việt thống nhất** (`Hán Việt · Trọng âm · Gợi ý sử dụng`), loại bỏ chuỗi `EN:` thô |
| **Vocab `exampleRomaji`** | Thiếu **120 từ** (N5: 2, N4: 3, N2: 28, N1: 87; N3: 0) | **100% (`7.115/7.115`)** ở cả 5 cấp độ |
| **Vocab `lessonTitle`** | Chỉ N3 có song ngữ JP+VI; N5/N4/N2/N1 chỉ có VI | **100% song ngữ chuẩn JP (VI)** cho toàn bộ 238 bài học |
| **`curated_n3` (807 từ)** | Còn dấu vết lịch sử trích từ giáo trình cũ | Audit & viết lại clean-room các ví dụ/ghi chú giống giáo trình (giữ nguyên ID ổn định) |
| **Placeholder ví dụ** | Sót **1 mục** ở `vocab_data` + **8 mục** ở `dict_core` (`"Đây là câu ví dụ sát với cuộc..."`) | **0 placeholder** + thêm assert chặn cứng trong `--verify` |
| **Grammar `blankPromptJp`** | N5: 65/80 (81.3%) · N4: 73/85 (85.9%) · N3: 94/105 (89.5%) · N2: 95/100 (95.0%) · N1: 68/80 (85.0%) — **thiếu 55 mẫu** | **100% (`450/450`)** ở cả 5 cấp N5–N1 |
| **Kanji `jlpt` tags** | **172 chữ Jōyō Kanji trống `jlpt: ""`** (biến mất khi lọc N5–N1) | Phân loại đủ **2.136/2.136** (**0 chữ vô hình**) |

Các file cập nhật:
- `scripts/build-vocab-curriculum.py`
- `scripts/build-dictionary-pack.py` & `data/cleanroom_vi_overrides.json.gz`
- `scripts/build-grammar-pack.py`
- Tái tạo `data/*.json.gz` & cập nhật lại `*.provenance.json` SHA-256 sidecars.

---

### Phase 3 — Lõi Rust & Trải nghiệm Học tập Tương đồng N5–N1 trên 4 OS *(Hoàn thành)*

- **Schema SQLite & LWW Sync (`kotojp-core/src/models.rs`, `db/mod.rs`, `db/srs.rs`, `db/backup.rs`):**
  - Thêm bảng **`kanji_srs`** (`kanji_char PK`, FSRS v5 fields, `is_mastered`, `best_stroke_score`, `updated_at`) và **`kanji_review_logs`**.
  - Thêm bảng **`exam_history`** (`id`, `jlpt_level`, `preset`, `total_score`, `passed`, `section_scores_json`, `taken_at`).
  - Đồng bộ LWW `kanji_srs`, `kanji_review_logs`, và `exam_history` vào `.kotojp` / `KOTOENC2:` và QR LAN Sync (tương thích ngược 100% với backup cũ).
- **API UniFFI theo trình độ:**
  - `get_level_progress_summary(jlpt_level)` & `get_all_level_progress()`: trả về % làm chủ cho từng cấp `N5`–`N1` trên đủ **5 trụ cột** (Từ vựng · Kanji · Ngữ pháp · Đọc hiểu · Điểm thi thử cao nhất).
  - `get_daily_plan_status_for_level(jlpt_level)` (giữ wrapper `get_daily_plan_status()` tương thích ngược): tính `vocab_due`, `grammar_due`, `kanji_due`, bài đọc gợi ý theo đúng `target_jlpt_level`.
  - `get_due_kanji_cards(...)` & `submit_kanji_review(...)`.
- **Nâng cấp Thi thử (`kotojp-core/src/db/exam.rs`):**
  - Đảm bảo đủ pool câu hỏi độc lập cho `quick` (20 câu) và `full` (40 câu) trên cả 5 cấp N5–N1, không nhảy nhầm cấp khác.
  - Đổi nhãn phần nghe thành **`"Nghe hiểu · TTS (聴解)"`** cho minh bạch, ưu tiên câu đầy đủ ngữ cảnh, và tự động lưu vào `exam_history` khi chấm điểm.
- **Đồng bộ UI 1:1 (`kotojp-ui/`, `appandroid-kt/`, `appios-swift/`):**
  - **Tab 1 — Hôm nay (Home):** Thẻ tiến độ theo đúng cấp mục tiêu (VD: `120 / 666 từ N5 · 18%` thay vì `120 / 7.115`) kèm nút chuyển nhanh `N5 | N4 | N3 | N2 | N1`; nhịp lộ trình 3 bước đồng đều (chỉ thêm gợi ý Kana khi `BEGINNER`).
  - **Tab 4 — Khóa học (Courses):** Bổ sung phân mục **Kanji N5–N1** (lọc theo cấp, thanh tiến độ, mở thẳng Tập viết KanjiVG & ôn `kanji_srs`).
  - **Tab 5 — Thống kê (Stats):** Thêm **Bản đồ làm chủ JLPT N5 → N1** (5 hàng × 5 trụ cột) + cấu hình **VOICEVOX nội bộ** trên Desktop.

---

### Phase 4 — Tái cấu trúc God Files & CI/CD GitHub-First (Xanh 100%) *(Hoàn thành)*

- **Chia nhỏ 5 God files (>1.100 LOC):**
  - `kotojp-ui/src/screens/courses.rs` (2.013 LOC) → `courses/{mod,vocab,kanji,grammar,reading,kana}.rs`
  - `kotojp-core/src/db/backup.rs` (1.183 LOC) → `backup/{mod,codec,merge}.rs`
  - `appandroid-kt/.../KotoJpViewModel.kt` (1.702 LOC) → tách `PracticeController.kt`, `SyncBackupController.kt`, `UpdaterController.kt`
  - `appandroid-kt/.../CoursesScreen.kt` (1.488 LOC) → tách theo sub-tab dưới `courses/`
  - `appios-swift/Sources/Views/CoursesView.swift` (1.498 LOC) → tách theo sub-tab tương ứng
- **Dọn hạ tầng Big Tech Store:**
  - `appandroid-kt/app/build.gradle.kts`: bỏ `productFlavors` (`play`/`sideload`), gộp về 1 APK GitHub duy nhất; chuyển `Ed25519Verifier.kt` + ProGuard rules vào `src/main/`, xóa `src/play/` và `appandroid-kt/fastlane/`.
  - `appios-swift/`: xóa `appios-swift/fastlane/`; bỏ `TODO` App Store export compliance trong `Info.plist` (ghi chú rõ dùng AltStore/SideStore/Xcode build).
- **CI/CD, Bảo mật & Phân phối Git-based:**
  - `.github/workflows/security.yml`: xử lý advisory làm fail `cargo audit` trong `Cargo.lock` và pin toàn bộ GitHub Actions sang full commit SHA.
  - `.github/workflows/ci.yml` & `release.yml`: xử lý runner `macos-latest` bị `cancelled` (dùng runner ổn định `macos-14`/`macos-15`, đặt `timeout-minutes`, tối ưu `rust-cache`, bỏ bước `bundlePlayRelease`/`fastlane beta`).
  - Tự động điền `InstallerSha256` & `ReleaseDate` thật vào `packaging/winget/HoangPhuc-P.KotoJP.installer.yaml` trong pipeline Release; thêm `packaging/scoop/kotojp.json` và `packaging/homebrew/kotojp.rb`.
  - Cập nhật `README.md` & `docs/SIGNING.md` đúng phiên bản, xóa mọi link tải 404 (chỉ hiển thị link tải của artifact thực sự xuất bản), và dọn 7 nhánh Dependabot cũ (`apppc-rs/src-tauri/*`, `nihongo-core/*`) trên remote.

---

## 3. Kế hoạch Kiểm chứng (Verification Checklist)

- **Dữ liệu & N5–N1 Parity:**
  - `python scripts/build-vocab-curriculum.py --verify` (0 placeholder, 7.115/7.115 `exampleRomaji`, 238 bài song ngữ, ghi chú thống nhất)
  - `python scripts/build-dictionary-pack.py --verify` (0 placeholder, 0 Kanji thiếu `jlpt`, SHA-256 provenance khớp 100%)
  - `python scripts/build-grammar-pack.py --verify` (450/450 `blankPromptJp`)
  - `python scripts/build-reading-pack.py --verify`
  - `python scripts/bump-version.py --check`
- **Rust Core, Desktop & Bảo mật:**
  - `cargo fmt --all --check`
  - `cargo clippy --workspace --all-targets --message-format=short -q -- -D warnings`
  - `cargo test --workspace -q` (bổ sung test: `kanji_srs` FSRS + LWW sync, `exam_history`, `get_level_progress_summary` cả 5 cấp N5–N1, assert không còn `translate.google.com`)
  - `cargo audit` (0 advisory fail)
  - `cargo build -p kotojp-desktop --release` & `kotojp-desktop.exe --self-test`
- **Android & Đóng gói:**
  - `gradlew testDebugUnitTest lintDebug assembleDebug --console=plain -q --warning-mode=summary` (single GitHub APK)
  - `python scripts/sign-release-manifest.py self-test`
  - `python scripts/package-windows-zip.py --self-test` (kiểm tra đủ `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt`, và 5 file trong `LICENSES/`)
- **Manual QA:**
  - Chuyển đổi `N5 → N4 → N3 → N2 → N1` trên Desktop & Android; kiểm tra **Hôm nay** hiển thị % đúng cấp mục tiêu, **Khóa học → Kanji** hoạt động, **Thi thử** hiển thị nhãn `Nghe hiểu · TTS (聴解)` và lưu điểm vào **Thống kê → Bản đồ JLPT N5–N1**, test **VOICEVOX** (`127.0.0.1:50021`) và hộp thoại **Giấy phép & Quyền riêng tư**.

---

## 4. Ước lượng Điểm chấm lại cực gắt (v4.3.0 → v4.4.0)

| Trục đánh giá | Hiện tại (`v4.3.0`) | Dự kiến (`v4.4.0`) | Thay đổi | Lý do tăng điểm & phần còn bị trừ điểm trung thực |
| :--- | :---: | :---: | :---: | :--- |
| **Pháp lý & License** | **6.5 / 10** | **9.2 / 10** | **+2.7** | Tách sạch Code (`MIT`) vs Data (`CC-BY-SA 4.0`), đóng gói đủ `LICENSES/`, sửa sai `rodio` trong `third_party_licenses_text()`, gỡ Google TTS scrape, audit `curated_n3`, bỏ TODO export compliance App Store.<br>*Trừ 0.8:* Tatoeba (`CC BY 2.0 FR`) vẫn attribution cấp dự án (không lưu author từng câu) và giới hạn pháp lý vốn có với copyrightability của định nghĩa từ điển ngắn. |
| **Technical** | **7.1 / 10** | **8.8 / 10** | **+1.7** | CI/CD & `cargo audit` xanh 100%, chia nhỏ 5 God files, kiến trúc `kanji_srs` + `exam_history` + level-scoped dashboard gọn gàng, dữ liệu N5–N1 đồng đều 0 placeholder, VOICEVOX neural offline.<br>*Trừ 1.2:* Vẫn phải gánh 3 bộ UI native riêng biệt (GPUI 0.3 + Compose + SwiftUI), GPUI 0.3 còn non trẻ/build nặng, và chưa có chứng chỉ ký EV/Apple trả phí. |
| **Sản phẩm & Phân phối (Hệ Open-Source GitHub-First)** | **4.5 / 10** | **7.8 / 10** | **+3.3** | — **PMF & N5–N1 Learning Parity:** `9.0 / 10` (mọi trình độ N5–N1 đều trọn vẹn ngang nhau, giọng VOICEVOX tự nhiên hơn, minh bạch Choukai).<br>— **Phân phối Git-based:** `7.2 / 10` (Winget/Scoop/Homebrew/APK tự update/hết link 404; vẫn bị trần bởi cảnh báo SmartScreen/Gatekeeper/sideload do không lên Store & không mua cert trả phí).<br>— **Độ bền vững Open-Source & chống clone:** `7.2 / 10` (`CC-BY-SA 4.0` chặn clone kín + cắt hẳn chi phí duy trì Big Tech Store). |

> **Lưu ý trung thực:** Nếu chấm lại theo hệ quy chiếu **Commercial Business tạo doanh thu**, điểm vẫn chỉ quanh **`~3.0 / 10`** vì dự án chủ đích chọn **100% Free Open-Source & 0 Monetization** (không quảng cáo, không paywall, không telemetry). Đây là đánh đổi hợp lý cho sản phẩm phi lợi nhuận phục vụ cộng đồng học tiếng Nhật trên GitHub.
>
> *Ghi chú:* Các điểm dự kiến trên là ước lượng ban đầu trong kế hoạch; điểm đánh giá thực tế sau kiểm chứng Wave 3 sẽ được cập nhật khi hoàn tất đợt verify cuối cùng.
