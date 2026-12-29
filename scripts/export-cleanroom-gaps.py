#!/usr/bin/env python3
"""
Export clean-room gap batches from a strict open-license dictionary baseline pack.

Reads a strict baseline pack (e.g. target/cleanroom/dict_strict_baseline.json.gz)
and optional strict kanji pack, reports exact missing counts for meaningVi,
exampleJp/Vi, and hanviet, and writes JSONL batches containing ONLY:
  kanji, hiragana, posTags, meaningEn, level
No JDict / JaViDic / meaningVi / example content is ever exported.
"""

from __future__ import annotations

import argparse
import gzip
import hashlib
import json
import sys
from collections import Counter
from pathlib import Path

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
if hasattr(sys.stderr, "reconfigure"):
    sys.stderr.reconfigure(encoding="utf-8", errors="replace")

FORBIDDEN_PROVENANCE = frozenset({
    "jdict",
    "javidic",
    "javidic_direct",
    "hanviet-fallback",
    "hanviet.json",
    "vanvuvuong",
})

ALLOWED_DICT_KEYS = ("kanji", "hiragana", "posTags", "meaningEn", "level")


def _load_gzip_json(path: Path):
    if not path.exists():
        raise FileNotFoundError(f"Missing input pack: {path}")
    return json.loads(gzip.decompress(path.read_bytes()).decode("utf-8"))


def _check_sidecar_clean(pack_path: Path) -> None:
    sidecar = Path(f"{pack_path}.provenance.json")
    if not sidecar.exists():
        raise FileNotFoundError(
            f"Refusing pack {pack_path}: missing required provenance sidecar {sidecar.name}"
        )
    meta = json.loads(sidecar.read_text(encoding="utf-8"))
    if meta.get("strictOpenLicense") is not True:
        raise ValueError(f"Refusing non-strict pack {pack_path} ({sidecar.name}: strictOpenLicense != true)")
    expected_sha = str(meta.get("packSha256") or "").strip().lower()
    if expected_sha:
        actual_sha = hashlib.sha256(pack_path.read_bytes()).hexdigest().lower()
        if actual_sha != expected_sha:
            raise ValueError(
                f"Refusing pack {pack_path}: packSha256 mismatch ({actual_sha} != {expected_sha})"
            )
    for section in ("meaningVi", "exampleJpVi", "hanviet"):
        counts = meta.get(section) or {}
        if not isinstance(counts, dict):
            continue
        for src, cnt in counts.items():
            if cnt and str(src).strip().lower() in FORBIDDEN_PROVENANCE:
                raise ValueError(
                    f"Refusing pack {pack_path}: forbidden provenance {src!r} ({cnt}) in {section}"
                )


def _to_clean_row(entry: dict) -> dict[str, str]:
    return {key: str(entry.get(key) or "").strip() for key in ALLOWED_DICT_KEYS}


