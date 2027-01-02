#!/usr/bin/env python3
"""
Build KotoJP offline Vietnamese JLPT N5-N1 grammar pack -> data/grammar_n5_n1.json.gz.

Reads curated patterns from data/sources/grammar_n5_n1.json (450 patterns: N5=80, N4=85,
N3=105, N2=100, N1=80), derives blankPromptJp if omitted, normalizes to Unicode NFC,
writes deterministic gzip, and verifies all constraints.
"""

from __future__ import annotations

import argparse
import gzip
import json
import re
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA_DIR = ROOT / "data"
SRC_PATH = DATA_DIR / "sources" / "grammar_n5_n1.json"
OUT_PATH = DATA_DIR / "grammar_n5_n1.json.gz"

EXPECTED_LEVEL_COUNTS = {"N5": 80, "N4": 85, "N3": 105, "N2": 100, "N1": 80}


def derive_blank_prompt(pattern: str, example_jp: str) -> str:
    """Create a contextual fill-in-the-blank prompt using （＿＿＿） for Grammar Quiz/SRS."""
    if not example_jp:
        return ""
    raw_pat = re.sub(r"\([^)]*\)", "", pattern)
    cands: list[str] = []
    for part in raw_pat.split("/"):
        p = part.strip()
        p_clean = p.replace("〜", "").replace("~", "").strip()
        if not p_clean:
            continue
        if "〜" in p and not p.startswith("〜") and not p.endswith("〜"):
            continue
        if p_clean not in cands:
            cands.append(p_clean)
        for suf in ("です", "ます", "だ", "である", "する"):
            if p_clean.endswith(suf) and len(p_clean) > len(suf) + 1:
                stem = p_clean[: -len(suf)]
                if stem not in cands:
                    cands.append(stem)
    cands.sort(key=len, reverse=True)
    for c in cands:
        if c in example_jp:
            return example_jp.replace(c, "（＿＿＿）", 1)
    for c in cands:
        if len(c) >= 3 and c[:-1] in example_jp:
            return example_jp.replace(c[:-1], "（＿＿＿）", 1)
    return ""


def nfc_deep(obj):
    if isinstance(obj, str):
        return unicodedata.normalize("NFC", obj)
    if isinstance(obj, dict):
        return {nfc_deep(k): nfc_deep(v) for k, v in obj.items()}
    if isinstance(obj, list):
        return [nfc_deep(v) for v in obj]
    return obj


def count_nfd_strings(obj) -> int:
    count = 0

    def walk(x) -> None:
        nonlocal count
        if isinstance(x, str):
            if x != unicodedata.normalize("NFC", x):
                count += 1
        elif isinstance(x, dict):
            for k, v in x.items():
                walk(k)
                walk(v)
        elif isinstance(x, list):
            for v in x:
                walk(v)

    walk(obj)
    return count


def build_entries() -> list[dict]:
    assert SRC_PATH.is_file(), f"Missing source dataset: {SRC_PATH}"
    entries = json.loads(SRC_PATH.read_text(encoding="utf-8"))
    for item in entries:
        if not (item.get("blankPromptJp") or "").strip():
            blank = derive_blank_prompt(item.get("pattern", ""), item.get("exampleJp", ""))
            if blank:
                item["blankPromptJp"] = blank
    return nfc_deep(entries)


def verify_pack() -> int:
    assert OUT_PATH.exists(), f"Missing {OUT_PATH}"
    size_kb = OUT_PATH.stat().st_size / 1024.0
    data = json.loads(gzip.decompress(OUT_PATH.read_bytes()).decode("utf-8"))
    nfd_count = count_nfd_strings(data)
    assert nfd_count == 0, f"Found {nfd_count} NFD strings in grammar pack"
    counts: dict[str, int] = {}
    seen_ids: set[str] = set()
    seen_patterns: set[str] = set()
    blank_count = 0
    blank_by_level: dict[str, int] = {lvl: 0 for lvl in EXPECTED_LEVEL_COUNTS}
    for g in data:
        gid = g.get("id", "")
        assert gid and gid not in seen_ids, f"Invalid/duplicate grammar id: {gid}"
        seen_ids.add(gid)
        lvl = g.get("level", "")
        assert lvl in EXPECTED_LEVEL_COUNTS, f"Invalid level: {lvl}"
        counts[lvl] = counts.get(lvl, 0) + 1
        pat = (g.get("pattern") or "").strip()
        assert pat, f"Empty pattern for {gid}"
        assert pat not in seen_patterns, f"Duplicate pattern globally: {pat} ({gid})"
        seen_patterns.add(pat)
        for field in (
            "pattern",
            "romaji",
            "meaningVi",
            "formation",
            "explanationVi",
            "exampleJp",
            "exampleVi",
            "example2Jp",
            "example2Vi",
        ):
            assert (g.get(field) or "").strip(), f"Empty {field} for {gid}"
        blank_prompt = (g.get("blankPromptJp") or "").strip()
        assert blank_prompt.count("（＿＿＿）") == 1, (
            f"Expected exactly 1 （＿＿＿） blank in blankPromptJp for {gid}, got: {blank_prompt!r}"
        )
        blank_count += 1
        blank_by_level[lvl] += 1
    assert len(data) == 450, f"Expected exactly 450 grammar entries, got {len(data)}"
    assert counts == EXPECTED_LEVEL_COUNTS, (
        f"Level count mismatch: got {counts}, expected {EXPECTED_LEVEL_COUNTS}"
    )
    assert blank_by_level == EXPECTED_LEVEL_COUNTS, (
        f"blankPromptJp must be 100% per level: got {blank_by_level}, expected {EXPECTED_LEVEL_COUNTS}"
    )
    assert size_kb <= 250.0, f"Grammar pack too big: {size_kb:.1f} KB"
    first_150_ids = [g["id"] for g in data[:150]]
    assert (
        len(set(first_150_ids)) == 150
        and first_150_ids[0] == "gr_n5_001"
        and first_150_ids[149] == "gr_n1_150"
    ), f"Legacy 150 IDs shifted: first={first_150_ids[0]}, last={first_150_ids[149]}"
    blank_pct = 100.0 * blank_count / len(data)
    print(
        f"[VERIFY] grammar_n5_n1.json.gz: {len(data)} entries ({size_kb:.1f} KB) -> "
        f"{counts}, blankPromptJp={blank_count}/{len(data)} ({blank_pct:.1f}%) {blank_by_level}"
    )
    print("[OK] Offline Vietnamese JLPT N5-N1 grammar pack verified!")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Build KotoJP offline Vietnamese JLPT grammar pack")
    parser.add_argument("--verify", action="store_true", help="Only verify existing pack")
    args = parser.parse_args()
    if args.verify:
        return verify_pack()
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    entries = build_entries()
    raw = json.dumps(entries, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    OUT_PATH.write_bytes(gzip.compress(raw, compresslevel=9, mtime=0))
    return verify_pack()


if __name__ == "__main__":
    raise SystemExit(main())
