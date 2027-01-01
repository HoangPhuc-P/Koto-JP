<div align="center">

<img src="shared-design/app-icon.svg" width="88" height="88" alt="KotoJP Logo" />

# KotoJP

**Ứng dụng học tiếng Nhật & từ điển Việt–Nhật 100% offline & open-source (N5–N1 parity · 7.115 từ / 238 bài song ngữ · 450 ngữ pháp FSRS · 50 Dokkai · 23.000 từ điển & 2.136 Kanji Jōyō có FSRS)**

[![CI](https://github.com/HoangPhuc-P/Koto-JP/actions/workflows/ci.yml/badge.svg)](https://github.com/HoangPhuc-P/Koto-JP/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/HoangPhuc-P/Koto-JP?label=release&color=4F46E5)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/HoangPhuc-P/Koto-JP/total?color=059669)](https://github.com/HoangPhuc-P/Koto-JP/releases)
[![License: MIT (Code) / CC-BY-SA 4.0 (Data)](https://img.shields.io/badge/License-MIT%20(Code)%20%7C%20CC--BY--SA%204.0%20(Data)-4F46E5.svg)](LICENSE)
[![Rust Core](https://img.shields.io/badge/Core-Rust%20%2B%20SQLite%20FTS5-orange.svg)](kotojp-core/Cargo.toml)
[![Desktop](https://img.shields.io/badge/Desktop-GPUI%200.3%20(Win%20%7C%20macOS)-4338CA.svg)](apppc-rs/Cargo.toml)
[![Android](https://img.shields.io/badge/Android-Jetpack%20Compose-3DDC84.svg)](appandroid-kt/app/build.gradle.kts)
[![iOS](https://img.shields.io/badge/iOS-SwiftUI%20%2B%20WidgetKit-007AFF.svg)](appios-swift/)

<br />

[![Download for Windows](https://img.shields.io/badge/Windows_x64-Portable_ZIP_%26_Setup-4F46E5?style=for-the-badge&logo=windows&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest)
&nbsp;&nbsp;
[![macOS Releases](https://img.shields.io/badge/macOS_13+-DMG_%2F_Homebrew_Cask-111827?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases)
&nbsp;&nbsp;
[![Download for Android](https://img.shields.io/badge/Android_8+-APK_Signed-059669?style=for-the-badge&logo=android&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-android.apk)
&nbsp;&nbsp;
[![iOS SwiftUI](https://img.shields.io/badge/iOS_16+-AltStore_%2F_Xcode-007AFF?style=for-the-badge&logo=apple&logoColor=white)](https://github.com/HoangPhuc-P/Koto-JP/releases)

*100% Free Open-Source (GitHub-First) · 100% offline · Zero ads · Zero telemetry · Zen-Clean 5-tab UX · WCAG 2.1 AA+/AAA Light & Dark*

</div>

---

## Download Latest Release

| Platform | Asset / Channel | Requirements | Quick Install |
| :--- | :--- | :--- | :--- |
| **Windows PC (Portable)** | [**`KotoJP-windows-x64.zip`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64.zip) | Windows 10 / 11 (x64) | Extract the `KotoJP` folder and run **`KotoJP.exe`** (keeps data in `kotojp_data/`). Scoop manifest in `packaging/scoop/kotojp.json`. |
| **Windows PC (Installer)** | [**`KotoJP-windows-x64-setup.exe`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-windows-x64-setup.exe) | Windows 10 / 11 (x64) | Inno Setup installer (preserves `kotojp_data/` on upgrade; Winget manifests in `packaging/winget/`). |
| **macOS** | [GitHub Releases](https://github.com/HoangPhuc-P/Koto-JP/releases) (`KotoJP-macos.dmg` when built) | macOS 13.0+ (Apple Silicon) | Download from Releases when attached, use Homebrew Cask (`packaging/homebrew/kotojp.rb`), or [build from source](#building-from-source). |
| **Android** | [**`KotoJP-android.apk`**](https://github.com/HoangPhuc-P/Koto-JP/releases/latest/download/KotoJP-android.apk) | Android 8.0+ (`arm64-v8a` / `x86_64`) | Single GitHub APK with built-in Ed25519 self-updater. Download on your phone, allow installation if prompted, and install. |
| **iOS** | [GitHub Releases](https://github.com/HoangPhuc-P/Koto-JP/releases) / Xcode | iOS 16.0+ | Sideload `KotoJP-ios-unsigned.ipa` (when attached to a release) via **AltStore / SideStore / TrollStore**, or build directly from `appios-swift/`. |

> **More:** [Latest Release Notes](https://github.com/HoangPhuc-P/Koto-JP/releases/latest) · [All Releases](https://github.com/HoangPhuc-P/Koto-JP/releases) · [Changelog](CHANGELOG.md) · [Hướng dẫn sử dụng (Tiếng Việt)](docs/USER_GUIDE_VI.md)

<details>
<summary><b>Verify Downloads & Auto-Update Security</b></summary>

Every tagged release is built in GitHub Actions (all actions pinned to full 40-char commit SHAs) and publishes Ed25519-signed `manifest.json`, `manifest.json.sig`, `SHA256SUMS.txt`, and updated Winget/Scoop/Homebrew manifests alongside the binaries (and on the `updater-metadata` branch). Desktop and Android in-app updaters automatically verify the Ed25519 signature, exact SHA-256 digest, version anti-downgrade rules, and preflight checks (`--self-test` + `.bak` rollback on Windows; signing-certificate pinning on Android) before applying updates.

</details>

---

## Có gì mới ở v4.4.0

**KotoJP v4.4.0** đánh dấu cột mốc **100% Free Open-Source (GitHub-First)** và **tương đồng dữ liệu & tính năng 100% cho cả 5 cấp JLPT N5 → N1**:

- **Pháp lý & Âm thanh sạch tuyệt đối:**
  - Tách minh bạch giấy phép: **Mã nguồn `MIT`** ([`LICENSE`](LICENSE)) / **Gói dữ liệu `data/*.json.gz` là `CC-BY-SA 4.0`** kèm toàn văn 5 giấy phép bắt buộc trong **`LICENSES/`** (đóng gói trong Windows ZIP, Inno Setup installer, và macOS DMG).
  - Gỡ bỏ hoàn toàn TTS trực tuyến bên thứ ba; thay bằng **Windows OneCore / SAPI offline** mặc định + tùy chọn **VOICEVOX Engine nội bộ (`http://127.0.0.1:50021`)** miễn phí, mã nguồn mở, giọng neural tự nhiên 100% cục bộ.
- **Tương đồng dữ liệu N5–N1 100% (`4,31 MB` vocab + dict + kanji, `0` placeholder):**
  - `data/vocab_data.json.gz` (**770.9 KB**): **7.115 từ vựng / 238 bài học song ngữ `JP (VI)`**, **100% `exampleRomaji` (7.115/7.115)**, ghi chú thuần tiếng Việt thống nhất (`Hán Việt:` / `Trọng âm`, **0 `EN:`**, **0 `HV:`**, **0** placeholder).
  - `data/grammar_n5_n1.json.gz` (**70.3 KB**): **450 mẫu ngữ pháp N5–N1** với **450/450 (100%) `blankPromptJp`**, tích hợp **SRS FSRS v5**.
  - `data/reading_n5_n1.json.gz` (**41.9 KB**): **50 bài Đọc hiểu Dokkai** (10 bài/cấp N5–N1) & **112 câu hỏi trắc nghiệm**.
  - `data/dict_core.json.gz` (**2,715.8 KB**): **23.000 mục từ**, **100% nghĩa Việt**, **100% ví dụ JP+VI**, **0** placeholder (thuần nguồn mở + `kotojp-cleanroom` `CC-BY-SA 4.0`).
  - `data/kanji_joyo.json.gz` (**927.3 KB**): **2.136/2.136 Kanji Jōyō** có gắn nhãn JLPT hợp lệ (`N5: 79, N4: 166, N3: 367, N2: 367, N1: 1.157`), nét vẽ **KanjiVG** & hệ thống ôn **`kanji_srs`** (FSRS v5).
- **Trải nghiệm học tập N5–N1 & Lịch sử thi thử:**
  - **Home theo đúng cấp mục tiêu** (hiển thị % thực của `N5..N1` + nút chuyển nhanh) & **Bản đồ làm chủ JLPT N5 → N1** (5 hàng × 5 trụ cột) trong Thống kê.
  - **Thi thử JLPT (4 phần)** có pool câu hỏi riêng theo cấp, lưu lịch sử vào **`exam_history`**, và hiển thị minh bạch phần nghe là **`"Nghe hiểu · TTS (聴解)"`**.
  - **Tập viết KanjiVG chấm điểm trực tiếp** gắn với **`kanji_srs`** ngay trong tab **Khóa học → Kanji N5–N1**.
- **Phân phối Git-First, Bảo mật & Kiến trúc gọn gàng:**
  - **1 APK Android GitHub duy nhất** (luôn bật Ed25519 self-updater), **AltStore/SideStore/Xcode** cho iOS (`.ipa` chưa ký), cùng manifest **Winget**, **Scoop** (`packaging/scoop/kotojp.json`), và **Homebrew Cask** (`packaging/homebrew/kotojp.rb`).
  - **0 lỗ hổng bảo mật RustSec** (`zip 9.10.1`, `rusqlite 0.44.0`, `curve25519-dalek 4.1.4`, `zbus 5.19.3/6.12.0`); toàn bộ GitHub Actions được ghim full 40-char commit SHA; macOS runners chuyển sang `macos-15`.
  - Chia nhỏ 5 God files (`backup/{mod,codec,merge}.rs`, `courses/` trên PC/Android/iOS, và tách controller cho `KotoJpViewModel.kt`).

*Lưu ý trung thực:* Bản phát hành Windows/macOS/iOS chưa ký chứng chỉ trả phí (Windows có thể hiện cảnh báo SmartScreen, macOS Gatekeeper, iOS cài qua AltStore/SideStore hoặc tự build Xcode).

---

## Five Zen-Clean Screens (1:1 Across All 4 OSes)

| Tab | Focus |
| :--- | :--- |
| **1. Hôm nay** | Placement Test 2 phút, quick `N5..N1` switcher, **level-scoped target progress card** (Vocab/Kanji/Grammar/Reading/Best Mock), 3-step Daily Checklist (Kana step only for `BEGINNER`), Streak Freeze shields (max 3), Leech nudge & 3 suggested lessons |
| **2. Tra cứu** | 23,000-word dict (100% JP+VI examples, 0 placeholders) + 7,115 vocab + 2,136/2,136 JLPT-tagged Jōyō Kanji with interactive **KanjiVG stroke drawing grader**, JLPT filters, deinflection, Pitch Accent, 10-form Conjugation, `+ Thêm vào SRS` |
| **3. Luyện tập** | **Flashcard** (Hoàn tác, Shuffle, notes), **Quiz** (`0.75x/1.0x`, replay, hide-text, `fill_blank`), **Typing** (live Romaji→Hiragana IME), & **Thi thử JLPT** (strict per-level `quick` 20Q / `full` 40Q, timer, **`Nghe hiểu · TTS (聴解)`**, `exam_history`, `+ Thêm câu sai vào SRS`) |
| **4. Khóa học** | **Từ vựng** (238 bilingual lessons + **Từ của tôi**), **Kanji N5–N1** (`kanji_srs` FSRS v5 + KanjiVG practice canvas), **Ngữ pháp** (450 patterns, **FSRS v5**, 450/450 cloze quiz), **Đọc hiểu Dokkai** (50 passages / 112 MCQs), & **Bảng chữ cái** (Hiragana/Katakana + mini-quiz) |
| **5. Thống kê** | **Bản đồ làm chủ JLPT N5 → N1** (5×5 pillars), **Lịch sử Thi thử**, 30-day heatmap, 14-day Forecast, Maturity bar, Leech list, collapsible **Cài đặt SRS nâng cao**, **VOICEVOX (`127.0.0.1:50021`)** / offline TTS, **2-Way Cloud Sync** (`.kotojp`/`.kotojp.enc`), **QR LAN Sync**, **Anki `.tsv`**, and in-app **Licenses (`MIT`/`CC-BY-SA 4.0`) & Privacy Policy** |

---

## Architecture

```text
+-------------------------------------------------------------------------+
|   shared-design/ & data/{vocab,dict_core,kanji_joyo,grammar,reading}    |
|  7,115/238 bilingual · 450 grammar · 50 dokkai · 23k dict · 2,136 kanji |
+------------------------------------+------------------------------------+
                                     |
        +----------------------------+----------------------------+
        v                            v                            v
+------------------+      +----------------------+      +-------------------+
| apppc-rs/ (PC)   |      | appandroid-kt/       |      | appios-swift/     |
| GPUI 0.3         |      | Kotlin + Compose M3  |      | SwiftUI + Widget  |
| Win D3D11 /      |      | Single GitHub APK    |      | iCloud Drive /    |
| macOS Metal      |      | CameraX + ZXing QR   |      | Files · AVSpeech  |
| VOICEVOX/OneCore |      | Glance + WorkManager |      | TLS-Pinned QR     |
+--------+---------+      +----------+-----------+      +---------+---------+
         | Direct Rust crate         | UniFFI + JNA (.so)         | UniFFI XCFramework
         +---------------------------+----------------------------+
                                     v
                        +---------------------------+
                        |       kotojp-core/        |
                        |  SQLite FTS5 · FSRS v5    |
                        |  kanji_srs · exam_history |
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
| `data/*.json.gz` | Canonical offline packs (`CC-BY-SA 4.0`, SHA-256 `*.provenance.json` sidecars): `vocab_data` (770.9 KB, 7,115 words / 238 bilingual lessons), `dict_core` (2,715.8 KB, 23,000 entries / 0 placeholders), `kanji_joyo` (927.3 KB, 2,136/2,136 JLPT-tagged kanji), `grammar_n5_n1` (70.3 KB, 450/450 cloze), `reading_n5_n1` (41.9 KB, 50 passages / 112 MCQs); build-time overlay `cleanroom_vi_overrides` (1,070.9 KB, 14,176 entries, excluded from Android APK runtime assets) |
| `LICENSES/` | Verbatim third-party license texts (`CC-BY-SA-4.0.txt`, `OFL-1.1.txt`, `Apache-2.0.txt`, `MPL-2.0.txt`, `BSD-3-Clause.txt`) |
| `kotojp-core/` | Shared Rust library (`db/` incl. `backup/{mod,codec,merge}.rs`, `kanji_srs.rs`, `exam.rs`; `fsrs`, `kana`, `japanese`, `romaji`, `deinflect`, `conjugate`, `sync`, `kanji_draw`, `models`, `error`, `uniffi-bindgen`) |
| `kotojp-ui/` | Pure Rust **GPUI 0.3** (`gpui-component`) Zen-Clean desktop UI, modular `screens/courses/` (incl. `kanji.rs`), 2-pane Quick Dictionary, QR renderer & headless `#[gpui::test]` E2E flows |
| `apppc-rs/` | Native Windows & macOS Desktop host (`KotoJP.exe` / `KotoJP.app`, OneCore/SAPI + local **VOICEVOX `127.0.0.1:50021`** via `rodio`, macOS `say`, 2-way Cloud Sync, diagnostics, QR LAN sync host, signed `updater/`) |
| `appandroid-kt/` | Native Android app (`vn.kotojp.app`, single GitHub APK with Ed25519 self-updater, Jetpack Compose M3, split controllers & `ui/screens/courses/`, Glance Widget, WorkManager) |
| `appios-swift/` | Native iOS app (`vn.kotojp.app`, SwiftUI, split `Sources/Views/Courses/`, WidgetKit, `KotoJPCore.xcframework`, unsigned `.ipa` for AltStore/SideStore/Xcode) |
| `packaging/` | Windows Inno Setup (`windows/KotoJP.iss`), **Winget** (`winget/*.yaml`), **Scoop** (`scoop/kotojp.json`), & **Homebrew Cask** (`homebrew/kotojp.rb`) |
| `shared-design/` | Design tokens (`tokens.json`), `app-icon.svg`, `icons/app-icon.png`, 32 SVG UI icons, and `generate_icons.py` |
| `scripts/` | Data pack builders, `bump-version.py`, `package-windows-zip.py`, `package-macos-dmg.sh`, `sign-release-manifest.py`, `requirements-dev.txt` |
| `docs/` | Technical architecture, GitHub-First signing guide, and Vietnamese user guide |
| `release.config.json` | Single source of truth for GitHub repo, version (`4.4.0`), build/`versionCode` (`17`), and Ed25519 public key |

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
cargo clippy --workspace --all-targets --message-format=short -q -- -D warnings
cargo test --workspace -q

# Windows desktop build & self-test
cargo build -p kotojp-desktop --release
.\target\release\kotojp-desktop.exe --self-test --self-test-out "$env:TEMP\selftest.txt"

# Android build (single GitHub APK)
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

Original source code is licensed under the [MIT License](LICENSE). Compiled offline data packs (`data/*.json.gz`) are distributed under **CC-BY-SA 4.0** (`LICENSES/CC-BY-SA-4.0.txt`). Bundled fonts (**Be Vietnam Pro**, **Noto Sans JP**), FSRS v5 algorithm formulas, icon geometry, and libraries are attributed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) with full license texts under `LICENSES/`.
