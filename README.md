<div align="center">

<img src="shared-design/app-icon.svg" width="88" height="88" alt="Logo KotoJP" />

# KotoJP

**Ứng dụng học tiếng Nhật JLPT N5–N1 & từ điển Việt–Nhật 100% offline, mã nguồn mở miễn phí**

[![CI](https://github.com/HoangPhuc-P/Koto-JP/actions/workflows/ci.yml/badge.svg)](https://github.com/HoangPhuc-P/Koto-JP/actions/workflows/ci.yml)
[![Phiên bản mới nhất](https://img.shields.io/github/v/release/HoangPhuc-P/Koto-JP?label=phi%C3%AAn%20b%E1%BA%A3n&color=4F46E5)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest)
[![Lượt tải](https://img.shields.io/github/downloads/HoangPhuc-P/Koto-JP/total?label=l%C6%B0%E1%BB%A3t%20t%E1%BA%A3i&color=059669)](https://github.com/HoangPhuc-P/Koto-JP/releases)
[![Giấy phép: MIT (Mã nguồn) / CC-BY-SA 4.0 (Dữ liệu)](https://img.shields.io/badge/Gi%E1%BA%A5y%20ph%C3%A9p-MIT%20%7C%20CC--BY--SA%204.0-4F46E5.svg)](LICENSE)

<br />

[![Tải Windows](https://img.shields.io/badge/T%E1%BA%A3i_Windows_x64-Portable_%26_B%E1%BB%99_c%C3%A0i-4F46E5?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest)
&nbsp;&nbsp;
[![macOS](https://img.shields.io/badge/macOS_13+-DMG_%2F_Homebrew-111827?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases)
&nbsp;&nbsp;
[![Tải Android APK](https://img.shields.io/badge/T%E1%BA%A3i_Android_8+-APK_Ch%C3%ADnh_th%E1%BB%A9c-059669?style=for-the-badge&logo=android&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-android.apk)
&nbsp;&nbsp;
[![iOS](https://img.shields.io/badge/iOS_16+-AltStore_%2F_Xcode-007AFF?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases)

*Miễn phí 100% · Không quảng cáo · Không thu thập dữ liệu · Dùng hoàn toàn không cần mạng · Giao diện Sáng & Tối rõ nét*

</div>

---

KotoJP được thiết kế riêng cho **người Việt tự học tiếng Nhật** từ cơ bản đến nâng cao (**N5 → N1**), gói gọn trong một ứng dụng nhẹ, đồng bộ 2 chiều giữa máy tính và điện thoại qua **mã QR Wi-Fi nội bộ** hoặc **thư mục đám mây riêng** (OneDrive / Google Drive / iCloud Drive).

- **7.115 từ vựng N5–N1** chia thành **238 bài học song ngữ Nhật–Việt**, đầy đủ phiên âm Romaji và ghi chú thuần Việt.
- **23.000 mục từ điển Việt–Nhật**, 100% có nghĩa tiếng Việt và câu ví dụ song ngữ sạch, kèm biểu đồ cao độ giọng đọc (Pitch Accent) và nguồn gốc từ mượn.
- **2.136 chữ Kanji Jōyō** gắn nhãn đầy đủ N5–N1, 100% âm Hán Việt chuẩn hóa, xem thứ tự nét, **tập viết chấm điểm trực tiếp** và ôn lặp lại ngắt quãng.
- **450 mẫu ngữ pháp N5–N1** (100% có câu hỏi điền chỗ trống) & **120 bài đọc hiểu Dokkai** (N5–N1, 317 câu trắc nghiệm kèm giải thích tiếng Việt).
- **142 chữ cái Hiragana & Katakana** có mẹo nhớ tiếng Việt, phát âm và bài trắc nghiệm nhanh.

### Giao diện thực tế

| **Hôm nay (Chế độ Sáng)** | **Tra cứu từ điển (Chế độ Tối)** | **Bản đồ làm chủ N5–N1 (Chế độ Tối)** |
| :---: | :---: | :---: |
| ![Màn hình Hôm nay chế độ Sáng](docs/screenshots/desktop-home-light.png) | ![Màn hình Tra cứu chế độ Tối](docs/screenshots/desktop-lookup-dark.png) | ![Bản đồ làm chủ JLPT N5-N1 chế độ Tối](docs/screenshots/desktop-stats-dark.png) |

---

## 1. Tải về & Cài đặt nhanh

| Thiết bị | Tệp cài đặt / Kênh phân phối | Yêu cầu | Cách cài đặt |
| :--- | :--- | :--- | :--- |
| **Windows (Chạy trực tiếp)** | [**`KotoJP-windows-x64.zip`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64.zip) | Windows 10 / 11 (x64) | Giải nén thư mục `KotoJP` rồi chạy **`KotoJP.exe`** (dữ liệu học lưu gọn trong `kotojp_data/`). Hỗ trợ **Scoop** (`packaging/scoop/kotojp.json`). |
| **Windows (Bộ cài đặt)** | [**`KotoJP-windows-x64-setup.exe`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64-setup.exe) | Windows 10 / 11 (x64) | Cài vào Start Menu, giữ nguyên dữ liệu khi nâng cấp. Hỗ trợ **Winget** (`packaging/winget/`). |
| **macOS** | [Trang phát hành GitHub](https://github.com/HoangPhuc-P/Koto-JP/releases) (`KotoJP-macos.dmg` khi có bản dựng) | macOS 13.0+ (Universal `arm64`/`x64`, fallback `x64` Intel) | Tải `.dmg` trên trang phát hành, cài qua **Homebrew Cask** (`packaging/homebrew/kotojp.rb`), hoặc tự biên dịch từ mã nguồn. |
| **Android** | [**`KotoJP-android.apk`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-android.apk) | Android 8.0+ (`arm64-v8a` / `x86_64`) | 1 tệp APK GitHub duy nhất có sẵn chức năng tự cập nhật an toàn. Tải về điện thoại, cho phép cài đặt ứng dụng và mở lên dùng ngay. |
| **iOS** | [Trang phát hành GitHub](https://github.com/HoangPhuc-P/Koto-JP/releases) / Xcode | iOS 16.0+ | Cài tệp `KotoJP-ios-unsigned.ipa` (khi đính kèm trong bản phát hành) qua **AltStore / SideStore / TrollStore**, hoặc tự biên dịch từ thư mục `appios-swift/`. |

> *Lưu ý trung thực:* Vì dự án phi lợi nhuận và không mua chứng chỉ thương mại hay đưa lên các kho ứng dụng trả phí, Windows có thể hiển thị cảnh báo **SmartScreen**, macOS hiển thị **Gatekeeper**, và iOS cần cài qua AltStore/SideStore hoặc tự ký bằng Apple ID cá nhân trên Xcode.

<details>
<summary><b>Kiểm tra an toàn & cơ chế cập nhật tự động</b></summary>

Mỗi bản phát hành theo thẻ Git được dựng tự động trên GitHub Actions (toàn bộ action đều ghim theo mã commit SHA 40 ký tự cố định) và xuất bản kèm `manifest.json`, chữ ký số **`manifest.json.sig` (Ed25519)**, tệp băm `SHA256SUMS.txt` cùng các tệp cấu hình Winget / Scoop / Homebrew đã cập nhật. Trình tự cập nhật trong ứng dụng trên Windows, macOS, Android và iOS (thông báo & mở AltStore/SideStore/GitHub) luôn ưu tiên `raw.githubusercontent.com/<repo>/updater-metadata/`, kiểm tra chữ ký Ed25519, URL Allowlist chặt theo `path`, mã băm SHA-256 chính xác (gồm cả `exe_sha256` sau giải nén trên Windows) và quy tắc chống hạ cấp phiên bản.

</details>

---

## 2. Năm màn hình học tập tối giản (Đồng bộ trên cả 4 hệ điều hành)

| Màn hình | Chức năng chính |
| :--- | :--- |
| **1. Hôm nay** | Bài kiểm tra xếp lớp 2 phút, nút chuyển nhanh `N5..N1`, **thẻ tiến độ theo đúng cấp mục tiêu** (Từ vựng, Kanji, Ngữ pháp, Đọc hiểu, Điểm thi thử cao nhất), lộ trình 3 bước mỗi ngày (chỉ hiện bước chữ cái khi chọn người mới), khiên bảo vệ chuỗi học (tối đa 3), nhắc ôn từ hay quên và 3 bài học đề xuất |
| **2. Tra cứu** | 23.000 mục từ điển (100% có nghĩa Việt và câu ví dụ Nhật–Việt, không còn dòng mẫu rỗng) + 7.115 từ giáo trình + 2.136 chữ Kanji Jōyō có **tập viết KanjiVG chấm điểm trực tiếp**, bộ lọc JLPT, **tự tách thể động từ/tính từ**, biểu đồ cao độ giọng đọc (Pitch Accent), bảng chia 10 thể và nút **`+ Thêm vào SRS`** |
| **3. Luyện tập** | **Thẻ ghi nhớ** (Hoàn tác, trộn thẻ, ghi chú cá nhân), **Trắc nghiệm 4 chế độ** (nghe tốc độ `0.75x/1.0x`, nghe lại, ẩn/hiện chữ, điền chỗ trống), **Gõ đáp án** (tự chuyển Romaji → Hiragana ngay khi gõ) và **Thi thử JLPT 4 phần** (kho câu hỏi riêng theo từng cấp, chế độ nhanh 20 câu / đầy đủ 40 câu, đồng hồ đếm ngược, phần **`Nghe hiểu · TTS (聴解)`**, lưu lịch sử thi thử và thêm câu sai vào ôn tập) |
| **4. Khóa học** | **Từ vựng** (238 bài song ngữ Nhật–Việt + mục **Từ của tôi**), **Kanji N5–N1** (ôn lặp lại ngắt quãng FSRS v5 kèm bảng tập viết KanjiVG), **Ngữ pháp** (450 mẫu kèm ôn FSRS v5 và bài tập điền chỗ trống 100%), **Đọc hiểu Dokkai** (120 bài đọc / 317 câu hỏi trắc nghiệm) và **Bảng chữ cái** (Hiragana/Katakana kèm bài trắc nghiệm nhanh) |
| **5. Thống kê** | **Bản đồ làm chủ JLPT N5 → N1** (5 hàng × 5 trụ cột), **Lịch sử Thi thử**, biểu đồ chuyên cần 30 ngày, dự báo ôn tập 14 ngày, thanh mức độ thành thạo và danh sách từ hay quên. Toàn bộ **Cài đặt học tập & SRS nâng cao**, giọng đọc **VOICEVOX nội bộ (`127.0.0.1:50021`)**, **Đồng bộ 2 chiều thư mục đám mây**, **Đồng bộ nhanh QR Wi-Fi**, **Nhập/Xuất thẻ Anki (`.tsv`)**, **Cập nhật ứng dụng** và **Giấy phép & Quyền riêng tư** được tách gọn vào nút bánh răng **⚙️ Cài đặt & Đồng bộ** |

---

## 3. Có gì mới ở phiên bản v4.6.0

- **Khôi phục tự cập nhật trên cả 4 hệ điều hành:** Sửa lỗi `"Từ chối chuyển hướng tới địa chỉ không an toàn."` trên Android (`UpdateVerifier.kt` chỉ kiểm tra path-traversal trên `uri.rawPath` thay vì cả query string, thêm `github-releases.githubusercontent.com`, ưu tiên `updater-metadata`); sửa lỗi Windows rollback âm thầm do so hash `.zip` với `KotoJP.exe` (bổ sung `exe_sha256` & ghi `update-apply.log`); hỗ trợ dựng macOS **Universal DMG (`arm64` + `x64`)** kèm fallback `x64` rõ ràng; và bổ sung `GithubAppUpdater.swift` (Ed25519 + AltStore/SideStore/GitHub) cùng `--ios-ipa` cho iOS.
- **Chuẩn hóa lõi học tập (`kotojp-core`):** Sửa `undo_last_review` bảo toàn `is_mastered`/`mastered_updated_at` và dùng tombstone đơn điệu để đồng bộ LWW 2 chiều không hồi sinh thẻ đã hoàn tác; mở rộng Undo cho **Kanji SRS** và **Ngữ pháp SRS**; dùng chung bộ chấm `check_typing_answer` trên Desktop/Android/iOS; bổ sung **`import_anki_tsv`** (nhập thẻ Anki `.tsv` vào `lesson = 0`).
- **Mở rộng Đọc hiểu Dokkai (100 → 120 bài, 317 câu trắc nghiệm):** Bổ sung 20 bài gốc sạch bản quyền (`CC-BY-SA 4.0`) tập trung vào **N3 (+4)**, **N2 (+8)** và **N1 (+8)**, giữ 100% khớp Furigana và chuẩn Unicode NFC (`data/reading_n5_n1.json.gz`: `120,5 KB`).
- **Tách riêng màn hình Cài đặt & Đồng bộ + UX tinh gọn:** Giữ nguyên 5 tab học tập chính và đưa toàn bộ cài đặt/đồng bộ/Anki/cập nhật/giấy phép ra nút ⚙️ (`Sidebar` trên Desktop, `TopBar`/toolbar trên Android & iOS); bổ sung chip `Kanji trong câu` bấm được trong Từ điển, hiển thị trợ từ mờ `が` trong Pitch Accent, và rút gọn nhãn gợi ý tìm kiếm.
- **Tăng cường kiểm thử & tách mô-đun:** Chia nhỏ `kotojp-core/tests/core_tests.rs` (3.423 dòng) thành 4 tệp test theo miền (`srs_fsrs_tests`, `backup_sync_tests`, `dict_kanji_tests`, `exam_reading_tests`), bổ sung `KotoJpInstrumentedSmokeTest.kt` cho Android và mở rộng `KotoJPTests.swift` cho iOS.

---

## 4. Tài liệu hữu ích

- [Hướng dẫn sử dụng chi tiết cho người học](docs/USER_GUIDE_VI.md)
- [Lịch sử cập nhật (`CHANGELOG.md`)](CHANGELOG.md)
- [Kiến trúc kỹ thuật (`docs/ARCHITECTURE.md`)](docs/ARCHITECTURE.md)
- [Hướng dẫn ký số & phát hành (`docs/SIGNING.md`)](docs/SIGNING.md)
- [Chính sách bảo mật (`SECURITY.md`)](SECURITY.md)
- [Hướng dẫn đóng góp (`CONTRIBUTING.md`)](CONTRIBUTING.md)
- [Quy tắc ứng xử cộng đồng (`CODE_OF_CONDUCT.md`)](CODE_OF_CONDUCT.md)

---

## 5. Dành cho lập trình viên

### Kiến trúc tổng quan

```text
+-------------------------------------------------------------------------+
|   shared-design/ & data/{vocab,dict_core,kanji_joyo,grammar,reading}    |
|  7.115/238 bài song ngữ · 450 ngữ pháp · 120 đọc hiểu · 23k từ · 2.136 Hán|
+------------------------------------+------------------------------------+
                                     |
        +----------------------------+----------------------------+
        v                            v                            v
+------------------+      +----------------------+      +-------------------+
| apppc-rs/ (PC)   |      | appandroid-kt/       |      | appios-swift/     |
| GPUI 0.3         |      | Kotlin + Compose M3  |      | SwiftUI + Widget  |
| Win D3D11 /      |      | 1 APK GitHub duy nhất|      | iCloud Drive /    |
| macOS Metal      |      | CameraX + ZXing QR   |      | Files · AVSpeech  |
| VOICEVOX/OneCore |      | Glance + WorkManager |      | QR TLS ghim SHA   |
+--------+---------+      +----------+-----------+      +---------+---------+
         | Crate Rust trực tiếp      | UniFFI + JNA (.so)         | UniFFI XCFramework
         +---------------------------+----------------------------+
                                     v
                        +---------------------------+
                        |       kotojp-core/        |
                        |  SQLite FTS5 · FSRS v5    |
                        |  kanji_srs · exam_history |
                        |  Kana · Ngữ pháp · Anki   |
                        |  Romaji IME · Tách thể    |
                        |  Chia 10 thể · AES-256-GCM|
                        +---------------------------+
```

Xem chi tiết từng mô-đun tại [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md).

### Cấu trúc thư mục

| Đường dẫn | Mô tả |
| :--- | :--- |
| `data/*.json.gz` | Các gói dữ liệu offline chuẩn (`CC-BY-SA 4.0`, kèm tệp kiểm chứng `*.provenance.json`): `vocab_data` (770,9 KB), `dict_core` (2.715,8 KB), `kanji_joyo` (927,3 KB), `grammar_n5_n1` (70,3 KB), `reading_n5_n1` (120,5 KB) và lớp phủ dữ liệu biên dịch `cleanroom_vi_overrides` (1.070,9 KB, không đưa vào APK Android) |
| `LICENSES/` | Toàn văn 5 giấy phép bên thứ ba bắt buộc (`CC-BY-SA-4.0.txt`, `OFL-1.1.txt`, `Apache-2.0.txt`, `MPL-2.0.txt`, `BSD-3-Clause.txt`) |
| `kotojp-core/` | Lõi Rust dùng chung cho cả 4 nền tảng (SQLite FTS5, FSRS v5 cho từ vựng/ngữ pháp/Kanji, thi thử, đọc hiểu, đồng bộ mã hóa, xuất Anki, UniFFI) |
| `kotojp-ui/` | Giao diện desktop thuần Rust **GPUI 0.3** (`gpui-component`), đã chia nhỏ các màn hình `screens/courses/`, cửa sổ tra nhanh và bộ kiểm thử E2E |
| `apppc-rs/` | Ứng dụng nền Windows & macOS (`KotoJP.exe` / `KotoJP.app`, giọng offline OneCore/SAPI + VOICEVOX nội bộ, macOS `say`, đồng bộ LAN QR, tự cập nhật Ed25519) |
| `appandroid-kt/` | Ứng dụng Android (`vn.kotojp.app`, 1 APK GitHub duy nhất, Jetpack Compose M3, đã tách controller & `ui/screens/courses/`, Glance Widget, WorkManager) |
| `appios-swift/` | Ứng dụng iOS (`vn.kotojp.app`, SwiftUI, WidgetKit, `KotoJPCore.xcframework`, xuất tệp `.ipa` chưa ký cho AltStore/SideStore/Xcode) |
| `packaging/` | Tệp đóng gói Inno Setup (`windows/KotoJP.iss`), **Winget** (`winget/*.yaml`), **Scoop** (`scoop/kotojp.json`) và **Homebrew Cask** (`homebrew/kotojp.rb`) |
| `shared-design/` | Biến thiết kế (`tokens.json`), logo `app-icon.svg`, `icons/app-icon.png`, 32 icon vector và script `generate_icons.py` |
| `scripts/` | Công cụ offline biên dịch gói dữ liệu, đồng bộ phiên bản (`bump-version.py`), đóng gói Windows/macOS và ký số manifest |
| `docs/` | Kiến trúc kỹ thuật, hướng dẫn ký số/phát hành và hướng dẫn sử dụng chi tiết cho người Việt |
| `release.config.json` | Nguồn sự thật duy nhất cho kho GitHub, phiên bản (`4.6.0`), mã build/`versionCode` (`20`) và khóa công khai Ed25519 |

<details>
<summary><b>Tự biên dịch từ mã nguồn (Building from Source)</b></summary>

#### Yêu cầu môi trường
- **Rust toolchain** (`rustup`, `cargo`, `rustc`)
- **Python 3.10+** (`pip install -r scripts/requirements-dev.txt` để kiểm tra YAML và ký manifest)
- **Windows:** Inno Setup 6 (tùy chọn, dùng cho `packaging/windows/KotoJP.iss`)
- **macOS:** Xcode Command Line Tools (`sips`, `iconutil`, `hdiutil`) + `xcodegen` (cho iOS)
- **Android:** JDK 21 + Android SDK (`compileSdk 35`) + `cargo-ndk`

```powershell
# Kiểm tra lõi Rust + giao diện desktop
cargo fmt --all --check
cargo clippy --workspace --all-targets --message-format=short -q -- -D warnings
cargo test --workspace -q

# Biên dịch & tự kiểm tra bản Windows Desktop
cargo build -p kotojp-desktop --release
.\target\release\kotojp-desktop.exe --self-test --self-test-out "$env:TEMP\selftest.txt"

# Biên dịch bản Android (1 APK GitHub duy nhất)
cargo ndk -t arm64-v8a -t x86_64 -o appandroid-kt/app/src/main/jniLibs build -p kotojp-core --release
cd appandroid-kt; .\gradlew.bat testDebugUnitTest lintDebug assembleDebug
```

```bash
# Đóng gói DMG trên macOS
cargo build -p kotojp-desktop --release
bash scripts/package-macos-dmg.sh --bin target/release/kotojp-desktop --out dist/KotoJP-macos.dmg

# Tạo XCFramework & dự án Xcode trên iOS
cd appios-swift && ./scripts/build-xcframework.sh && xcodegen generate
```

Xem chi tiết ký số và thiết lập secret CI/CD tại [docs/SIGNING.md](docs/SIGNING.md).

</details>

---

## 6. Giấy phép & Ghi công nguồn mở

- **Mã nguồn gốc** của KotoJP được phát hành theo giấy phép [**MIT License**](LICENSE).
- **Toàn bộ gói dữ liệu offline** (`data/*.json.gz`) được phân phối theo giấy phép **CC-BY-SA 4.0** ([`LICENSES/CC-BY-SA-4.0.txt`](LICENSES/CC-BY-SA-4.0.txt)).
- **Font chữ nhúng** (**Be Vietnam Pro**, **Noto Sans JP**) dùng giấy phép **SIL OFL-1.1** ([`LICENSES/OFL-1.1.txt`](LICENSES/OFL-1.1.txt)).
- Chi tiết ghi công thuật toán FSRS v5, các bộ dữ liệu từ điển/Kanji/Tatoeba, biểu tượng giao diện và danh sách thư viện nằm trong [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) cùng toàn văn các giấy phép tại thư mục [`LICENSES/`](LICENSES/).
