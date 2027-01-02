#!/usr/bin/env bash
set -euo pipefail

# Build KotoJPCore.xcframework for iOS Device (arm64) + Simulator (arm64 + x86_64)
# Usage:
#   ./appios-swift/scripts/build-xcframework.sh [--regen-bindings]

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
IOS_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
ROOT_DIR="$(cd "${IOS_DIR}/.." && pwd)"
CORE_DIR="${ROOT_DIR}/kotojp-core"
GENERATED_DIR="${IOS_DIR}/Sources/KotoJPCoreGenerated"
OUT_DIR="${IOS_DIR}/Frameworks"
XCFRAMEWORK_PATH="${OUT_DIR}/KotoJPCore.xcframework"
BUILD_TMP="${IOS_DIR}/.build-xcframework"

REGEN_BINDINGS=0
for arg in "$@"; do
  case "$arg" in
    --regen-bindings) REGEN_BINDINGS=1 ;;
    *) echo "Unknown argument: $arg" >&2; exit 1 ;;
  esac
done

echo "==> Checking Rust iOS targets..."
TARGETS=(
  "aarch64-apple-ios"
  "aarch64-apple-ios-sim"
  "x86_64-apple-ios"
)

for target in "${TARGETS[@]}"; do
  if ! rustup target list --installed | grep -qx "${target}"; then
    echo "    Installing rustup target: ${target}"
    rustup target add "${target}"
  fi
done

export IPHONEOS_DEPLOYMENT_TARGET="16.0"

echo "==> Building kotojp-core staticlib for iOS targets..."
pushd "${ROOT_DIR}" >/dev/null
for target in "${TARGETS[@]}"; do
  echo "    cargo build --release -p kotojp-core --lib --target ${target}"
  cargo build --release -p kotojp-core --lib --target "${target}"
done

if [[ "${REGEN_BINDINGS}" -eq 1 ]] || [[ ! -f "${GENERATED_DIR}/kotojp_core.swift" ]]; then
  echo "==> Regenerating Swift UniFFI bindings..."
  cargo build -p kotojp-core --lib
  HOST_LIB=""
  if [[ -f "${ROOT_DIR}/target/debug/libkotojp_core.dylib" ]]; then
    HOST_LIB="${ROOT_DIR}/target/debug/libkotojp_core.dylib"
  elif [[ -f "${ROOT_DIR}/target/debug/libkotojp_core.so" ]]; then
    HOST_LIB="${ROOT_DIR}/target/debug/libkotojp_core.so"
  else
    echo "ERROR: Could not locate host libkotojp_core dynamic library." >&2
    exit 1
  fi
  mkdir -p "${GENERATED_DIR}"
  cargo run -p kotojp-core --features bindgen-cli --bin uniffi-bindgen -- generate \
    --no-format \
    --library "${HOST_LIB}" \
    --language swift \
    --out-dir "${GENERATED_DIR}"
fi
popd >/dev/null

echo "==> Lipo-ing simulator slices (arm64 + x86_64)..."
rm -rf "${BUILD_TMP}"
mkdir -p "${BUILD_TMP}/ios-device" "${BUILD_TMP}/ios-sim" "${BUILD_TMP}/headers" "${OUT_DIR}"

cp "${ROOT_DIR}/target/aarch64-apple-ios/release/libkotojp_core.a" \
   "${BUILD_TMP}/ios-device/libkotojp_core.a"

lipo -create \
  "${ROOT_DIR}/target/aarch64-apple-ios-sim/release/libkotojp_core.a" \
  "${ROOT_DIR}/target/x86_64-apple-ios/release/libkotojp_core.a" \
  -output "${BUILD_TMP}/ios-sim/libkotojp_core.a"

echo "==> Staging FFI headers & modulemap..."
cp "${GENERATED_DIR}/kotojp_coreFFI.h" "${BUILD_TMP}/headers/kotojp_coreFFI.h"
cp "${GENERATED_DIR}/kotojp_coreFFI.modulemap" "${BUILD_TMP}/headers/module.modulemap"

echo "==> Packaging ${XCFRAMEWORK_PATH}..."
rm -rf "${XCFRAMEWORK_PATH}"
xcodebuild -create-xcframework \
  -library "${BUILD_TMP}/ios-device/libkotojp_core.a" \
  -headers "${BUILD_TMP}/headers" \
  -library "${BUILD_TMP}/ios-sim/libkotojp_core.a" \
  -headers "${BUILD_TMP}/headers" \
  -output "${XCFRAMEWORK_PATH}"

# Sync AppIcon from shared-design only if AppIcon-1024.png is missing (preserve committed 1024x1024 RGB icon)
SHARED_ICON="${ROOT_DIR}/shared-design/icons/app-icon.png"
IOS_ICON_DEST="${IOS_DIR}/Resources/Assets.xcassets/AppIcon.appiconset/AppIcon-1024.png"
if [[ ! -f "${IOS_ICON_DEST}" ]] && [[ -f "${SHARED_ICON}" ]]; then
  cp "${SHARED_ICON}" "${IOS_ICON_DEST}"
  sips -z 1024 1024 "${IOS_ICON_DEST}" >/dev/null
fi

rm -rf "${BUILD_TMP}"
echo "==> Done: ${XCFRAMEWORK_PATH}"
