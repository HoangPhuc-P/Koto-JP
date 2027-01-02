# KotoJP — Kế hoạch Nâng cấp & Vá lỗi triệt để `v4.6.0`

> **Mục tiêu:** Khắc phục triệt để **lỗi nặng không thể tự cập nhật trên cả 4 hệ điều hành** (gồm lỗi **`"Từ chối chuyển hướng tới địa chỉ không an toàn."`** trên Android và lỗi rollback âm thầm trên Windows) cùng toàn bộ lỗi kỹ thuật, sư phạm JLPT, UX, kiểm thử Mobile và tài liệu lệch pha đã phát hiện trong đợt chấm điểm gắt `v4.5.0` (**7.7 → 9.0+ / 10 thực chất**).
>
> *Trạng thái:* **Đã triển khai hoàn tất cho `v4.6.0` (đã kiểm chứng đạt trên Rust, Android & Python).** Lưu ý trung thực: giữ nguyên `data/vocab_data.json.gz` (chỉ phát hiện 1 từ cơ bản rõ ràng `n1_2448` `乗り換え`) để bảo toàn phạm vi 238 bài học liên tục và mã băm nguồn gốc SHA-256; bản iOS/macOS được biên dịch & kiểm thử XCTest trên runner macOS CI.

---

## 1. Chẩn đoán gốc rễ: Vì sao App KHÔNG THỂ tự cập nhật trên cả 4 HĐH

Đã kiểm chứng trực tiếp bằng mã nguồn và phản hồi HTTP `302 Found` thật từ GitHub Release `v4.5.0` (`HoangPhuc-P/Koto-JP`):

| HĐH | Triệu chứng thực tế | Nguyên nhân gốc rễ (đã xác minh tận dòng) |
| :--- | :--- | :--- |
| **Android** | Báo lỗi **`"Từ chối chuyển hướng tới địa chỉ không an toàn."`** ngay khi bấm kiểm tra/tải cập nhật | 1. [`UpdateVerifier.kt:21-24`](appandroid-kt/app/src/main/java/vn/kotojp/app/update/UpdateVerifier.kt) kiểm tra `lowerRaw.contains("%2e") \|\| lowerRaw.contains("%2f") \|\| lowerRaw.contains("%5c")` trên **toàn bộ URL gồm cả query string**. URL redirect `302` thật của GitHub tới `release-assets.githubusercontent.com` **luôn chứa `%2F`** trong query (`rsct=application%2Fvnd.android.package-archive`, `response-content-type=application%2F...`, chữ ký Base64 `sig=...%2F...`) → bị từ chối 100%!<br>2. [`GithubAppUpdater.kt:139-143`](appandroid-kt/app/src/main/java/vn/kotojp/app/update/GithubAppUpdater.kt) lại ưu tiên tải `manifest.json` từ `github.com/.../releases/download/...` (đi qua 302 chứa `%2F`) **trước** `raw.githubusercontent.com/updater-metadata/`. |
| **Windows** | Tải xong `.zip`, chạy self-test, đóng app rồi **âm thầm mở lại bản cũ** (không cập nhật được) | Trong [`apppc-rs/src/updater/mod.rs:483-544`](apppc-rs/src/updater/mod.rs), `update.sha256` là SHA-256 của file **`.zip`** (`KotoJP-windows-x64.zip`). Sau khi giải nén ra `final_new_exe` (`KotoJP.exe`), code lại truyền `final_new_exe` kèm `&update.sha256` (hash của `.zip`!) vào [`apply.rs:348-383`](apppc-rs/src/updater/apply.rs). Script ẩn `apply-update.ps1` tính `Get-FileHash KotoJP.exe` ≠ `hash(.zip)` → **100% ném lỗi, rollback và mở lại bản cũ trong im lặng!** |
| **macOS** | Máy Apple Silicon (`arm64`) báo lỗi thiếu gói cập nhật; bản phát hành thực tế là Intel `x64` dù README ghi Apple Silicon | 1. [`.github/workflows/release.yml:186-220`](.github/workflows/release.yml) dựng trên `macos-15-intel` chỉ xuất nhị phân `x86_64`, truyền `--macos-arch x64`, nên `manifest.json` chỉ có `macos_dmg` (`x64`) và **không có `macos_arm64`**.<br>2. [`apppc-rs/src/updater/mod.rs:112-116`](apppc-rs/src/updater/mod.rs) từ chối mọi máy `("macos", "aarch64")` khi thiếu `macos_arm64`. |
| **iOS** | Không có tính năng kiểm tra / thông báo cập nhật | 1. [`.github/workflows/release.yml:413-427`](.github/workflows/release.yml) quên truyền `--ios-ipa` cho [`sign-release-manifest.py`](scripts/sign-release-manifest.py) nên `manifest.json` thiếu hoàn toàn mục `ios_ipa`.<br>2. `appios-swift/` chưa có `GithubAppUpdater.swift`. |

