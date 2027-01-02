#!/usr/bin/env python3
"""Synchronize or validate KotoJP versions across release.config.json, Rust crates, Android, iOS, Winget, Scoop, and Homebrew."""

from __future__ import annotations

import argparse
import base64
import json
from pathlib import Path
import re
import sys


REPO_ROOT = Path(__file__).resolve().parent.parent
RELEASE_CFG = REPO_ROOT / "release.config.json"
CORE_CARGO_TOML = REPO_ROOT / "kotojp-core" / "Cargo.toml"
UI_CARGO_TOML = REPO_ROOT / "kotojp-ui" / "Cargo.toml"
CARGO_TOML = REPO_ROOT / "apppc-rs" / "Cargo.toml"
ANDROID_GRADLE = REPO_ROOT / "appandroid-kt" / "app" / "build.gradle.kts"
IOS_PROJECT_YML = REPO_ROOT / "appios-swift" / "project.yml"
WINGET_DIR = REPO_ROOT / "packaging" / "winget"
SCOOP_MANIFEST = REPO_ROOT / "packaging" / "scoop" / "kotojp.json"
HOMEBREW_CASK = REPO_ROOT / "packaging" / "homebrew" / "kotojp.rb"
WIN_ISS = REPO_ROOT / "packaging" / "windows" / "KotoJP.iss"
PKG_WIN_ZIP = REPO_ROOT / "scripts" / "package-windows-zip.py"
PKG_MAC_DMG = REPO_ROOT / "scripts" / "package-macos-dmg.sh"
TOKENS_JSON = REPO_ROOT / "shared-design" / "tokens.json"
IOS_UPDATER_SWIFT = REPO_ROOT / "appios-swift" / "Sources" / "Services" / "GithubAppUpdater.swift"

SEMVER_RE = re.compile(r"^(\d+)\.(\d+)\.(\d+)$")


def parse_semver(v: str) -> tuple[int, int, int]:
    m = SEMVER_RE.match(v.strip())
    if not m:
        raise ValueError(f"Invalid semantic version '{v}' (expected MAJOR.MINOR.PATCH)")
    return int(m.group(1)), int(m.group(2)), int(m.group(3))


def _read_cargo_ver(path: Path) -> str:
    m = re.search(r'^version\s*=\s*"([^"]+)"', path.read_text(encoding="utf-8"), re.MULTILINE)
    if not m:
        raise ValueError(f"Could not find version in {path}")
    return m.group(1)


def _read_ios_versions(path: Path) -> tuple[str | None, int | None]:
    if not path.is_file():
        return None, None
    txt = path.read_text(encoding="utf-8")
    mv_m = re.search(r'^\s*MARKETING_VERSION:\s*"?([0-9]+\.[0-9]+\.[0-9]+)"?', txt, re.MULTILINE)
    cv_m = re.search(r'^\s*CURRENT_PROJECT_VERSION:\s*"?(\d+)"?', txt, re.MULTILINE)
    return (mv_m.group(1) if mv_m else None, int(cv_m.group(1)) if cv_m else None)


def _read_winget_versions(winget_dir: Path) -> dict[str, str]:
    result: dict[str, str] = {}
    if not winget_dir.is_dir():
        return result
    for yml_path in sorted(winget_dir.glob("*.yaml")):
        txt = yml_path.read_text(encoding="utf-8")
        m = re.search(r'^PackageVersion:\s*"?([0-9]+\.[0-9]+\.[0-9]+)"?', txt, re.MULTILINE)
        if m:
            result[f"packaging/winget/{yml_path.name}"] = m.group(1)
        rn_m = re.search(r'^ReleaseNotesUrl:\s*\S+/releases/tag/v([0-9]+\.[0-9]+\.[0-9]+)\s*$', txt, re.MULTILINE)
        if rn_m:
            result[f"packaging/winget/{yml_path.name}:ReleaseNotesUrl"] = rn_m.group(1)
    return result


