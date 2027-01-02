#!/usr/bin/env bash
set -euo pipefail

# Package KotoJP macOS desktop binary into KotoJP.app and KotoJP-macos.dmg.
# Optional code signing & notarization run automatically when env secrets exist:
#   MACOS_CERT_BASE64, MACOS_CERT_PASSWORD, MACOS_SIGN_IDENTITY
#   APPLE_ID, APPLE_ID_PASSWORD, APPLE_TEAM_ID

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

BIN_PATH=""
OUT_DMG=""
VERSION=""
BUILD_NUMBER=""
ICON_PNG="${REPO_ROOT}/shared-design/icons/app-icon.png"
APP_NAME="KotoJP"
BUNDLE_ID="vn.kotojp.desktop"
VOL_NAME="KotoJP"
MIN_MACOS="13.0"

usage() {
  cat <<EOF
Usage: $(basename "$0") --bin <path> --out <KotoJP-macos.dmg> [options]

Options:
  --bin <path>          Path to compiled kotojp-desktop Mach-O binary (required)
  --out <path>          Output .dmg path (required)
  --version <semver>    CFBundleShortVersionString (default: release.config.json)
  --build <number>      CFBundleVersion (default: android_version_code in release.config.json)
  --icon <png>          Source 1024x1024 PNG icon (default: shared-design/icons/app-icon.png)
  --bundle-id <id>      CFBundleIdentifier (default: vn.kotojp.desktop)
  --help                Show this message
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --bin) BIN_PATH="${2:-}"; shift 2 ;;
    --out) OUT_DMG="${2:-}"; shift 2 ;;
    --version) VERSION="${2:-}"; shift 2 ;;
    --build) BUILD_NUMBER="${2:-}"; shift 2 ;;
    --icon) ICON_PNG="${2:-}"; shift 2 ;;
    --bundle-id) BUNDLE_ID="${2:-}"; shift 2 ;;
    --help|-h) usage; exit 0 ;;
    *) echo "ERROR: Unknown argument: $1" >&2; usage >&2; exit 2 ;;
  esac
done

if [[ -z "$BIN_PATH" || -z "$OUT_DMG" ]]; then
  echo "ERROR: --bin and --out are required." >&2
  usage >&2
  exit 2
fi

if [[ ! -f "$BIN_PATH" ]]; then
  echo "ERROR: macOS binary not found: $BIN_PATH" >&2
  exit 1
fi

