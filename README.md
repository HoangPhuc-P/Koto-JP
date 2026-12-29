<div align="center">

<img src="shared-design/app-icon.svg" width="88" height="88" alt="KotoJP Logo" />

# KotoJP

**Ứng dụng học tiếng Nhật & từ điển Việt–Nhật offline (7.115 từ N5–N1 · 238 bài học · 450 ngữ pháp FSRS · 50 bài Đọc hiểu Dokkai · 23.000 từ điển & 2.136 Kanji Jōyō)**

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

## Có gì mới ở v4.2.0

**KotoJP** là ứng dụng học tiếng Nhật và tra từ điển offline, không quảng cáo, không theo dõi, dùng chung lõi Rust (`kotojp-core`). Các nâng cấp lớn trong chu kỳ **v4.2.0**:

- **Mở rộng & làm sạch sâu dữ liệu offline (`4,38 MB` vocab + dict + kanji + `111,8 KB` grammar & reading):**
  - `data/grammar_n5_n1.json.gz` (69.9 KB): **450 mẫu ngữ pháp N5–N1** (`N5: 80, N4: 85, N3: 105, N2: 100, N1: 80`, bảo toàn nguyên vẹn 150 ID cũ), **395/450 (87,8%)** có `blankPromptJp`, tích hợp **SRS FSRS v5** riêng.
  - `data/reading_n5_n1.json.gz` (41.9 KB): **50 bài Đọc hiểu Dokkai** (10 bài/cấp N5–N1) & **112 câu hỏi trắc nghiệm** có Furigana, bản dịch Việt và từ vựng trọng tâm.
  - `data/vocab_data.json.gz` (812.0 KB): **7.115 từ vựng / 238 bài học** (giữ nguyên 807 ID N3, SHA-256 `f1b8d98fdfbe41e018099d4501537abe95b8482d30f92640948ffa08f68b965a`), **100% Hán Việt từ nguồn mở MIT**, **96,56%** câu `fill_blank`, đáp án nhiễu thông minh theo từ loại.
  - `data/dict_core.json.gz` (2.741.7 KB): **23.000 mục từ**, `100%` nghĩa Việt, **0** trùng lặp hoa/thường (giảm từ 203), **23.000/23.000 (100%)** ví dụ JP+VI thuần giấy phép mở mặc định (loại bỏ hoàn toàn nguồn giấy phép không rõ ràng; `cleanroom_vi_overrides.json.gz` chỉ dùng lúc build và được loại khỏi APK/AAB).
- **Tính năng học tập toàn diện 1:1 trên 4 nền tảng:**
  - **Thi thử JLPT (4 phần)** (`Nhanh 20 câu` / `Đầy đủ 40 câu`, đếm ngược, `Choukai`, chấm điểm đạt & `+ Thêm câu sai vào SRS`) + **Placement Test 2 phút**.
  - **Tập viết KanjiVG chấm điểm trực tiếp** (phát hiện nét ngược, nhận xét tiếng Việt) + **Lộ trình 3 bước hôm nay** + **Streak Freeze** (tối đa 3 khiên).
  - **Đồng bộ Cloud 2 chiều thực sự** (đọc → gộp LWW → ghi nguyên tử, hỗ trợ mã hóa mật khẩu `.kotojp.enc` **`KOTOENC2:`** PBKDF2-HMAC-SHA256 600k + AES-256-GCM, tương thích đọc `KOTOENC1:`) + **Giới thiệu, Giấy phép & Quyền riêng tư** ngay trong app.
- **Nâng cấp kỹ thuật nền tảng:**
  - **Rust Core:** Tách kết nối SQLite **WAL R/W split** chống nghẽn khi tìm kiếm song song với ghi/đồng bộ & tăng tốc nạp pack bằng `BulkImportGuard`.
  - **Windows / macOS Desktop:** Phát âm nội tiến trình **`rodio`** (xóa bỏ PowerShell WPF), ưu tiên giọng **OneCore**, bộ đệm offline **100 MB**, macOS **`libc::statvfs`**, xuất log chẩn đoán cục bộ.
  - **Android:** Tách flavor **`play`** (`app-play-release.aab`, CI xác minh **0** `REQUEST_INSTALL_PACKAGES`) vs **`sideload`** (`app-sideload-release.apk`).
  - **iOS:** Đủ tính năng 1:1 SwiftUI + `CloudFolderSyncManager` (iCloud Drive / Files security-scoped bookmark + `NSFileCoordinator`).