def _read_packaging_versions() -> dict[str, str]:
    result: dict[str, str] = {}
    if WIN_ISS.is_file():
        m = re.search(r'^\s*#define\s+AppVersion\s+"([0-9]+\.[0-9]+\.[0-9]+)"', WIN_ISS.read_text(encoding="utf-8"), re.MULTILINE)
        if m:
            result["packaging/windows/KotoJP.iss"] = m.group(1)
    if PKG_WIN_ZIP.is_file():
        txt = PKG_WIN_ZIP.read_text(encoding="utf-8")
        m = re.search(r'get\("version",\s*"([0-9]+\.[0-9]+\.[0-9]+)"\)', txt)
        if m:
            result["scripts/package-windows-zip.py"] = m.group(1)
    if PKG_MAC_DMG.is_file():
        txt = PKG_MAC_DMG.read_text(encoding="utf-8")
        m = re.search(r'VERSION="\$\{VERSION:-([0-9]+\.[0-9]+\.[0-9]+)\}"', txt)
        if m:
            result["scripts/package-macos-dmg.sh"] = m.group(1)
    if SCOOP_MANIFEST.is_file():
        scoop_data = json.loads(SCOOP_MANIFEST.read_text(encoding="utf-8"))
        scoop_ver = scoop_data.get("version")
        if scoop_ver:
            result["packaging/scoop/kotojp.json"] = str(scoop_ver)
        scoop_url = str(scoop_data.get("architecture", {}).get("64bit", {}).get("url", ""))
        url_m = re.search(r"/releases/download/v([0-9]+\.[0-9]+\.[0-9]+)/", scoop_url)
        if url_m:
            result["packaging/scoop/kotojp.json:url"] = url_m.group(1)
    if HOMEBREW_CASK.is_file():
        m = re.search(r'^\s*version\s+"([0-9]+\.[0-9]+\.[0-9]+)"', HOMEBREW_CASK.read_text(encoding="utf-8"), re.MULTILINE)
        if m:
            result["packaging/homebrew/kotojp.rb"] = m.group(1)
    return result


def read_versions() -> dict[str, str | int | None | dict[str, str]]:
    cfg = json.loads(RELEASE_CFG.read_text(encoding="utf-8"))
    gradle_txt = ANDROID_GRADLE.read_text(encoding="utf-8")
    vc_m = re.search(r"^\s*versionCode\s*=\s*(\d+)", gradle_txt, re.MULTILINE)
    vn_m = re.search(r'^\s*versionName\s*=\s*"([^"]+)"', gradle_txt, re.MULTILINE)
    if not vc_m or not vn_m:
        raise ValueError("Could not find versionCode/versionName in build.gradle.kts")

    ios_ver, ios_build = _read_ios_versions(IOS_PROJECT_YML)
    tokens_ver: str | None = None
    if TOKENS_JSON.is_file():
        tokens_ver = str(json.loads(TOKENS_JSON.read_text(encoding="utf-8")).get("version", "")) or None
    return {
        "config_version": str(cfg.get("version", "")),
        "config_android_code": int(cfg.get("android_version_code", 0)),
        "config_pubkey": str(cfg.get("update_public_key_ed25519", "")),
        "config_repo": str(cfg.get("github_repo", "")),
        "core_version": _read_cargo_ver(CORE_CARGO_TOML),
        "ui_version": _read_cargo_ver(UI_CARGO_TOML),
        "cargo_version": _read_cargo_ver(CARGO_TOML),
        "android_version": vn_m.group(1),
        "android_code": int(vc_m.group(1)),
        "ios_version": ios_ver,
        "ios_build": ios_build,
        "tokens_version": tokens_ver,
        "winget_versions": _read_winget_versions(WINGET_DIR),
    }


