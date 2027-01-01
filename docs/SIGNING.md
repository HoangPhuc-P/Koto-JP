# App Signing & Release Guide (GitHub-First · 4 OS: Windows · macOS · Android · iOS)

This document covers every cryptographic signing and distribution layer for **KotoJP v4.4.0** (100% Free Open-Source, GitHub-First — no Google Play Store, Apple App Store, TestFlight, or Microsoft Store pipelines):
1. **Ed25519 Update Manifest Signing** (cross-platform verification for auto-updates)
2. **Windows Authenticode Code Signing, Installer, Winget & Scoop** (`KotoJP.exe`, `KotoJP-windows-x64-setup.exe`, `KotoJP-windows-x64.zip`)
3. **macOS Developer ID Signing, Notarization & Homebrew Cask** (`KotoJP.app`, `KotoJP-macos.dmg`)
4. **Android Release Keystore Signing** (single GitHub APK `KotoJP-android.apk` with built-in Ed25519 self-updater)
5. **iOS Unsigned IPA** (`KotoJP-ios-unsigned.ipa` for AltStore / SideStore / TrollStore & local Xcode builds)

> **Security rule:** Never commit `.jks`, `.keystore`, `.pfx`, `.p12`, `.mobileprovision`, `.update-signing.key`, `keystore.properties`, or signing passwords to Git. All sensitive patterns are blocked by `.gitignore` and enforced by CI `repo-hygiene`.
> **CI Pinning:** All GitHub Actions `uses:` references in `.github/workflows/{ci,release,security}.yml` are pinned to verified **full 40-character commit SHAs**. macOS jobs target `macos-15` with explicit timeouts.

---

## 1. Ed25519 Update Manifest Signing

Both desktop and Android apps embed the **Ed25519 public key** from [`release.config.json`](../release.config.json) at compile time (`update_public_key_ed25519`). On release, CI runs `scripts/sign-release-manifest.py` to generate and sign `manifest.json`, `manifest.json.sig`, and `SHA256SUMS.txt` (including optional `--windows-installer`, `--macos-dmg`, and `--ios-ipa` entries while remaining backward-compatible with v4 manifests).

```powershell
# Generate / rotate Ed25519 keypair
python scripts/generate-update-keypair.py

# Verify manifest signing locally
python -m pip install -r scripts/requirements-dev.txt
python scripts/sign-release-manifest.py self-test
```

---

## 2. Windows Code Signing, Installer, Winget & Scoop

`apppc-rs/build.rs` embeds the icon and version metadata via `winres`. `scripts/sign-windows.ps1` applies SHA-256 Authenticode signing with DigiCert RFC 3161 timestamping to both `KotoJP.exe` and the Inno Setup installer (`packaging/windows/KotoJP.iss`). Both the portable ZIP (`scripts/package-windows-zip.py`) and the Inno Setup installer bundle `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt`, and all 5 files under `LICENSES/`.

```powershell
# Sign binary
powershell -ExecutionPolicy Bypass -File .\scripts\sign-windows.ps1 `
  -TargetExe "dist\KotoJP.exe" `
  -PfxPath "C:\secure\kotojp-codesign.pfx" `
  -PfxPassword "<your-password>"

# Build Inno Setup installer (extract KotoJP/HuongDanSuDung.txt & LICENSES/ from the portable ZIP first)
iscc /DAppVersion=4.4.0 /DSourceExe=..\..\dist\KotoJP.exe /DGuideFile=..\..\dist\HuongDanSuDung.txt /DOutputDir=..\..\dist packaging\windows\KotoJP.iss

# Sign installer
powershell -ExecutionPolicy Bypass -File .\scripts\sign-windows.ps1 `
  -TargetExe "dist\KotoJP-windows-x64-setup.exe" `
  -PfxPath "C:\secure\kotojp-codesign.pfx" `
  -PfxPassword "<your-password>"
```

- **Winget manifests** live in `packaging/winget/` (`HoangPhuc-P.KotoJP*.yaml`).
- **Scoop manifest** lives in `packaging/scoop/kotojp.json` (portable `KotoJP-windows-x64.zip`, `persist: ["kotojp_data"]`).
- `.github/workflows/release.yml` automatically populates real SHA-256 digests and release date into `release-meta/winget/*.yaml`, `release-meta/scoop/kotojp.json`, and `release-meta/homebrew/kotojp.rb` inside the published release bundle.

