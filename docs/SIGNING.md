# Hướng dẫn ký số & phát hành (GitHub-First · 4 OS: Windows · macOS · Android · iOS)

Tài liệu này mô tả toàn bộ các lớp ký mật mã và quy trình phân phối cho **KotoJP v4.4.0** (100% mã nguồn mở miễn phí trên GitHub — không sử dụng pipeline Google Play Store, Apple App Store, TestFlight hay Microsoft Store):
1. **Ký Ed25519 cho manifest tự cập nhật** (xác minh chéo nền tảng)
2. **Ký Authenticode Windows, Bộ cài đặt, Winget & Scoop** (`KotoJP.exe`, `KotoJP-windows-x64-setup.exe`, `KotoJP-windows-x64.zip`)
3. **Ký Developer ID macOS, Notarization & Homebrew Cask** (`KotoJP.app`, `KotoJP-macos.dmg`)
4. **Ký Keystore Android** (1 tệp APK GitHub duy nhất `KotoJP-android.apk` có sẵn tự cập nhật Ed25519)
5. **Tệp IPA iOS chưa ký** (`KotoJP-ios-unsigned.ipa` cho AltStore / SideStore / TrollStore & tự biên dịch Xcode)

> **Quy tắc bảo mật:** Không bao giờ commit `.jks`, `.keystore`, `.pfx`, `.p12`, `.mobileprovision`, `.update-signing.key`, `keystore.properties` hay mật khẩu ký lên Git. Mọi mẫu tệp nhạy cảm đều bị chặn trong `.gitignore` và được CI `repo-hygiene` kiểm tra tự động.
> **Ghim CI:** Toàn bộ tham chiếu GitHub Actions `uses:` trong `.github/workflows/{ci,release,security}.yml` đều ghim theo **commit SHA 40 ký tự**. Các job macOS chạy trên `macos-15` có giới hạn timeout rõ ràng.

---

## 1. Ký Ed25519 cho Manifest tự cập nhật

Cả bản desktop và Android đều nhúng **khóa công khai Ed25519** từ [`release.config.json`](../release.config.json) khi biên dịch (`update_public_key_ed25519`). Khi phát hành, CI chạy `scripts/sign-release-manifest.py` để tạo và ký `manifest.json`, `manifest.json.sig` và `SHA256SUMS.txt` (bao gồm các mục tùy chọn `--windows-installer`, `--macos-dmg`, `--ios-ipa` mà vẫn tương thích ngược manifest v4).

```powershell
# Tạo mới / xoay cặp khóa Ed25519
python scripts/generate-update-keypair.py

# Tự kiểm tra ký manifest cục bộ
python -m pip install -r scripts/requirements-dev.txt
python scripts/sign-release-manifest.py self-test
```

---

## 2. Ký số Windows, Bộ cài đặt, Winget & Scoop

`apppc-rs/build.rs` nhúng biểu tượng và thông tin phiên bản qua `winres`. `scripts/sign-windows.ps1` ký Authenticode SHA-256 kèm dấu thời gian RFC 3161 (DigiCert) cho cả `KotoJP.exe` và bộ cài Inno Setup (`packaging/windows/KotoJP.iss`). Cả bản ZIP chạy trực tiếp (`scripts/package-windows-zip.py`) lẫn bộ cài Inno Setup đều đóng gói kèm `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt` và đủ 5 tệp trong `LICENSES/`.

```powershell
# Ký file thực thi
powershell -ExecutionPolicy Bypass -File .\scripts\sign-windows.ps1 `
  -TargetExe "dist\KotoJP.exe" `
  -PfxPath "C:\secure\kotojp-codesign.pfx" `
  -PfxPassword "<your-password>"

# Dựng bộ cài Inno Setup (trích xuất KotoJP/HuongDanSuDung.txt & LICENSES/ từ file ZIP trước)
iscc /DAppVersion=4.4.0 /DSourceExe=..\..\dist\KotoJP.exe /DGuideFile=..\..\dist\HuongDanSuDung.txt /DOutputDir=..\..\dist packaging\windows\KotoJP.iss

# Ký bộ cài đặt
powershell -ExecutionPolicy Bypass -File .\scripts\sign-windows.ps1 `
  -TargetExe "dist\KotoJP-windows-x64-setup.exe" `
  -PfxPath "C:\secure\kotojp-codesign.pfx" `
  -PfxPassword "<your-password>"
```

- **Manifest Winget** nằm tại `packaging/winget/` (`HoangPhuc-P.KotoJP*.yaml`).
- **Manifest Scoop** nằm tại `packaging/scoop/kotojp.json` (bản portable `KotoJP-windows-x64.zip`, `persist: ["kotojp_data"]`).
- `.github/workflows/release.yml` tự động điền mã băm SHA-256 thực và ngày phát hành vào `release-meta/winget/*.yaml`, `release-meta/scoop/kotojp.json` và `release-meta/homebrew/kotojp.rb` trong bản phát hành.

---

## 3. Ký số macOS, Notarization & Homebrew Cask (`scripts/package-macos-dmg.sh`)

Khi chưa cấu hình `MACOS_CERT_BASE64` và `MACOS_CERT_PASSWORD`, `package-macos-dmg.sh` thực hiện ký ad-hoc (`codesign --sign -`) để máy Apple Silicon chạy được bản build cục bộ/CI. Khi có secret, script sẽ nạp chứng chỉ Developer ID `.p12` vào keychain tạm, ký với `--options runtime --timestamp`, đóng gói `KotoJP-macos.dmg` (kèm `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt` và `LICENSES/`), gửi notarization bằng `xcrun notarytool submit --wait` và gắn vé bằng `xcrun stapler staple`.