def check_sync(tag: str | None = None) -> int:
    info = read_versions()
    versions: dict[str, str] = {
        "release.config.json": str(info["config_version"]),
        "kotojp-core/Cargo.toml": str(info["core_version"]),
        "kotojp-ui/Cargo.toml": str(info["ui_version"]),
        "apppc-rs/Cargo.toml": str(info["cargo_version"]),
        "build.gradle.kts": str(info["android_version"]),
    }
    if info["ios_version"] is not None:
        versions["appios-swift/project.yml"] = str(info["ios_version"])
    if info["tokens_version"] is not None:
        versions["shared-design/tokens.json"] = str(info["tokens_version"])
    winget_versions = info["winget_versions"]
    if isinstance(winget_versions, dict):
        versions.update(winget_versions)
    versions.update(_read_packaging_versions())

    errors: list[str] = []
    unique_versions = set(versions.values())
    if len(unique_versions) != 1:
        errors.append(f"Version mismatch across manifests: {versions}")

    if info["config_android_code"] != info["android_code"]:
        errors.append(
            f"android_version_code mismatch: release.config.json={info['config_android_code']} "
            f"vs build.gradle.kts={info['android_code']}"
        )

    if info["ios_build"] is not None and info["ios_build"] != info["config_android_code"]:
        errors.append(
            f"iOS CURRENT_PROJECT_VERSION mismatch: release.config.json={info['config_android_code']} "
            f"vs appios-swift/project.yml={info['ios_build']}"
        )

    pubkey = str(info["config_pubkey"]).strip()
    if not pubkey:
        errors.append("update_public_key_ed25519 is empty in release.config.json")
    else:
        try:
            raw_pk = base64.b64decode(pubkey, validate=True)
            if len(raw_pk) != 32:
                errors.append(
                    f"update_public_key_ed25519 must decode to 32 bytes (got {len(raw_pk)})"
                )
        except Exception:
            errors.append("update_public_key_ed25519 is not valid base64")

    if not str(info["config_repo"]).strip() or "/" not in str(info["config_repo"]):
        errors.append(f"Invalid github_repo in release.config.json: {info['config_repo']}")

    if IOS_UPDATER_SWIFT.is_file():
        swift_txt = IOS_UPDATER_SWIFT.read_text(encoding="utf-8")
        repo_m = re.search(r'static let githubRepo = "([^"]+)"', swift_txt)
        pk_m = re.search(r'static let updatePublicKeyB64 = "([^"]+)"', swift_txt)
        if not repo_m or repo_m.group(1) != str(info["config_repo"]):
            errors.append("iOS GithubAppUpdater.swift githubRepo does not match release.config.json")
        if not pk_m or pk_m.group(1) != pubkey:
            errors.append("iOS GithubAppUpdater.swift updatePublicKeyB64 does not match release.config.json")

    if tag:
        clean_tag = re.sub(r"^[vV]", "", tag.strip())
        if clean_tag != info["config_version"]:
            errors.append(
                f"Git tag '{tag}' does not match project version '{info['config_version']}'"
            )

    if errors:
        for err in errors:
            print(f"ERROR: {err}", file=sys.stderr)
        return 1

    extras = []
    if info["ios_version"] is not None:
        extras.append(f"ios={info['ios_version']}({info['ios_build']})")
    if info["tokens_version"] is not None:
        extras.append(f"tokens={info['tokens_version']}")
    if isinstance(winget_versions, dict) and winget_versions:
        extras.append(f"winget={len(winget_versions)} files")
    extra_str = f", {', '.join(extras)}" if extras else ""
    print(
        f"[OK] All manifests synchronized: v{info['config_version']} "
        f"(android versionCode={info['android_code']}{extra_str}, repo={info['config_repo']})"
    )
    return 0


def _update_ios_project(path: Path, new_version: str, new_code: int) -> bool:
    if not path.is_file():
        return False
    txt = path.read_text(encoding="utf-8")
    updated = re.sub(
        r'^(\s*MARKETING_VERSION:\s*)"?[^"\r\n]+"?',
        rf'\g<1>"{new_version}"',
        txt,
        flags=re.MULTILINE,
    )
    updated = re.sub(
        r'^(\s*CURRENT_PROJECT_VERSION:\s*)"?[^"\r\n]+"?',
        rf'\g<1>"{new_code}"',
        updated,
        flags=re.MULTILINE,
    )
    if updated != txt:
        path.write_text(updated, encoding="utf-8", newline="\n")
    return True


