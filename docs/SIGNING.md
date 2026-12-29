# App Signing & Release Guide (4 OS: Windows · macOS · Android · iOS)

This document covers every cryptographic signing layer for **KotoJP v4.2.0**, locally and in GitHub Actions CI/CD:
1. **Ed25519 Update Manifest Signing** (cross-platform verification for auto-updates)
2. **Windows Authenticode Code Signing & Installer** (`KotoJP.exe`, `KotoJP-windows-x64-setup.exe`, Winget)
3. **macOS Developer ID Signing & Notarization** (`KotoJP.app`, `KotoJP-macos.dmg`)
4. **Android Release Keystore Signing** (`V1/V2/V3` APK & AAB + Play Store Fastlane)
5. **iOS Code Signing & TestFlight** (`KotoJP.ipa` + App Store Fastlane)

> **Security rule:** Never commit `.jks`, `.keystore`, `.pfx`, `.p12`, `.mobileprovision`, `.update-signing.key`, `keystore.properties`, or signing passwords to Git. All sensitive patterns are blocked by `.gitignore` and enforced by CI `repo-hygiene`.

---

## 1. Ed25519 Update Manifest Signing

Both desktop and Android apps embed the **Ed25519 public key** from [`release.config.json`](../release.config.json) at compile time (`update_public_key_ed25519`). On release, CI runs `scripts/sign-release-manifest.py` to generate and sign `manifest.json` and `SHA256SUMS.txt` (including optional `--windows-installer`, `--macos-dmg`, and `--ios-ipa` entries while remaining 100% backward-compatible with v4 manifests).

```powershell
# Generate / rotate Ed25519 keypair
python scripts/generate-update-keypair.py

# Verify manifest signing locally (tests both v4 compat & v5 4-OS manifests)
python -m pip install -r scripts/requirements-dev.txt
python scripts/sign-release-manifest.py self-test
```

---

## 2. Windows Code Signing, Installer & Winget

`apppc-rs/build.rs` embeds the icon and version metadata via `winres`. `scripts/sign-windows.ps1` applies SHA-256 Authenticode signing with DigiCert RFC 3161 timestamping to both `KotoJP.exe` and the Inno Setup installer (`packaging/windows/KotoJP.iss`).

```powershell
# Sign binary
powershell -ExecutionPolicy Bypass -File .\scripts\sign-windows.ps1 `
  -TargetExe "dist\KotoJP.exe" `
  -PfxPath "C:\secure\kotojp-codesign.pfx" `
  -PfxPassword "<your-password>"

# Build Inno Setup installer (extract KotoJP/HuongDanSuDung.txt from the portable ZIP first)
iscc /DAppVersion=4.2.0 /DSourceExe=..\..\dist\KotoJP.exe /DGuideFile=..\..\dist\HuongDanSuDung.txt /DOutputDir=..\..\dist packaging\windows\KotoJP.iss

# Sign installer
powershell -ExecutionPolicy Bypass -File .\scripts\sign-windows.ps1 `
  -TargetExe "dist\KotoJP-windows-x64-setup.exe" `
  -PfxPath "C:\secure\kotojp-codesign.pfx" `
  -PfxPassword "<your-password>"
```

Winget manifests live in `packaging/winget/` (`HoangPhuc-P.KotoJP*.yaml`). After publishing a release, replace the placeholder `InstallerSha256` with the real SHA-256 of `KotoJP-windows-x64-setup.exe` from `release-meta/SHA256SUMS.txt` before opening a PR to `microsoft/winget-pkgs`.

---

## 3. macOS Signing & Notarization (`scripts/package-macos-dmg.sh`)

When `MACOS_CERT_BASE64` and `MACOS_CERT_PASSWORD` are unset, `package-macos-dmg.sh` performs ad-hoc signing (`codesign --sign -`) so Apple Silicon executes local/CI builds cleanly. When secrets are configured, it imports the Developer ID `.p12` into a temporary keychain, signs with `--options runtime --timestamp`, builds `KotoJP-macos.dmg`, submits via `xcrun notarytool submit --wait`, and staples the ticket via `xcrun stapler staple`.

```bash
bash scripts/package-macos-dmg.sh \
  --bin target/release/kotojp-desktop \
  --out dist/KotoJP-macos.dmg \
  --version 4.2.0 \
  --build 15
```

---

## 4. Android Release Signing (`appandroid-kt`)

`appandroid-kt/app/build.gradle.kts` reads signing credentials from `appandroid-kt/keystore.properties` (local) or `ANDROID_KEYSTORE_*` environment variables (CI).

