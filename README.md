<div align="center">

<img src="shared-design/app-icon.svg" width="88" height="88" alt="KotoJP Logo" />

# KotoJP

**Ứng dụng học tiếng Nhật & từ điển Việt–Nhật offline (7.115 từ N5–N1 · 237 bài học · 150 mẫu ngữ pháp · Bảng chữ cái · 23.000 từ điển & 2.136 Kanji Jōyō)**

[![CI](https://github.com/HoangPhuc-P/Koto-JP/actions/workflows/ci.yml/badge.svg)](https://github.com/HoangPhuc-P/Koto-JP/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/HoangPhuc-P/Koto-JP?label=release&color=4F46E5)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/HoangPhuc-P/Koto-JP/total?color=059669)](https://github.com/HoangPhuc-P/Koto-JP/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-4F46E5.svg)](LICENSE)
[![Rust Core](https://img.shields.io/badge/Core-Rust%20%2B%20SQLite%20FTS5-orange.svg)](kotojp-core/Cargo.toml)
[![Desktop](https://img.shields.io/badge/Desktop-GPUI%200.3%20(Win%20%7C%20macOS)-4338CA.svg)](apppc-rs/Cargo.toml)
[![Android](https://img.shields.io/badge/Android-Jetpack%20Compose-3DDC84.svg)](appandroid-kt/app/build.gradle.kts)
[![iOS](https://img.shields.io/badge/iOS-SwiftUI%20%2B%20WidgetKit-007AFF.svg)](appios-swift/)

<br />

[![Download for Windows](https://img.shields.io/badge/Windows_x64-Portable_ZIP_%26_Setup-4F46E5?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest)
&nbsp;&nbsp;
[![Download for macOS](https://img.shields.io/badge/macOS_13+-DMG_Apple_Silicon-111827?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest)
&nbsp;&nbsp;
[![Download for Android](https://img.shields.io/badge/Android_8+-APK_Signed-059669?style=for-the-badge&logo=android&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-android.apk)
&nbsp;&nbsp;
[![iOS SwiftUI](https://img.shields.io/badge/iOS_16+-SwiftUI_%2F_TestFlight-007AFF?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest)

*100% offline · Zero ads · Zero telemetry · Zen-Clean 5-tab UX · WCAG 2.1 AA+/AAA Light & Dark*

</div>

---

## Download Latest Release

| Platform | Asset / Channel | Requirements | Quick Install |
| :--- | :--- | :--- | :--- |
| **Windows PC (Portable)** | [**`KotoJP-windows-x64.zip`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64.zip) | Windows 10 / 11 (x64) | Extract the `KotoJP` folder and run **`KotoJP.exe`** (keeps data in `kotojp_data/`). |
| **Windows PC (Installer)** | [**`KotoJP-windows-x64-setup.exe`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64-setup.exe) | Windows 10 / 11 (x64) | Inno Setup installer (preserves `kotojp_data/` on upgrade; Winget manifest in `packaging/winget/`). |
| **macOS** | [**`KotoJP-macos.dmg`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-macos.dmg) | macOS 13.0+ (Apple Silicon) | Open `.dmg` and drag **KotoJP** into `Applications` (stores data in `~/Library/Application Support/KotoJP`). |
| **Android** | [**`KotoJP-android.apk`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-android.apk) | Android 8.0+ (`arm64-v8a` / `x86_64`) | Download on your phone, allow installation if prompted, and install. |
| **iOS** | **TestFlight / `KotoJP-ios*.ipa`** | iOS 16.0+ | Build from `appios-swift/`, install via TestFlight (when Apple secrets are configured), or download workflow IPA artifact. |

> **More:** [Latest Release Notes](https://github.com/HoangPhuc-P/Koto-JP/releases/latest) · [All Releases](https://github.com/HoangPhuc-P/Koto-JP/releases) · [Changelog](CHANGELOG.md) · [Hướng dẫn sử dụng (Tiếng Việt)](docs/USER_GUIDE_VI.md)

<details>
<summary><b>Verify Downloads & Auto-Update Security</b></summary>

Every tagged release is built in GitHub Actions and publishes Ed25519-signed `manifest.json` and `manifest.json.sig` alongside the binaries (and on the `updater-metadata` branch). Desktop and Android in-app updaters automatically verify the Ed25519 signature, exact SHA-256 digest, version anti-downgrade rules, and preflight checks (`--self-test` + `.bak` rollback on Windows; signing-certificate pinning on Android) before applying updates.

</details>

---

## Có gì mới ở v4.1.0

**KotoJP** là ứng dụng học từ vựng và tra từ điển tiếng Nhật offline, không quảng cáo, không theo dõi, dùng chung lõi Rust (`kotojp-core`). Bản `4.1.0` bổ sung các cải thiện thiết thực cho người học phổ thông và thêm mã nguồn hỗ trợ macOS / iOS (được build qua GitHub Actions CI):

- **Dữ liệu offline được làm sạch (`3,57 MB` vocab + dict + kanji + `22 KB` grammar):**
  - `data/vocab_data.json.gz` (811.4 KB): **7.115 từ vựng chia thành 237 bài học theo chủ đề** (`1..237`) — N5: 666 từ (`1..27`), N4: 601 từ (`28..50`), N3: 807 từ biên soạn sẵn (`51..70`, giữ nguyên ID gốc), N2: 1.737 từ (`71..131`), N1: 3.304 từ (`132..237`). Đã sửa lỗi Hán Việt (`会 → HỘI`, `会社 → HỘI XÃ`, ...), sửa lỗi từ loại Katakana, chuẩn hóa NFC, sửa thêm một số Romaji ngày/thứ và bỏ ghi chú khuôn mẫu `"Từ vựng N*"`.
  - `data/dict_core.json.gz` (1,913.4 KB): **23.000 mục từ**, `100%` nghĩa tiếng Việt, **8.788** ví dụ JP+VI, **17.865** Pitch Accent, **503** từ mượn Gairaigo.
  - `data/kanji_joyo.json.gz` (927.7 KB): **2.136 Kanji Jōyō** có âm Hán Việt chuẩn hóa, nghĩa tiếng Việt và thứ tự nét KanjiVG.
  - `data/grammar_n5_n1.json.gz` (22.0 KB): **150 mẫu ngữ pháp** (`N5: 40, N4: 35, N3: 30, N2: 25, N1: 20`).
- **Hỗ trợ 4 nền tảng (Windows & Android đã test cục bộ; macOS & iOS build qua CI):**
  - **Windows & macOS (`apppc-rs` + `kotojp-ui`):** GPUI 0.3 (`Direct3D 11` / `Metal`). Windows có nút mở cài giọng đọc (`ms-settings:speech`), tùy chọn audio dự phòng qua mạng (mặc định tắt), phím tắt `Ctrl+K` / `Ctrl+Shift+J`, gói ZIP portable và script Inno Setup / Winget. macOS dùng `say` TTS có sẵn, phím tắt `Cmd+K` trong app và script đóng gói `.dmg`.
  - **Android (`appandroid-kt`):** Kotlin + Jetpack Compose, `Tra KotoJP`, Widget, nhắc ôn theo giờ tự chọn, tự động sao lưu vào thư mục Cloud qua SAF, và metadata Fastlane.
  - **iOS (`appios-swift`):** Mã nguồn SwiftUI + WidgetKit + `KotoJPCore.xcframework`, `AVSpeechSynthesizer`, đồng bộ QR nội bộ, sao lưu iCloud Drive / Tệp, nhắc ôn tùy chỉnh giờ. *(Cần runner macOS trên CI để biên dịch và kiểm thử.)*
- **Dễ dùng hơn cho người mới:** Chọn trình độ mục tiêu (`Chưa biết chữ` / `N5`–`N1` / `Tất cả`) ngay khi mở app, sửa dòng trạng thái ngày đầu tiên, lọc JLPT trong Tra cứu & Luyện tập, nhóm danh sách 237 bài học theo cấp độ, thêm tab **Bảng chữ cái** (Hiragana/Katakana + mini-quiz), tìm kiếm + đánh dấu đã thuộc + trắc nghiệm Ngữ pháp.
- **Đồng bộ & sao lưu:** Đồng bộ QR qua Wi-Fi nội bộ (TLS + AES-256-GCM, gồm cả tiến độ ngữ pháp), tự sao lưu `.kotojp` ra thư mục OneDrive/Google Drive/iCloud sẵn có và xuất **Anki `.tsv`**.

*Lưu ý trung thực:* Bản phát hành trên Windows/macOS/iOS chưa ký chứng chỉ trả phí (nên Windows có thể hiện cảnh báo SmartScreen, macOS Gatekeeper). Dữ liệu N5/N4/N2/N1 và một số câu ví dụ Romaji tự động vẫn còn điểm cần trau chuốt thêm ở các bản sau.

---

## Five Zen-Clean Screens (1:1 Across All 4 OSes)

| Tab | Focus |
| :--- | :--- |
| **1. Hôm nay** | JLPT target & daily goal onboarding, accurate Hero card (`Sẵn sàng bắt đầu buổi học hôm nay!` on Day 0), 3 KPI cards, Leech nudge, and 3 target-scoped suggested lessons |
| **2. Tra cứu** | 23,000-word offline dictionary + 7,115 N5–N1 curriculum words + 2,136 Jōyō Kanji (KanjiVG strokes); JLPT filter chips, Latin/Romaji/VI/EN/Gairaigo search, deinflection, Pitch Accent contour, Kanji breakdown + compound jump, 10-form Conjugation, search history, `+ Thêm vào SRS`, and Quick Dictionary |
| **3. Luyện tập** | **Thẻ ghi nhớ** (hide ratings until flip, **Hoàn tác**, Shuffle, personal notes, auto-speak), **Trắc nghiệm** (4 modes linked to daily goal & streak), & **Gõ đáp án** (live Romaji→Hiragana IME), with JLPT filters and grouped lesson picker |
| **4. Khóa học** | **Từ vựng** (237 bài học theo chủ đề từ N5–N1 + **Từ của tôi**), **Ngữ pháp** (150 mẫu có tìm kiếm, `Đã thuộc`, thanh tiến độ & Grammar Quiz), và **Bảng chữ cái** (Hiragana/Katakana + mini-quiz) |
| **5. Thống kê** | 30-day activity heatmap, 14-day SRS Review Forecast, Maturity bar, clickable Leech words, Study Settings, Audio settings (incl. Windows speech settings / optional online fallback), custom reminder time, **1-Tap QR Code LAN Sync**, Cloud folder auto-backup, **Anki `.tsv` Export**, `.kotojp` Backup/Restore, and passive daily Auto-Update |

---

## Architecture

```text
+-------------------------------------------------------------------------+
|       shared-design/ & data/{vocab,dict_core,kanji_joyo,grammar}        |
|  WCAG AA+/AAA tokens · 32 icons · 7,115/237 lessons · 23k dict · 2,136  |
+------------------------------------+------------------------------------+
                                     |
        +----------------------------+----------------------------+
        v                            v                            v
+------------------+      +----------------------+      +-------------------+
| apppc-rs/ (PC)   |      | appandroid-kt/       |      | appios-swift/     |
| GPUI 0.3         |      | Kotlin + Compose M3  |      | SwiftUI + Widget  |
| Win D3D11 /      |      | QuickLookupActivity  |      | iCloud Drive /    |
| macOS Metal      |      | CameraX + ZXing QR   |      | Files · AVSpeech  |
| QR LAN Sync Host |      | Glance + WorkManager |      | TLS-Pinned QR     |
+--------+---------+      +----------+-----------+      +---------+---------+
         | Direct Rust crate         | UniFFI + JNA (.so)         | UniFFI XCFramework
         +---------------------------+----------------------------+
                                     v
                        +---------------------------+
                        |       kotojp-core/        |
                        |  SQLite FTS5 · FSRS v5    |
                        |  Kana · Grammar · Anki    |
                        |  Romaji IME · Deinflect   |
                        |  Conjugate · AES-256-GCM  |
                        +---------------------------+
```

See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) for detailed module documentation.

---

## Repository Structure

| Path | Description |
| :--- | :--- |
| `data/*.json.gz` | Canonical offline packs: `vocab_data` (811.4 KB, 7,115 words / 237 lessons), `dict_core` (1,913.4 KB, 23,000 entries), `kanji_joyo` (927.7 KB, 2,136 kanji), `grammar_n5_n1` (22.0 KB, 150 patterns) |
| `kotojp-core/` | Shared Rust library (`db/`, `fsrs`, `kana`, `japanese`, `romaji`, `deinflect`, `conjugate`, `sync`, `models`, `error`, `uniffi-bindgen`) |
| `kotojp-ui/` | Pure Rust **GPUI 0.3** (`gpui-component`) Zen-Clean desktop UI, 2-pane Quick Dictionary, Kana & Grammar tabs, QR renderer & headless `#[gpui::test]` E2E flows |
| `apppc-rs/` | Native Windows & macOS Desktop host (`KotoJP.exe` / `KotoJP.app`, SAPI/say TTS, QR LAN sync host, signed `updater/`) |
| `appandroid-kt/` | Native Android app (`vn.kotojp.app`, Jetpack Compose M3, Glance Widget, WorkManager, Play Store `fastlane/` metadata) |
| `appios-swift/` | Native iOS app (`vn.kotojp.app`, SwiftUI, WidgetKit, `KotoJPCore.xcframework`, App Store `fastlane/` metadata) |
| `packaging/` | Windows Inno Setup script (`windows/KotoJP.iss`) & Winget manifests (`winget/*.yaml`) |
| `shared-design/` | Design tokens (`tokens.json`), `app-icon.svg`, `icons/app-icon.png`, 32 SVG UI icons, and `generate_icons.py` |
| `scripts/` | Data pack builders, `bump-version.py`, `package-windows-zip.py`, `package-macos-dmg.sh`, `sign-release-manifest.py`, `requirements-dev.txt` |
| `docs/` | Technical architecture, 4-OS signing guide, and Vietnamese user guide |
| `release.config.json` | Single source of truth for GitHub repo, version, build/`versionCode`, and Ed25519 public key |

---

## Building from Source

### Prerequisites

- **Rust toolchain** (`rustup`, `cargo`, `rustc`)
- **Python 3.10+** (`pip install -r scripts/requirements-dev.txt` for signing & YAML checks)
- **Windows:** Inno Setup 6 (optional, for `packaging/windows/KotoJP.iss`)
- **macOS:** Xcode Command Line Tools (`sips`, `iconutil`, `hdiutil`) + `xcodegen` (for iOS)
- **Android:** JDK 21 + Android SDK (`compileSdk 35`) + `cargo-ndk`

```powershell
# Rust core + desktop checks
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

# Windows desktop build & self-test
cargo build -p kotojp-desktop --release
.\target\release\kotojp-desktop.exe --self-test --self-test-out "$env:TEMP\selftest.txt"

# Android build
cargo ndk -t arm64-v8a -t x86_64 -o appandroid-kt/app/src/main/jniLibs build -p kotojp-core --release
cd appandroid-kt; .\gradlew.bat testDebugUnitTest lintDebug assembleDebug
```

```bash
# macOS DMG packaging
cargo build -p kotojp-desktop --release
bash scripts/package-macos-dmg.sh --bin target/release/kotojp-desktop --out dist/KotoJP-macos.dmg

# iOS XCFramework + Simulator project
cd appios-swift && ./scripts/build-xcframework.sh && xcodegen generate
```

See [docs/SIGNING.md](docs/SIGNING.md) for Windows, macOS, Android, and iOS signing and CI/CD secret setup.

---

## License & Attributions

Source code is licensed under the [MIT License](LICENSE). Bundled fonts (**Be Vietnam Pro**, **Noto Sans JP**), FSRS v5 algorithm formulas, icon geometry, and libraries are attributed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