def _update_winget_manifests(winget_dir: Path, new_version: str) -> int:
    if not winget_dir.is_dir():
        return 0
    count = 0
    for yml_path in sorted(winget_dir.glob("*.yaml")):
        txt = yml_path.read_text(encoding="utf-8")
        updated = re.sub(
            r'^(PackageVersion:\s*)"?[0-9]+\.[0-9]+\.[0-9]+"?',
            rf'\g<1>{new_version}',
            txt,
            flags=re.MULTILINE,
        )
        updated = re.sub(
            r'(/releases/download/v)[0-9]+\.[0-9]+\.[0-9]+(/)',
            rf'\g<1>{new_version}\g<2>',
            updated,
        )
        updated = re.sub(
            r'(/releases/tag/v)[0-9]+\.[0-9]+\.[0-9]+(\s*)$',
            rf'\g<1>{new_version}\g<2>',
            updated,
            flags=re.MULTILINE,
        )
        if updated != txt:
            yml_path.write_text(updated, encoding="utf-8", newline="\n")
        count += 1
    return count


def _update_packaging_files(new_version: str) -> None:
    if WIN_ISS.is_file():
        txt = WIN_ISS.read_text(encoding="utf-8")
        updated = re.sub(
            r'^(\s*#define\s+AppVersion\s+)"[0-9]+\.[0-9]+\.[0-9]+"',
            rf'\g<1>"{new_version}"',
            txt,
            flags=re.MULTILINE,
        )
        if updated != txt:
            WIN_ISS.write_text(updated, encoding="utf-8", newline="\n")
    if PKG_WIN_ZIP.is_file():
        txt = PKG_WIN_ZIP.read_text(encoding="utf-8")
        updated = re.sub(
            r'(get\("version",\s*")[0-9]+\.[0-9]+\.[0-9]+("\))',
            rf'\g<1>{new_version}\g<2>',
            txt,
        )
        updated = re.sub(
            r'^(\s*return\s+")[0-9]+\.[0-9]+\.[0-9]+("\s*)$',
            rf'\g<1>{new_version}\g<2>',
            updated,
            flags=re.MULTILINE,
        )
        if updated != txt:
            PKG_WIN_ZIP.write_text(updated, encoding="utf-8", newline="\n")
    if PKG_MAC_DMG.is_file():
        txt = PKG_MAC_DMG.read_text(encoding="utf-8")
        updated = re.sub(
            r'(cfg\.get\("version",\s*")[0-9]+\.[0-9]+\.[0-9]+("\))',
            rf'\g<1>{new_version}\g<2>',
            txt,
        )
        updated = re.sub(
            r'(VERSION="\$\{VERSION:-)[0-9]+\.[0-9]+\.[0-9]+(\}")',
            rf'\g<1>{new_version}\g<2>',
            updated,
        )
        if updated != txt:
            PKG_MAC_DMG.write_text(updated, encoding="utf-8", newline="\n")
    if SCOOP_MANIFEST.is_file():
        scoop_data = json.loads(SCOOP_MANIFEST.read_text(encoding="utf-8"))
        changed = False
        if scoop_data.get("version") != new_version:
            scoop_data["version"] = new_version
            changed = True
        arch64 = scoop_data.get("architecture", {}).get("64bit", {})
        if isinstance(arch64, dict) and "url" in arch64:
            new_url = re.sub(
                r"(/releases/download/v)[0-9]+\.[0-9]+\.[0-9]+(/)",
                rf"\g<1>{new_version}\g<2>",
                str(arch64["url"]),
            )
            if new_url != arch64["url"]:
                arch64["url"] = new_url
                changed = True
        if changed:
            SCOOP_MANIFEST.write_text(
                json.dumps(scoop_data, indent=4, ensure_ascii=False) + "\n",
                encoding="utf-8",
                newline="\n",
            )
    if HOMEBREW_CASK.is_file():
        txt = HOMEBREW_CASK.read_text(encoding="utf-8")
        updated = re.sub(
            r'^(\s*version\s+")[0-9]+\.[0-9]+\.[0-9]+(")',
            rf'\g<1>{new_version}\g<2>',
            txt,
            count=1,
            flags=re.MULTILINE,
        )
        if updated != txt:
            HOMEBREW_CASK.write_text(updated, encoding="utf-8", newline="\n")