```bash
bash scripts/package-macos-dmg.sh \
  --bin target/release/kotojp-desktop \
  --out dist/KotoJP-macos.dmg \
  --version 4.4.0 \
  --build 17
```

Manifest Homebrew Cask nằm tại `packaging/homebrew/kotojp.rb` (`cask "kotojp"`, `depends_on macos: ">= :ventura"`).

---

## 4. Ký số Android (`appandroid-kt` — 1 APK GitHub duy nhất)

KotoJP v4.4.0 phát hành **1 tệp APK GitHub duy nhất** (không còn flavor `play`/`sideload`). `appandroid-kt/app/build.gradle.kts` đọc thông tin ký từ `appandroid-kt/keystore.properties` (cục bộ) hoặc biến môi trường `ANDROID_KEYSTORE_*` (CI), bật `ENABLE_SELF_UPDATER = true`, tích hợp sẵn `net.i2p.crypto:eddsa` trong `main` và khai báo `REQUEST_INSTALL_PACKAGES` cho chức năng tự cập nhật APK có xác minh Ed25519.

```powershell
# Tạo keystore cục bộ (chỉ lần đầu; nhớ sao lưu offline!)
powershell -ExecutionPolicy Bypass -File .\scripts\generate-android-keystore.ps1

# Biên dịch lõi Rust native + APK release đã ký
cargo ndk -t arm64-v8a -t x86_64 -o appandroid-kt/app/src/main/jniLibs build -p kotojp-core --release
cd appandroid-kt
.\gradlew.bat testReleaseUnitTest assembleRelease --no-daemon
```

CI kiểm tra `REQUEST_INSTALL_PACKAGES` có mặt trong manifest đã gộp, xác minh chữ ký bằng `apksigner` và đưa tệp ra `dist/KotoJP-android.apk`.

---

## 5. Tệp IPA iOS chưa ký (`appios-swift`)

`.github/workflows/release.yml` dựng **tệp IPA chưa ký** (`KotoJP-ios-unsigned.ipa`) trên `macos-15` để người dùng cài qua **AltStore**, **SideStore** hoặc **TrollStore**, hoặc tự biên dịch và ký bằng Apple ID cá nhân trên Xcode:

```bash
cd appios-swift
./scripts/build-xcframework.sh
xcodegen generate
open KotoJP.xcodeproj
```

`Resources/Info.plist` khai báo `ITSAppUsesNonExemptEncryption = false`.

---

## 6. Danh sách Secrets trên GitHub Actions

Cấu hình tại **Settings → Secrets and variables → Actions** trong `HoangPhuc-P/Koto-JP`:

| Tên Secret | Nền tảng | Bắt buộc | Mục đích |
| :--- | :--- | :---: | :--- |
| `UPDATE_SIGNING_PRIVATE_KEY` | Tất cả | **Có** | Khóa riêng Ed25519 32-byte mã hóa Base64 (`scripts/.update-signing.key`) |
| `ANDROID_KEYSTORE_BASE64` | Android | **Có** | Tệp `kotojp-release.jks` mã hóa Base64 |
| `ANDROID_KEYSTORE_PASSWORD` | Android | **Có** | Mật khẩu Keystore |
| `ANDROID_KEY_ALIAS` | Android | **Có** | Alias khóa (mặc định: `kotojp`) |
| `ANDROID_KEY_PASSWORD` | Android | **Có** | Mật khẩu khóa |
| `WINDOWS_CERTIFICATE_BASE64` | Windows | Tùy chọn | Chứng chỉ Authenticode `.pfx` mã hóa Base64 |
| `WINDOWS_CERTIFICATE_PASSWORD` | Windows | Tùy chọn | Mật khẩu `.pfx` |
| `MACOS_CERT_BASE64` | macOS | Tùy chọn | Chứng chỉ `Developer ID Application` `.p12` mã hóa Base64 |
| `MACOS_CERT_PASSWORD` | macOS | Tùy chọn | Mật khẩu `.p12` |
| `MACOS_SIGN_IDENTITY` | macOS | Tùy chọn | Ghi đè chuỗi định danh ký (tự nhận diện nếu bỏ trống) |
| `APPLE_ID` / `APPLE_ID_PASSWORD` / `APPLE_TEAM_ID` | macOS | Tùy chọn | Thông tin Apple ID / Team ID cho `notarytool` |

---

## 7. Quy trình phát hành bản mới

1. Cập nhật [`CHANGELOG.md`](../CHANGELOG.md), [`README.md`](../README.md), [`THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md) và các tài liệu liên quan.
2. Đồng bộ số phiên bản trên toàn bộ manifest (`release.config.json`, crates Rust, Android `build.gradle.kts`, iOS `project.yml`, `shared-design/tokens.json`, `KotoJP.iss`, Winget YAML, Scoop JSON, Homebrew Cask):
   ```powershell
   python scripts/bump-version.py --set-version 4.4.0
   python scripts/bump-version.py --check
   ```
3. Commit, gắn thẻ và đẩy lên GitHub:
   ```powershell
   git add -A
   git commit -m "chore(release): v4.4.0"
   git tag v4.4.0
   git push origin main --tags
   ```
4. `.github/workflows/release.yml` sẽ tự kiểm tra đồng bộ phiên bản & secret, dựng Windows (ZIP + Inno Setup), macOS (`.dmg`), Android (1 APK ký), iOS (IPA chưa ký), ký `manifest.json` & `SHA256SUMS.txt`, điền SHA-256 thực vào Winget/Scoop/Homebrew, cập nhật nhánh `updater-metadata` và xuất bản GitHub Release.