```mermaid
flowchart LR
    A["App gọi releases/download/v4.5.0/asset"] -->|"302 Found"| B["release-assets.githubusercontent.com/...?...&rsct=application%2F...&sig=...%2F..."]
    B -->|"Android: check %2f trên CẢ query string"| C["IOException: Từ chối chuyển hướng tới địa chỉ không an toàn"]
    B -->|"Windows: tải ZIP OK → giải nén KotoJP.exe"| D["apply-update.ps1 so SHA256(KotoJP.exe) vs SHA256(.zip)"]
    D -->|"100% lệch hash"| E["Rollback âm thầm → mở lại bản cũ"]
    B -->|"macOS arm64: tìm key macos_arm64"| F["Không tồn tại trong manifest.json"]
    B -->|"iOS: không có updater + thiếu ios_ipa"| G["Không tự kiểm tra được bản mới"]
```

---

## 2. Lộ trình 6 Giai đoạn cho `v4.6.0` (`android versionCode = 20`, `iOS build = 20`)

### Phase 0 (P0 · Khẩn cấp) — Khôi phục 100% Tự cập nhật trên cả 4 HĐH

1. **Android (`UpdateVerifier.kt`, `GithubAppUpdater.kt`, `UpdateVerifierTest.kt`):**
   - Trong `appandroid-kt/app/src/main/java/vn/kotojp/app/update/UpdateVerifier.kt`:
     - Bỏ kiểm tra `lowerRaw.contains("%2e") || lowerRaw.contains("%2f") || lowerRaw.contains("%5c")` trên toàn bộ URL (vì query string hợp lệ của GitHub CDN luôn chứa `%2F`).
     - Chỉ áp dụng kiểm tra path-traversal (`..`, `%2e`, `%2f`, `%5c`) trên `uri.rawPath` (giữ chặn `\` trên toàn URL, giữ chặt HTTPS cổng 443, cấm userInfo).
     - Bổ sung `"github-releases.githubusercontent.com"` vào `ALLOWED_HOSTS` (cùng `api.github.com`, `github.com`, `raw.githubusercontent.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`).
   - Trong `appandroid-kt/app/src/main/java/vn/kotojp/app/update/GithubAppUpdater.kt`:
     - Đảo thứ tự tải `manifest.json` + `.sig`: ưu tiên `https://raw.githubusercontent.com/<repo>/updater-metadata/` trước (giống PC, tránh 302 thừa), chỉ fallback sang `browser_download_url` của Release assets nếu cần.
     - Ghi rõ host/lý do từ chối redirect vào `DiagnosticLogger` khi lỗi xảy ra.
   - Trong `appandroid-kt/app/src/test/java/vn/kotojp/app/UpdateVerifierTest.kt`:
     - Thêm test hồi quy dùng **đúng URL redirect 302 thật của GitHub** (`release-assets.githubusercontent.com/...&rsct=application%2Fvnd.android.package-archive&sig=...%2F...`) phải trả về `true`, đồng thời giữ test chặn `%2e`/`%2f` trong `path` phải trả `false`.

2. **Windows (`apppc-rs/src/updater/{verify.rs, mod.rs, apply.rs}`):**
   - Trong `verify.rs`: bỏ `#[cfg(test)]` khỏi `sha256_file_hex(path)` để dùng trong production; bổ sung `"github-releases.githubusercontent.com"` vào allowlist và test hồi quy URL redirect thật có `%2F` & `jwt=` trong query.
   - Trong `mod.rs`:
     - Thêm `#[serde(default)] pub exe_sha256: Option<String>` và `#[serde(default)] pub arch: Option<String>` vào `AssetManifest`.
     - Ngay sau `extract_windows_zip_safe(&zip_path, &extract_dir)`, tính `(_, extracted_exe_sha256) = verify::sha256_file_hex(&final_new_exe)?`.
     - Nếu `manifest.windows.exe_sha256` tồn tại, so khớp bắt buộc với `extracted_exe_sha256` (defense-in-depth).
     - Truyền **`&extracted_exe_sha256`** (thay vì `&update.sha256` của file `.zip`!) vào `spawn_atomic_swap_helper(...)`.
   - Trong `apply.rs`:
     - Trong script `apply-update.ps1`, nếu vào khối `catch`, ghi rõ thông điệp lỗi ra `kotojp_data/update-apply.log` (cạnh thư mục cài đặt/dữ liệu) trước khi rollback để không bao giờ thất bại âm thầm.
     - Thêm test xác minh luồng `ZIP -> extract_windows_zip_safe -> sha256_file_hex(KotoJP.exe) != sha256(zip)` và kiểm thử thực thi `apply-update.ps1` trên thư mục tạm.

3. **macOS Universal (`arm64` + `x86_64`) & Pipeline ký `manifest.json` (`release.yml`, `sign-release-manifest.py`, `updater/mod.rs`):**
   - Trong `scripts/sign-release-manifest.py`:
     - Thêm cờ `--windows-exe <path>` để ghi `exe_sha256` vào mục `windows` trong `manifest.json` (tương thích ngược).
     - Đảm bảo hỗ trợ `--macos-arch universal` và mục `ios_ipa` khi có `--ios-ipa`; mở rộng `self-test` kiểm chứng cả 3.
   - Trong `.github/workflows/release.yml`:
     - Job `build-windows`: chuyển tiếp `exe_sha256` (hoặc `dist/KotoJP.exe`) vào bước ký manifest (`--windows-exe`).
     - Job `build-macos`: cài thêm target `aarch64-apple-darwin`, biên dịch cả `x86_64-apple-darwin` + `aarch64-apple-darwin` và gộp bằng `lipo -create` thành **Universal Binary** cho `KotoJP-macos.dmg`, truyền `--macos-arch universal`. *(Fallback an toàn: nếu SDK/GPUI trên runner Intel không cross-compile được `arm64`, ghi cảnh báo rõ ràng và phát hành `x64` với nhãn trung thực.)*
     - Bước ký manifest: bổ sung `[ -f release-dist/KotoJP-ios-unsigned.ipa ] && EXTRA_ARGS+=(--ios-ipa release-dist/KotoJP-ios-unsigned.ipa)`.
   - Trong `apppc-rs/src/updater/mod.rs`:
     - Cập nhật `select_platform_asset_for("macos", "aarch64")` chấp nhận `manifest.macos_arm64` **hoặc** `manifest.macos_dmg` khi `arch` là `"universal"` hoặc `"arm64"`.

4. **iOS — Thêm bộ kiểm tra cập nhật có chữ ký Ed25519 (`appios-swift/`):**
   - Tạo mới `appios-swift/Sources/Services/GithubAppUpdater.swift` (dùng `CryptoKit.Curve25519.Signing.PublicKey`, khóa công khai đồng bộ từ `release.config.json` qua `bump-version.py`, kiểm tra URL allowlist chặt chỉ trên `path`, chống hạ cấp semver).
   - Tạo mới `appios-swift/Sources/State/KotoViewModel+Updater.swift` + giao diện trong Cài đặt hiển thị phiên bản mới, ghi chú tiếng Việt và nút 1 chạm mở **AltStore** (`altstore://install?url=...`), **SideStore** (`sidestore://install?url=...`) hoặc trang **GitHub Release**.

---

### Phase 1 (P0) — Sửa triệt để lỗi logic cốt lõi trong Core & UI

1. **Sửa `undo_last_review` & mở rộng Undo cho Kanji/Grammar (`kotojp-core/src/db/{mod.rs, srs.rs, kanji_srs.rs, grammar.rs, backup/import.rs}`):**
   - Bảo toàn `cur_mastered` và `cur_mastered_ts` trong `undo_last_review` (hiện đang ghi đè `prev.is_mastered` và bỏ quên `mastered_updated_at`).
   - Khi Undo, không `DELETE` trắng dòng `srs_cards` và không lùi `updated_at` về quá khứ gây **hồi sinh thẻ khi đồng bộ LWW 2 chiều**; dùng timestamp đơn điệu `now_unix_ms()` kèm cơ chế ưu tiên trạng thái mới hơn mà vẫn bảo toàn tính giao hoán `merge(A, B) == merge(B, A)` trong `import.rs`.
   - Mở rộng `UndoEntry` sang `UndoTarget { Vocab, Kanji, Grammar }` để hỗ trợ Undo cả ở Kanji SRS và Ngữ pháp SRS.
2. **Sửa chấm điểm Gõ đáp án cho 52 từ chứa `〔...〕` / `（...）` / `・` (`kotojp-core/src/{japanese.rs, lib.rs}` + 3 nền tảng):**
   - Xuất hàm UniFFI dùng chung `check_typing_answer(user_input, expected_kanji, expected_hiragana) -> bool`: tách theo `/` và `、`, loại bỏ ngoặc biên tập `〔...〕`/`（...）`/`(...)` (chấp nhận cả dạng đầy đủ lẫn dạng ngắn trong ngoặc), bỏ `・`/khoảng trắng, chuẩn hóa Katakana ↔ Hiragana.
   - Chuyển cả Desktop (`kotojp-ui/src/state/practice.rs`), Android (`TypingSubScreen.kt`) và iOS (`KotoViewModel+Practice.swift`) dùng chung hàm lõi này.
3. **Loại bỏ `.unwrap()` / `!!` còn sót ở production:**
   - Sửa `kotojp-ui/src/state/kana_grammar.rs:45` (`items.choose(&mut rng).cloned().unwrap()` → `let Some(...) else { return; }`).
   - Sửa `appandroid-kt/app/src/main/java/vn/kotojp/app/data/KotoCoreInitializer.kt:94` (`sharedCore!!` → biến cục bộ an toàn).

---

### Phase 2 (P1) — Nâng cấp chất lượng sư phạm JLPT & Dữ liệu

1. **Mở rộng độ dài Đọc hiểu Dokkai N3–N1 sát chuẩn JLPT (`data/sources/reading_n5_n1.json`, `scripts/build-reading-pack.py`):**
   - Bổ sung **20 bài đọc trung văn & trường văn** sạch bản quyền (`CC-BY-SA 4.0`, 100% `passageFurigana` + `translationVi` + `keyVocab` + `explanationVi`):
     - N3: +4 bài trung văn (~300–400 ký tự, 3 câu/bài).
     - N2: +8 bài trung/trường văn (~450–750 ký tự, 3–4 câu/bài).
     - N1: +8 bài trung/trường văn (~550–950 ký tự, 3–4 câu/bài, nghị luận & so sánh quan điểm).
   - Nâng tổng kho Dokkai từ **100 → 120 bài**, cập nhật `READING_PACK_VERSION`.
2. **Hiển thị hỗ trợ đọc cho câu ví dụ trong Tra cứu (`detail.rs`, `DictionaryScreen.kt`, `DictionaryView.swift`):**
   - Hiển thị thêm `example_romaji` (khi liên kết từ giáo trình) và danh sách chữ Kanji xuất hiện trong câu ví dụ cho phép bấm tra nhanh.
3. **Nhập bộ thẻ Anki / `.tsv` (`kotojp-core/src/db/vocab.rs`, `lib.rs` + UI 3 nền tảng):**
   - Thêm API `import_anki_tsv(tsv_content: String) -> BackupImportResult` nhập từ vựng vào **Từ của tôi (`lesson = 0`)** có khử trùng lặp và giới hạn kích thước an toàn.
4. **Rà soát phân cấp từ vựng cơ bản bị xếp nhầm vào N1 (`scripts/build-vocab-curriculum.py`):**
   - Chuyển các từ sơ cấp rõ ràng (như `乗り換え`) về đúng cấp độ và khóa bằng kiểm tra tự động trong `--verify`.

---

### Phase 3 (P1) — Cải tổ UX & Kiến trúc thông tin trên cả 3 nền tảng

1. **Tách "Cài đặt & Đồng bộ" ra khỏi tab "Thống kê":**
   - **Desktop (`kotojp-ui`):** Thêm nút **Cài đặt** ⚙️ ở góc dưới Sidebar mở trang Cài đặt & Đồng bộ riêng (`settings.rs`, `sync_backup.rs`, Cập nhật, Giấy phép); tab **Thống kê** chỉ hiển thị dữ liệu học tập.
   - **Android & iOS:** Đưa nút ⚙️ lên `TopAppBar` / Navigation Bar mở màn hình Cài đặt & Đồng bộ riêng, giữ nguyên thanh điều hướng 5 tab gọn gàng.
2. **Tinh chỉnh màn hình Tra cứu, Pitch Accent & Hôm nay:**
   - Rút ngắn placeholder tìm kiếm Desktop (`"Tìm Kanji, Kana, Romaji, Việt, Anh..."`) hết cắt chữ `Gairai`; thu gọn khu vực filter + lịch sử cột trái từ 3–4 hàng xuống tối đa 2 hàng.
   - Bổ sung slot trợ từ `(が)` mờ vào `koto_pitch_accent` ([`kotojp-ui/src/components.rs:484`](kotojp-ui/src/components.rs)) đồng nhất với iOS để phân biệt trực quan **Heiban `[0]`** và **Odaka `[N]`**.
   - Trên màn hình **Hôm nay** (Bước 2 — Ngữ pháp & Kanji), khi `due == 0` nhưng còn mục mới chưa học ở cấp mục tiêu, hiển thị rõ số mục mới sẵn sàng học thay vì `0 đến hạn · 0 đã ôn`.

---

### Phase 4 (P1) — Bịt lỗ hổng Kiểm thử Mobile (QA) & Dọn nợ kỹ thuật

1. **Android Compose UI Smoke Tests:**
   - Thêm `androidx.compose.ui:ui-test-junit4` / `ui-test-manifest` và tạo `KotoJpComposeSmokeTest.kt` (chạy được trên CI qua Robolectric/JVM lẫn `androidTest`) kiểm chứng render 5 tab, tìm kiếm, lật thẻ Flashcard và mở Cài đặt/Cập nhật.
2. **Mở rộng bộ test iOS (`appios-swift/Tests/KotoJPTests.swift`):**
   - Thêm test cho `GithubAppUpdater` (redirect `%2F`, xác minh chữ ký Ed25519 bằng `CryptoKit`, chống hạ cấp).
   - Thêm test tích hợp gọi trực tiếp UniFFI `KotoJpCore(dbPath: ":memory:")` (`submitReview`, `undoLastReview`, `checkTypingAnswer`, `importAnkiTsv`).
   - Thêm test `KotoViewModel` (chuyển cấp N5–N1, lọc từ điển, lọc khóa học).
3. **Chia nhỏ tệp kiểm thử & script quá khổ:**
   - Tách `kotojp-core/tests/core_tests.rs` (2.998 dòng) theo 4 miền (`srs_fsrs_tests.rs`, `backup_sync_tests.rs`, `dict_kanji_tests.rs`, `exam_reading_tests.rs`).
   - Tách các bảng dữ liệu tĩnh trong `scripts/build-dictionary-pack.py` (1.854 dòng) và `scripts/build-vocab-curriculum.py` (1.620 dòng) sang `data/sources/`.

---

### Phase 5 (P2) — Đồng bộ phiên bản `v4.6.0`, Tài liệu & Phát hành sạch

- Đồng bộ phiên bản toàn repo: `python -X utf8 scripts/bump-version.py --set-version 4.6.0 --android-code 20`.
- Cập nhật chính xác 100% số liệu & kiến trúc trong `README.md` (mục Có gì mới `v4.6.0`, `120 bài đọc hiểu`, bảng macOS khớp kiến trúc thật, ảnh chụp mới sau khi tách Cài đặt), `docs/ARCHITECTURE.md`, `docs/USER_GUIDE_VI.md` và `CHANGELOG.md` (100% tiếng Việt).

---

## 3. Các quyết định cần xác nhận trước khi thực thi

| # | Quyết định | Phương án đề xuất |
| :-: | :--- | :--- |
| **1** | **Tách bản vá hay gộp 1 bản `v4.6.0`?** | Gộp trọn Phase 0 → Phase 5 vào **`v4.6.0`** (hoặc nếu muốn vá gấp tự cập nhật trước cho người dùng đang cài `v4.5.0`, có thể ra nhanh `v4.5.1` chỉ gồm Phase 0 trước). |
| **2** | **Chiến lược macOS trên `macos-15-intel`** | Cross-compile `x86_64` + `aarch64` rồi `lipo` thành **Universal DMG** (`arch: "universal"`); nếu GPUI/Metal SDK không cho cross-compile trên Intel thì giữ bản `x64` với nhãn trung thực + updater xử lý đúng. |
| **3** | **Vị trí trang "Cài đặt & Đồng bộ"** | Giữ **5 tab chính** và đặt nút bánh răng ⚙️ ở Sidebar (Desktop) / TopBar (Android & iOS) mở trang Cài đặt & Đồng bộ riêng. |

---

## 4. Kế hoạch nghiệm thu (Verification Plan)

### Kiểm thử tự động
- **Rust:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --message-format=short -q -- -D warnings`, `cargo test --workspace -q` (gồm test mới cho Windows ZIP→EXE hash swap, redirect `%2F`, `undo_last_review` + LWW, `check_typing_answer`, `import_anki_tsv`).
- **Android:** `cd appandroid-kt; .\gradlew.bat testDebugUnitTest lintDebug assembleDebug --console=plain -q` (gồm `UpdateVerifierTest` với URL redirect thật chứa `%2F` và Compose smoke test).
- **Python & Manifest:** `bump-version.py --check`, toàn bộ 4 script `--verify`, `sign-release-manifest.py self-test`, `package-windows-zip.py --self-test`.
- **CI/CD:** **7/7 jobs** trong `.github/workflows/ci.yml` (gồm `macOS Desktop` và `iOS App` chạy `xcodebuild test`) + `security.yml` đều **PASS**.

### Kiểm thử thủ công bắt buộc cho Self-Updater
1. **Android:** Cài bản build có `versionCode` thấp hơn 1 bậc → bấm **Kiểm tra cập nhật** → hết lỗi `"Từ chối chuyển hướng tới địa chỉ không an toàn."`, tải đủ 100% APK, qua SHA-256 + kiểm tra chữ ký và mở hộp thoại cài đặt.
2. **Windows:** Chạy bản build cũ hơn trỏ tới bản `v4.6.0` → tải `.zip`, giải nén, xác minh `exe_sha256`, `apply-update.ps1` thay thế thành công `KotoJP.exe` và mở lại đúng phiên bản mới (không rollback, không lỗi trong `update-apply.log`).
3. **macOS & iOS:** Kiểm tra `lipo -info` cho Universal binary + kiểm tra cập nhật trên `arm64`/`x86_64`; trên iOS bấm Kiểm tra cập nhật trong Cài đặt xác nhận verify Ed25519 thành công và mở được link AltStore/SideStore/GitHub Release.