```powershell
# Generate a local keystore (first time only; back up offline!)
powershell -ExecutionPolicy Bypass -File .\scripts\generate-android-keystore.ps1

# Build native Rust core + signed Play AAB & Sideload APK
cargo ndk -t arm64-v8a -t x86_64 -o appandroid-kt/app/src/main/jniLibs build -p kotojp-core --release
cd appandroid-kt
.\gradlew.bat testPlayReleaseUnitTest testSideloadReleaseUnitTest bundlePlayRelease assembleSideloadRelease --no-daemon
```

Play Store metadata (vi-VN & en-US) and changelog (`changelogs/15.txt`) are maintained under `appandroid-kt/fastlane/metadata/android/`. `bundlePlayRelease` produces `app-play-release.aab` without `REQUEST_INSTALL_PACKAGES`; `assembleSideloadRelease` produces `app-sideload-release.apk` (`KotoJP-android.apk`) with the in-app Ed25519 updater.

---

## 5. iOS Code Signing & TestFlight (`appios-swift`)

Without Apple signing secrets, `.github/workflows/release.yml` builds an unsigned IPA artifact (`KotoJP-ios-unsigned.ipa`) for verification/sideload testing. With Apple Developer credentials configured, it invokes `fastlane beta` (`appios-swift/fastlane/Fastfile`) to build a signed `KotoJP-ios.ipa` and upload it to TestFlight.

```bash
cd appios-swift
./scripts/build-xcframework.sh
xcodegen generate
fastlane beta     # requires ASC API key + Distribution cert/profile
fastlane metadata # uploads App Store metadata from fastlane/metadata/
```

---

## 6. GitHub Actions Release Secrets

Configure secrets under **Settings → Secrets and variables → Actions** in `HoangPhuc-P/Koto-JP`:

| Secret Name | Platform | Required | Purpose |
| :--- | :--- | :---: | :--- |
| `UPDATE_SIGNING_PRIVATE_KEY` | All | **Yes** | Base64 32-byte Ed25519 private seed (`scripts/.update-signing.key`) |
| `ANDROID_KEYSTORE_BASE64` | Android | **Yes** | Base64-encoded `kotojp-release.jks` |
| `ANDROID_KEYSTORE_PASSWORD` | Android | **Yes** | Keystore password |
| `ANDROID_KEY_ALIAS` | Android | **Yes** | Key alias (default: `kotojp`) |
| `ANDROID_KEY_PASSWORD` | Android | **Yes** | Key password |
| `WINDOWS_CERTIFICATE_BASE64` | Windows | Optional | Base64 Authenticode `.pfx` for `.exe` & installer |
| `WINDOWS_CERTIFICATE_PASSWORD` | Windows | Optional | `.pfx` password |
| `MACOS_CERT_BASE64` | macOS | Optional | Base64 `Developer ID Application` `.p12` |
| `MACOS_CERT_PASSWORD` | macOS | Optional | `.p12` password |
| `MACOS_SIGN_IDENTITY` | macOS | Optional | Override identity string (auto-detected if omitted) |
| `APPLE_ID` / `APPLE_ID_PASSWORD` / `APPLE_TEAM_ID` | macOS | Optional | App-specific password & Team ID for `notarytool` |
| `IOS_CERT_BASE64` / `IOS_CERT_PASSWORD` | iOS | Optional | Base64 Apple Distribution `.p12` & password |
| `IOS_PROVISIONING_PROFILE_BASE64` | iOS | Optional | Base64 App Store `.mobileprovision` |
| `ASC_KEY_ID` / `ASC_ISSUER_ID` / `ASC_KEY_CONTENT_BASE64` | iOS | Optional | App Store Connect API key for TestFlight / Fastlane |

---

## 7. Release Checklist

1. Update [`CHANGELOG.md`](../CHANGELOG.md), Play Store `changelogs/<versionCode>.txt`, and App Store `release_notes.txt`.
2. Synchronize all manifests (`release.config.json`, Rust crates, Android `build.gradle.kts`, iOS `project.yml`, Winget YAMLs):
   ```powershell
   python scripts/bump-version.py --set-version X.Y.Z --android-code N
   python scripts/bump-version.py --check
   ```
3. Commit, tag, and push:
   ```powershell
   git add -A
   git commit -m "chore(release): vX.Y.Z"
   git tag vX.Y.Z
   git push origin main --tags
   ```
4. `.github/workflows/release.yml` validates version sync & secrets, builds Windows (ZIP + Inno Setup), macOS (`.dmg`), Android (`.apk` + `.aab`), and iOS (`.ipa`), signs `manifest.json` & `SHA256SUMS.txt`, updates `updater-metadata`, and publishes the GitHub Release.