if [[ -z "$VERSION" || -z "$BUILD_NUMBER" ]]; then
  CFG_JSON="${REPO_ROOT}/release.config.json"
  if [[ -f "$CFG_JSON" ]]; then
    read -r CFG_VER CFG_BUILD < <(python3 -c '
import json, sys
cfg = json.load(open(sys.argv[1], encoding="utf-8"))
print(cfg.get("version", "4.4.1"), cfg.get("android_version_code", 15))
' "$CFG_JSON")
    VERSION="${VERSION:-$CFG_VER}"
    BUILD_NUMBER="${BUILD_NUMBER:-$CFG_BUILD}"
  else
    VERSION="${VERSION:-4.4.1}"
    BUILD_NUMBER="${BUILD_NUMBER:-15}"
  fi
fi

WORK_DIR="$(mktemp -d)"
KEYCHAIN_PATH=""
cleanup() {
  if [[ -n "$KEYCHAIN_PATH" && -f "$KEYCHAIN_PATH" ]]; then
    security delete-keychain "$KEYCHAIN_PATH" >/dev/null 2>&1 || true
  fi
  rm -f "${WORK_DIR}/kotojp.mobileprovision"
  if [[ "${CI:-}" == "true" ]]; then
    rm -f "${HOME}/Library/MobileDevice/Provisioning Profiles/kotojp.mobileprovision" 2>/dev/null || true
  fi
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

STAGE_DIR="${WORK_DIR}/dmg-stage"
APP_DIR="${STAGE_DIR}/${APP_NAME}.app"
CONTENTS_DIR="${APP_DIR}/Contents"
MACOS_DIR="${CONTENTS_DIR}/MacOS"
RES_DIR="${CONTENTS_DIR}/Resources"

mkdir -p "$MACOS_DIR" "$RES_DIR"
cp "$BIN_PATH" "${MACOS_DIR}/${APP_NAME}"
chmod 755 "${MACOS_DIR}/${APP_NAME}"

# Bundle license & attribution texts inside KotoJP.app/Contents/Resources/.
if [[ -f "${REPO_ROOT}/LICENSE" ]]; then
  cp "${REPO_ROOT}/LICENSE" "${RES_DIR}/LICENSE.txt"
fi
if [[ -f "${REPO_ROOT}/THIRD_PARTY_NOTICES.md" ]]; then
  cp "${REPO_ROOT}/THIRD_PARTY_NOTICES.md" "${RES_DIR}/THIRD_PARTY_NOTICES.txt"
fi
if [[ -d "${REPO_ROOT}/LICENSES" ]]; then
  mkdir -p "${RES_DIR}/LICENSES"
  cp -R "${REPO_ROOT}/LICENSES/." "${RES_DIR}/LICENSES/"
fi

# Build AppIcon.icns from shared-design/icons/app-icon.png when available on macOS.
ICON_KEY_XML=""
if [[ -f "$ICON_PNG" ]] && command -v sips >/dev/null 2>&1 && command -v iconutil >/dev/null 2>&1; then
  ICONSET_DIR="${WORK_DIR}/AppIcon.iconset"
  mkdir -p "$ICONSET_DIR"
  for sz in 16 32 128 256 512; do
    sips -z "$sz" "$sz" "$ICON_PNG" --out "${ICONSET_DIR}/icon_${sz}x${sz}.png" >/dev/null
    sz2=$((sz * 2))
    sips -z "$sz2" "$sz2" "$ICON_PNG" --out "${ICONSET_DIR}/icon_${sz}x${sz}@2x.png" >/dev/null
  done
  iconutil -c icns "$ICONSET_DIR" -o "${RES_DIR}/AppIcon.icns"
  ICON_KEY_XML=$'  <key>CFBundleIconFile</key>\n  <string>AppIcon</string>'
  echo "[OK] Generated AppIcon.icns from ${ICON_PNG}"
else
  echo "[WARN] Skipping AppIcon.icns generation (icon or sips/iconutil unavailable)."
fi

cat > "${CONTENTS_DIR}/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>vi</string>
  <key>CFBundleDisplayName</key>
  <string>${APP_NAME}</string>
  <key>CFBundleExecutable</key>
  <string>${APP_NAME}</string>
${ICON_KEY_XML}
  <key>CFBundleIdentifier</key>
  <string>${BUNDLE_ID}</string>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>${APP_NAME}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleVersion</key>
  <string>${BUILD_NUMBER}</string>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.education</string>
  <key>LSMinimumSystemVersion</key>
  <string>${MIN_MACOS}</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSLocalNetworkUsageDescription</key>
  <string>KotoJP sử dụng mạng Wi-Fi nội bộ để đồng bộ tiến độ học qua mã QR giữa máy tính và điện thoại (100% offline, không qua máy chủ ngoài).</string>
</dict>
</plist>
EOF

# Optional Developer ID codesign + temporary CI keychain.
SIGN_IDENTITY=""
if [[ -n "${MACOS_CERT_BASE64:-}" && -n "${MACOS_CERT_PASSWORD:-}" ]]; then
  CERT_PATH="${WORK_DIR}/codesign.p12"
  KEYCHAIN_PATH="${WORK_DIR}/kotojp-signing.keychain-db"
  KEYCHAIN_PW="$(openssl rand -base64 24)"

  printf '%s' "$MACOS_CERT_BASE64" | tr -d '\r\n ' | base64 --decode > "$CERT_PATH"
  security create-keychain -p "$KEYCHAIN_PW" "$KEYCHAIN_PATH"
  security set-keychain-settings -lut 21600 "$KEYCHAIN_PATH"
  security unlock-keychain -p "$KEYCHAIN_PW" "$KEYCHAIN_PATH"
  security import "$CERT_PATH" -P "$MACOS_CERT_PASSWORD" -A -t cert -f pkcs12 -k "$KEYCHAIN_PATH"
  security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$KEYCHAIN_PW" "$KEYCHAIN_PATH" >/dev/null
  USER_KEYCHAINS=()
  while IFS= read -r kc; do
    kc="${kc#"${kc%%[![:space:]]*}"}"
    kc="${kc%"${kc##*[![:space:]]}"}"
    kc="${kc#\"}"; kc="${kc%\"}"
    [[ -n "$kc" ]] && USER_KEYCHAINS+=("$kc")
  done < <(security list-keychains -d user)
  security list-keychains -d user -s "$KEYCHAIN_PATH" ${USER_KEYCHAINS[@]+"${USER_KEYCHAINS[@]}"}

  SIGN_IDENTITY="${MACOS_SIGN_IDENTITY:-}"
  if [[ -z "$SIGN_IDENTITY" ]]; then
    SIGN_IDENTITY="$(security find-identity -v -p codesigning "$KEYCHAIN_PATH" | awk -F'"' '/Developer ID Application/{print $2; exit}')"
  fi

  if [[ -n "$SIGN_IDENTITY" ]]; then
    codesign --force --options runtime --timestamp \
      --sign "$SIGN_IDENTITY" "${MACOS_DIR}/${APP_NAME}"
    codesign --force --options runtime --timestamp \
      --sign "$SIGN_IDENTITY" "$APP_DIR"
    codesign --verify --strict --verbose=2 "$APP_DIR"
    echo "[OK] Signed ${APP_NAME}.app with: ${SIGN_IDENTITY}"
  else
    echo "ERROR: MACOS_CERT_BASE64 provided but no Developer ID Application identity found." >&2
    exit 1
  fi
else
  # Ad-hoc sign inside-out (avoid deprecated --deep) so Apple Silicon runs cleanly.
  codesign --force --sign - "${MACOS_DIR}/${APP_NAME}"
  codesign --force --sign - "$APP_DIR"
  echo "[INFO] Ad-hoc signed ${APP_NAME}.app (MACOS_CERT_BASE64 not configured)."
fi

ln -s /Applications "${STAGE_DIR}/Applications"
mkdir -p "$(dirname "$OUT_DMG")"
rm -f "$OUT_DMG"

hdiutil create \
  -volname "${VOL_NAME} ${VERSION}" \
  -srcfolder "$STAGE_DIR" \
  -ov \
  -format UDZO \
  "$OUT_DMG"

if [[ -n "$SIGN_IDENTITY" ]]; then
  codesign --force --timestamp --sign "$SIGN_IDENTITY" "$OUT_DMG"
fi

# Optional Apple Notarization + Stapling.
if [[ -n "$SIGN_IDENTITY" && -n "${APPLE_ID:-}" && -n "${APPLE_ID_PASSWORD:-}" && -n "${APPLE_TEAM_ID:-}" ]]; then
  echo "[INFO] Submitting ${OUT_DMG} for Apple notarization..."
  xcrun notarytool submit "$OUT_DMG" \
    --apple-id "$APPLE_ID" \
    --password "$APPLE_ID_PASSWORD" \
    --team-id "$APPLE_TEAM_ID" \
    --wait
  xcrun stapler staple "$OUT_DMG"
  xcrun stapler validate "$OUT_DMG"
  echo "[OK] Notarized and stapled ${OUT_DMG}"
else
  echo "[INFO] Skipping notarization (APPLE_ID / APPLE_ID_PASSWORD / APPLE_TEAM_ID or Developer ID cert not configured)."
fi

echo "[OK] Packaged ${OUT_DMG} (v${VERSION}, build ${BUILD_NUMBER})"