def _write_batches(out_dir: Path, prefix: str, rows: list[dict[str, str]], batch_size: int) -> int:
    if not rows:
        return 0
    written = 0
    for idx in range(0, len(rows), batch_size):
        chunk = rows[idx : idx + batch_size]
        batch_num = (idx // batch_size) + 1
        out_path = out_dir / f"{prefix}_{batch_num:04d}.jsonl"
        with out_path.open("w", encoding="utf-8", newline="\n") as fh:
            for row in chunk:
                assert tuple(row.keys()) == ALLOWED_DICT_KEYS, f"Unexpected keys: {row.keys()}"
                fh.write(json.dumps(row, ensure_ascii=False) + "\n")
        written += 1
    return written


def main() -> int:
    parser = argparse.ArgumentParser(description="Export clean-room dictionary gap JSONL batches")
    parser.add_argument(
        "--input",
        type=Path,
        default=Path("target/cleanroom/dict_strict_baseline.json.gz"),
        help="Strict baseline dict_core.json.gz path",
    )
    parser.add_argument(
        "--kanji-input",
        type=Path,
        default=None,
        help="Optional strict baseline kanji_joyo.json.gz path",
    )
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=Path("target/cleanroom/gaps"),
        help="Directory to write clean JSONL gap batches",
    )
    parser.add_argument(
        "--batch-size",
        type=int,
        default=250,
        help="Maximum rows per JSONL batch file",
    )
    args = parser.parse_args()

    if args.batch_size <= 0:
        raise ValueError("--batch-size must be > 0")

    _check_sidecar_clean(args.input)
    dict_data = _load_gzip_json(args.input)
    if not isinstance(dict_data, list):
        raise ValueError(f"Expected JSON list in {args.input}")

    missing_vi_rows: list[dict[str, str]] = []
    missing_ex_only_rows: list[dict[str, str]] = []
    missing_ex_total = 0
    missing_both = 0
    missing_vi_by_lvl: Counter[str] = Counter()
    missing_ex_by_lvl: Counter[str] = Counter()
    missing_dict_hv = 0

    for entry in dict_data:
        has_vi = bool(str(entry.get("meaningVi") or "").strip())
        has_ex = bool(
            str(entry.get("exampleJp") or "").strip() and str(entry.get("exampleVi") or "").strip()
        )
        lvl = str(entry.get("level") or "EXP").strip() or "EXP"
        kanji_str = str(entry.get("kanji") or "")
        if any((0x4E00 <= ord(c) <= 0x9FFF) or (0x3400 <= ord(c) <= 0x4DBF) for c in kanji_str):
            if not str(entry.get("hanviet") or "").strip():
                missing_dict_hv += 1
        if not has_ex:
            missing_ex_total += 1
            missing_ex_by_lvl[lvl] += 1
        if not has_vi:
            missing_vi_rows.append(_to_clean_row(entry))
            missing_vi_by_lvl[lvl] += 1
            if not has_ex:
                missing_both += 1
        elif not has_ex:
            missing_ex_only_rows.append(_to_clean_row(entry))

    args.out_dir.mkdir(parents=True, exist_ok=True)
    for old in args.out_dir.glob("*.jsonl"):
        old.unlink()

    vi_batches = _write_batches(args.out_dir, "meaning_vi_batch", missing_vi_rows, args.batch_size)
    ex_batches = _write_batches(args.out_dir, "example_only_batch", missing_ex_only_rows, args.batch_size)

    total = len(dict_data)
    print(f"[GAPS] Input dict: {args.input} ({total} entries)")
    print(
        f"[GAPS] Missing meaningVi: {len(missing_vi_rows)}/{total} "
        f"({100.0 * len(missing_vi_rows) / max(1, total):.1f}%) -> {vi_batches} batch(es)"
    )
    print(
        f"[GAPS] Missing exampleJp/Vi: {missing_ex_total}/{total} "
        f"({100.0 * missing_ex_total / max(1, total):.1f}%) "
        f"[both missing: {missing_both}, example-only: {len(missing_ex_only_rows)}] -> {ex_batches} batch(es)"
    )
    print(f"[GAPS] Dict entries with kanji missing hanviet: {missing_dict_hv}")
    lvl_order = ["N5", "N4", "N3", "N2", "N1", "EXP"]
    lvl_keys = [k for k in lvl_order if k in missing_vi_by_lvl or k in missing_ex_by_lvl]
    lvl_keys += sorted(k for k in (set(missing_vi_by_lvl) | set(missing_ex_by_lvl)) if k not in lvl_keys)
    if lvl_keys:
        print("[GAPS] By level (missing meaningVi / missing exampleJp+Vi):")
        for k in lvl_keys:
            print(f"    {k:<4} {missing_vi_by_lvl[k]:>6} / {missing_ex_by_lvl[k]:>6}")

    if args.kanji_input is not None:
        _check_sidecar_clean(args.kanji_input)
        kanji_data = _load_gzip_json(args.kanji_input)
        if not isinstance(kanji_data, list):
            raise ValueError(f"Expected JSON list in {args.kanji_input}")
        k_missing_hv = [k for k in kanji_data if not str(k.get("hanviet") or "").strip()]
        k_missing_vi = [k for k in kanji_data if not str(k.get("meaningVi") or "").strip()]
        print(
            f"[GAPS] Input kanji: {args.kanji_input} ({len(kanji_data)} entries)"
        )
        print(
            f"[GAPS] Kanji missing hanviet: {len(k_missing_hv)}/{len(kanji_data)} "
            f"({100.0 * len(k_missing_hv) / max(1, len(kanji_data)):.1f}%)"
        )
        print(
            f"[GAPS] Kanji missing meaningVi: {len(k_missing_vi)}/{len(kanji_data)} "
            f"({100.0 * len(k_missing_vi) / max(1, len(kanji_data)):.1f}%)"
        )
        if k_missing_hv:
            khv_rows = [
                {
                    "kanji": str(k.get("ch") or "").strip(),
                    "hiragana": str(k.get("kunReadings") or "").strip(),
                    "posTags": "",
                    "meaningEn": str(k.get("meaningEn") or "").strip(),
                    "level": str(k.get("jlpt") or "").strip(),
                }
                for k in k_missing_hv
            ]
            k_batches = _write_batches(args.out_dir, "kanji_hanviet_batch", khv_rows, args.batch_size)
            print(f"[GAPS] Wrote {k_batches} kanji hanviet batch(es) to {args.out_dir}")

    print(f"[OK] Clean JSONL batches written to {args.out_dir} (keys: {', '.join(ALLOWED_DICT_KEYS)})")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