---

## 3. macOS Signing, Notarization & Homebrew Cask (`scripts/package-macos-dmg.sh`)

When `MACOS_CERT_BASE64` and `MACOS_CERT_PASSWORD` are unset, `package-macos-dmg.sh` performs ad-hoc signing (`codesign --sign -`) so Apple Silicon executes local/CI builds cleanly. When secrets are configured, it imports the Developer ID `.p12` into a temporary keychain, signs with `--options runtime --timestamp`, builds `KotoJP-macos.dmg` (bundling `LICENSE.txt`, `THIRD_PARTY_NOTICES.txt`, and `LICENSES/`), submits via `xcrun notarytool submit --wait`, and staples the ticket via `xcrun stapler staple`.

```bash
bash scripts/package-macos-dmg.sh \
  --bin target/release/kotojp-desktop \
  --out dist/KotoJP-macos.dmg \
  --version 4.4.0 \
  --build 17
```

The Homebrew Cask manifest is maintained at `packaging/homebrew/kotojp.rb` (`cask "kotojp"`, `depends_on macos: ">= :ventura"`).

---

## 4. Android Release Signing (`appandroid-kt` — Single GitHub APK)

KotoJP v4.4.0 ships a **single GitHub APK** (no `play`/`sideload` product flavors). `appandroid-kt/app/build.gradle.kts` reads signing credentials from `appandroid-kt/keystore.properties` (local) or `ANDROID_KEYSTORE_*` environment variables (CI), enables `ENABLE_SELF_UPDATER = true`, includes `net.i2p.crypto:eddsa` in `main`, and declares `REQUEST_INSTALL_PACKAGES` for in-app Ed25519-verified APK updates.

```powershell
# Generate a local keystore (first time only; back up offline!)
powershell -ExecutionPolicy Bypass -File .\scripts\generate-android-keystore.ps1

# Build native Rust core + signed GitHub APK
cargo ndk -t arm64-v8a -t x86_64 -o appandroid-kt/app/src/main/jniLibs build -p kotojp-core --release
cd appandroid-kt
.\gradlew.bat testReleaseUnitTest assembleRelease --no-daemon
```

CI verifies `REQUEST_INSTALL_PACKAGES` is present in the merged release manifest, verifies APK signing with `apksigner`, and stages `dist/KotoJP-android.apk`.

---

## 5. iOS Unsigned IPA (`appios-swift`)

`.github/workflows/release.yml` builds an **unsigned IPA** (`KotoJP-ios-unsigned.ipa`) on `macos-15` for sideloading via **AltStore**, **SideStore**, or **TrollStore**, or users can build and sign directly with their own Apple ID in Xcode:

```bash
cd appios-swift
./scripts/build-xcframework.sh
xcodegen generate
open KotoJP.xcodeproj
```

`Resources/Info.plist` sets `ITSAppUsesNonExemptEncryption = false` for standard open-source encryption compliance notes.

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

---

## 7. Release Checklist

1. Update [`CHANGELOG.md`](../CHANGELOG.md), [`README.md`](../README.md), [`THIRD_PARTY_NOTICES.md`](../THIRD_PARTY_NOTICES.md), and docs.
2. Synchronize all manifests (`release.config.json`, Rust crates, Android `build.gradle.kts`, iOS `project.yml`, `shared-design/tokens.json`, `KotoJP.iss`, Winget YAMLs, Scoop JSON, Homebrew Cask):
   ```powershell
   python scripts/bump-version.py --set-version 4.4.0
   python scripts/bump-version.py --check
   ```
3. Commit, tag, and push:
   ```powershell
   git add -A
   git commit -m "chore(release): v4.4.0"
   git tag v4.4.0
   git push origin main --tags
   ```
4. `.github/workflows/release.yml` validates version sync & secrets, builds Windows (ZIP + Inno Setup), macOS (`.dmg`), Android (single signed APK), and iOS (unsigned `.ipa`), signs `manifest.json` & `SHA256SUMS.txt`, populates real SHA-256 digests in Winget/Scoop/Homebrew manifests, updates `updater-metadata`, and publishes the GitHub Release.