def apply_version(new_version: str, new_code: int) -> None:
    parse_semver(new_version)

    cfg = json.loads(RELEASE_CFG.read_text(encoding="utf-8"))
    cfg["version"] = new_version
    cfg["android_version_code"] = new_code
    RELEASE_CFG.write_text(
        json.dumps(cfg, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n"
    )

    for toml_path in (CORE_CARGO_TOML, UI_CARGO_TOML, CARGO_TOML):
        cargo_txt = toml_path.read_text(encoding="utf-8")
        cargo_txt = re.sub(
            r'^(version\s*=\s*)"[^"]+"',
            rf'\g<1>"{new_version}"',
            cargo_txt,
            count=1,
            flags=re.MULTILINE,
        )
        toml_path.write_text(cargo_txt, encoding="utf-8", newline="\n")

    gradle_txt = ANDROID_GRADLE.read_text(encoding="utf-8")
    gradle_txt = re.sub(
        r"^(\s*versionCode\s*=\s*)\d+",
        rf"\g<1>{new_code}",
        gradle_txt,
        count=1,
        flags=re.MULTILINE,
    )
    gradle_txt = re.sub(
        r'^(\s*versionName\s*=\s*)"[^"]+"',
        rf'\g<1>"{new_version}"',
        gradle_txt,
        count=1,
        flags=re.MULTILINE,
    )
    ANDROID_GRADLE.write_text(gradle_txt, encoding="utf-8", newline="\n")

    _update_ios_project(IOS_PROJECT_YML, new_version, new_code)
    _update_winget_manifests(WINGET_DIR, new_version)
    _update_packaging_files(new_version)
    if TOKENS_JSON.is_file():
        tokens_txt = TOKENS_JSON.read_text(encoding="utf-8")
        tokens_updated = re.sub(
            r'^(\s*"version"\s*:\s*)"[^"]+"',
            rf'\g<1>"{new_version}"',
            tokens_txt,
            count=1,
            flags=re.MULTILINE,
        )
        if tokens_updated != tokens_txt:
            TOKENS_JSON.write_text(tokens_updated, encoding="utf-8", newline="\n")
    if IOS_UPDATER_SWIFT.is_file():
        swift_txt = IOS_UPDATER_SWIFT.read_text(encoding="utf-8")
        swift_updated = re.sub(
            r'(static let githubRepo = ")[^"]+(")',
            rf'\g<1>{cfg["github_repo"]}\g<2>',
            swift_txt,
        )
        swift_updated = re.sub(
            r'(static let updatePublicKeyB64 = ")[^"]+(")',
            rf'\g<1>{cfg["update_public_key_ed25519"]}\g<2>',
            swift_updated,
        )
        if swift_updated != swift_txt:
            IOS_UPDATER_SWIFT.write_text(swift_updated, encoding="utf-8", newline="\n")


def main() -> int:
    parser = argparse.ArgumentParser(description="KotoJP version manager & CI validator")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--check", action="store_true", help="Verify all files match")
    group.add_argument(
        "--set-version",
        "--version",
        dest="version",
        help="Set explicit SemVer (e.g. 4.1.0)",
    )
    group.add_argument("--patch", action="store_true", help="Bump patch version")
    group.add_argument("--minor", action="store_true", help="Bump minor version")
    parser.add_argument("--tag", help="Optional git tag (vX.Y.Z) to validate with --check")
    parser.add_argument(
        "--android-code",
        type=int,
        default=None,
        help="Explicit Android versionCode / iOS build number (default: current + 1)",
    )
    args = parser.parse_args()

    if args.check:
        return check_sync(args.tag)

    info = read_versions()
    major, minor, patch = parse_semver(str(info["config_version"]))
    if args.patch:
        new_version = f"{major}.{minor}.{patch + 1}"
    elif args.minor:
        new_version = f"{major}.{minor + 1}.0"
    else:
        parse_semver(args.version)
        new_version = args.version.strip()

    new_code = (
        args.android_code
        if args.android_code is not None
        else int(info["android_code"]) + 1
    )
    apply_version(new_version, new_code)
    print(f"[OK] Bumped KotoJP to v{new_version} (build/android versionCode={new_code})")
    return check_sync()


if __name__ == "__main__":
    raise SystemExit(main())