*Lưu ý trung thực:* Bản phát hành trên Windows/macOS/iOS chưa ký chứng chỉ trả phí (nên Windows có thể hiện cảnh báo SmartScreen, macOS Gatekeeper). Các tính năng Android/iOS mới được biên dịch và kiểm chứng qua GitHub Actions CI.

---

## Five Zen-Clean Screens (1:1 Across All 4 OSes)

| Tab | Focus |
| :--- | :--- |
| **1. Hôm nay** | Placement Test 2 phút, onboarding JLPT, 3-step Daily Checklist, Streak Freeze shields (max 3), KPI cards, Leech nudge & 3 suggested lessons |
| **2. Tra cứu** | 23,000-word dict (100% JP+VI examples, 0 dup-case, strict open-license default) + 7,115 vocab + 2,136 Jōyō Kanji with interactive **KanjiVG stroke drawing grader**, JLPT filters, deinflection, Pitch Accent, 10-form Conjugation, `+ Thêm vào SRS` |
| **3. Luyện tập** | **Flashcard** (Hoàn tác, Shuffle, notes), **Quiz** (`0.75x/1.0x`, replay, hide-text, 96.56% `fill_blank`), **Typing** (live Romaji→Hiragana IME), & **Thi thử JLPT** (4 sections incl. `choukai`, quick/full, timer, `+ Thêm câu sai vào SRS`) |
| **4. Khóa học** | **Từ vựng** (238 themed lessons + **Từ của tôi**), **Ngữ pháp** (450 patterns, **FSRS v5 SRS**, `fill_blank` quiz), **Đọc hiểu Dokkai** (50 passages / 112 MCQs, Furigana & translation toggles), & **Bảng chữ cái** (Hiragana/Katakana + mini-quiz) |
| **5. Thống kê** | 30-day heatmap, 14-day Forecast, Maturity bar, Leech list, collapsible **Cài đặt SRS nâng cao**, `rodio` audio + 100 MB offline cache (Win), **2-Way Cloud Sync** (`.kotojp`/`.kotojp.enc`), **QR LAN Sync**, **Anki `.tsv`**, and in-app **Licenses & Privacy Policy** |

---

## Architecture

```text
+-------------------------------------------------------------------------+
|   shared-design/ & data/{vocab,dict_core,kanji_joyo,grammar,reading}    |
|  7,115/238 lessons · 450 grammar · 50 dokkai · 23k dict · 2,136 kanji   |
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
| `data/*.json.gz` | Canonical offline packs (with SHA-256 `*.provenance.json` sidecars): `vocab_data` (812.0 KB, 7,115 words / 238 lessons), `dict_core` (2,741.7 KB, 23,000 entries / 100% JP+VI examples), `kanji_joyo` (927.8 KB, 2,136 kanji), `grammar_n5_n1` (69.9 KB, 450 patterns), `reading_n5_n1` (41.9 KB, 50 passages / 112 MCQs); build-time MIT overlay `cleanroom_vi_overrides` (1,070.9 KB, 14,176 entries, excluded from APK/AAB) |
| `kotojp-core/` | Shared Rust library (`db/`, `fsrs`, `kana`, `japanese`, `romaji`, `deinflect`, `conjugate`, `sync`, `models`, `error`, `uniffi-bindgen`) |
| `kotojp-ui/` | Pure Rust **GPUI 0.3** (`gpui-component`) Zen-Clean desktop UI, 2-pane Quick Dictionary, Kana & Grammar tabs, QR renderer & headless `#[gpui::test]` E2E flows |
| `apppc-rs/` | Native Windows & macOS Desktop host (`KotoJP.exe` / `KotoJP.app`, `rodio`/OneCore/say TTS, 100 MB offline cache, 2-way Cloud Sync, diagnostics, QR LAN sync host, signed `updater/`) |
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

# Android build (play & sideload flavors)
cargo ndk -t arm64-v8a -t x86_64 -o appandroid-kt/app/src/main/jniLibs build -p kotojp-core --release
cd appandroid-kt; .\gradlew.bat testPlayDebugUnitTest testSideloadDebugUnitTest lintPlayDebug assemblePlayDebug assembleSideloadDebug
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
