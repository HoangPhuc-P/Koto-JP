#!/usr/bin/env python3
"""Package KotoJP Windows desktop release into a clean portable KotoJP-windows-x64.zip."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import tempfile
import zipfile


REPO_ROOT = Path(__file__).resolve().parent.parent

MIT_FALLBACK_LICENSE = """MIT License

Copyright (c) KotoJP Contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.
"""


def default_version() -> str:
    cfg = REPO_ROOT / "release.config.json"
    if cfg.is_file():
        return str(json.loads(cfg.read_text(encoding="utf-8")).get("version", "4.6.0"))
    return "4.6.0"


def build_quick_guide(version: str) -> str:
    return f"""============================================================
  KotoJP v{version} - Tu dien Viet-Nhat & Hoc JLPT N5-N1 Offline
  Windows | macOS | Android | iOS
============================================================

1. CACH MO UNG DUNG (PORTABLE - KHONG CAN CAI DAT)
   - Giai nen toan bo thu muc "KotoJP" ra Desktop, Documents hoac o D:\\.
   - Nhap dup chuot vao file "KotoJP.exe" de mo app ngay.
   - Nen giu nguyen thu muc KotoJP de du lieu hoc tap duoc luu gon
     trong thu muc "kotojp_data" ben canh KotoJP.exe.
   - (Co them bo cai dat KotoJP-windows-x64-setup.exe va goi winget.)

2. 5 MAN HINH HOC TAP TOI GIAN (OFFLINE 100%)
   - Hom nay:   Placement Test 2 phut, chon trinh do (Chua biet chu / N5-N1),
                lo trinh 3 buoc ngay, Streak Freeze & 3 bai de xuat.
   - Tra cuu:   23.000 tu N5-N1 (100% nghia tieng Viet, 23.000 vi du JP+VI - 100%)
                + 2.136 Kanji Joyo (100% Han Viet chuan hoa, tap viet KanjiVG
                cham diem truc tiep). Tim bang Kanji, Kana, Romaji, Han Viet,
                tieng Viet khong dau, tieng Anh, Gairaigo; tu tach the,
                Pitch Accent, chia 10 the, + Them vao the on.
                Phim tat: Ctrl+K (trong app) hoac Ctrl+Shift+J (toan he thong).
   - Luyen tap: The ghi nho thong minh (Hoan tac, ghi chu ca nhan, tu doc),
                Trac nghiem 4 che do (Nghe hieu 0.75x/1.0x, an/hien chu),
                Go dap an (live Romaji -> Hiragana) & Thi thu JLPT 4 phan.
   - Khoa hoc:  238 bai tu vung N5-N1 (7.115 tu, Han Viet chuan hoa)
                + 450 mau ngu phap N5-N1 (SRS FSRS v5, quiz dien cau)
                + 50 bai doc hieu Dokkai (112 cau hoi, Furigana & dich nghia)
                + Bang chu cai (Hiragana/Katakana) + bo "Tu cua toi".
   - Thong ke:  Bieu do 30 ngay, Du bao 14 ngay, Muc do thanh thao, Tu hay quen,
                Am thanh Windows OneCore/SAPI + tuy chon VOICEVOX noi bo (127.0.0.1:50021),
                Dong bo nhanh QR Code (Wi-Fi noi bo, ma hoa an toan),
                Dong bo 2 chieu Cloud (OneDrive/Google Drive/iCloud, .kotojp.enc),
                Xuat the sang Anki (.tsv), Giay phep (LICENSES/) & Quyen rieng tu, Cap nhat.

3. DONG BO NHANH WI-FI (QR CODE), ANKI TSV & DONG BO 2 CHIEU CLOUD
   - Tai tab Thong ke -> "Dong bo nhanh (QR Code)" -> Tao ma QR tren may tinh,
     sau do mo KotoJP Android / iOS -> quet ma QR de gop tien do 2 chieu.
   - Chon thu muc OneDrive / Google Drive de dong bo 2 chieu (doc -> gop LWW
     -> ghi nguyen tu, tuy chon mat khau ma hoa .kotojp.enc).
   - Bam "Xuat the sang Anki (.tsv)" de chuyen bo the hoc sang Anki bat cu luc nao.

4. CAP NHAT PHIEN BAN MOI
   - App tu kiem tra nhe moi ngay (toi da 1 lan/24h) hoac bam "Kiem tra cap nhat"
     trong tab Thong ke. Ban moi duoc xac minh an toan truoc khi cai dat va luon
     giu nguyen toan bo du lieu hoc tap.
"""


def package_windows_zip(*, exe_path: Path, out_zip: Path, version: str) -> list[str]:
    if not exe_path.is_file():
        raise FileNotFoundError(f"Windows executable not found: {exe_path}")

    magic = exe_path.read_bytes()[:2]
    if magic != b"MZ":
        raise ValueError(f"Expected valid Windows PE binary (MZ header), got {magic!r}")

    out_zip.parent.mkdir(parents=True, exist_ok=True)
    tmp_zip = out_zip.with_suffix(out_zip.suffix + ".tmp")
    if tmp_zip.exists():
        tmp_zip.unlink()

    license_src = REPO_ROOT / "LICENSE"
    notices_src = REPO_ROOT / "THIRD_PARTY_NOTICES.md"

    added: list[str] = []
    fixed_time = (2026, 12, 26, 0, 0, 0)

    def write_bytes(zf: zipfile.ZipFile, arcname: str, data: bytes, external_attr: int = 0o644 << 16) -> None:
        zi = zipfile.ZipInfo(filename=arcname, date_time=fixed_time)
        zi.compress_type = zipfile.ZIP_DEFLATED
        zi.external_attr = external_attr
        zf.writestr(zi, data, compress_type=zipfile.ZIP_DEFLATED)
        added.append(arcname)

    try:
        with zipfile.ZipFile(tmp_zip, mode="w", compression=zipfile.ZIP_DEFLATED, compresslevel=6) as zf:
            write_bytes(zf, "KotoJP/KotoJP.exe", exe_path.read_bytes(), external_attr=0o755 << 16)
            write_bytes(zf, "KotoJP/HuongDanSuDung.txt", build_quick_guide(version).encode("utf-8"))
            if license_src.is_file():
                write_bytes(zf, "KotoJP/LICENSE.txt", license_src.read_bytes())
            else:
                write_bytes(zf, "KotoJP/LICENSE.txt", MIT_FALLBACK_LICENSE.encode("utf-8"))
            if notices_src.is_file():
                write_bytes(zf, "KotoJP/THIRD_PARTY_NOTICES.txt", notices_src.read_bytes())
            licenses_dir = REPO_ROOT / "LICENSES"
            if licenses_dir.is_dir():
                for lic_file in sorted(licenses_dir.iterdir()):
                    if lic_file.is_file():
                        write_bytes(zf, f"KotoJP/LICENSES/{lic_file.name}", lic_file.read_bytes())

        with zipfile.ZipFile(tmp_zip, mode="r") as zf:
            bad = zf.testzip()
            if bad is not None:
                raise RuntimeError(f"ZIP integrity check failed on entry: {bad}")
            if "KotoJP/KotoJP.exe" not in zf.namelist():
                raise RuntimeError("ZIP output is missing KotoJP/KotoJP.exe")

        os.replace(tmp_zip, out_zip)
    except Exception:
        if tmp_zip.exists():
            tmp_zip.unlink()
        raise

    return added


def cmd_self_test() -> int:
    with tempfile.TemporaryDirectory() as tmp:
        tmp_dir = Path(tmp)
        dummy_exe = tmp_dir / "kotojp-desktop.exe"
        dummy_exe.write_bytes(b"MZ" + b"\x00" * 62 + b"\x40\x00\x00\x00" + b"PE\0\0" + b"\x00" * 64)
        out_zip = tmp_dir / "KotoJP-windows-x64.zip"
        entries = package_windows_zip(exe_path=dummy_exe, out_zip=out_zip, version=default_version())
        assert "KotoJP/KotoJP.exe" in entries
        assert "KotoJP/HuongDanSuDung.txt" in entries
        assert "KotoJP/LICENSE.txt" in entries
        assert "KotoJP/THIRD_PARTY_NOTICES.txt" in entries
        for lic_name in [
            "CC-BY-SA-4.0.txt",
            "OFL-1.1.txt",
            "Apache-2.0.txt",
            "MPL-2.0.txt",
            "BSD-3-Clause.txt",
        ]:
            assert f"KotoJP/LICENSES/{lic_name}" in entries, f"Missing LICENSES/{lic_name}"
        assert "KotoJP/open-lan-sync-firewall.ps1" not in entries
        print(f"[PASS] package-windows-zip self-test OK ({len(entries)} entries)")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Create portable KotoJP Windows x64 ZIP package")
    parser.add_argument("--exe", type=Path, help="Path to compiled kotojp-desktop.exe / KotoJP.exe")
    parser.add_argument("--out", type=Path, help="Output .zip path")
    parser.add_argument("--version", default=default_version(), help="App SemVer string (without v prefix)")
    parser.add_argument("--self-test", action="store_true", help="Run packaging self-test")
    args = parser.parse_args()

    if args.self_test:
        return cmd_self_test()

    if not args.exe or not args.out:
        parser.error("--exe and --out are required unless --self-test is set")

    entries = package_windows_zip(exe_path=args.exe, out_zip=args.out, version=args.version)
    size_mb = args.out.stat().st_size / (1024.0 * 1024.0)
    print(f"[OK] Packaged {args.out} ({size_mb:.2f} MB):")
    for name in entries:
        print(f"  - {name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
