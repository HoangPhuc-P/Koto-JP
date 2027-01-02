#!/usr/bin/env python3
"""
Build KotoJP offline Vietnamese JLPT N5-N1 Reading Comprehension (Dokkai) pack
-> data/reading_n5_n1.json.gz.

Reads 100 original curated passages (20 per level N5-N1, >=250 MCQ questions) from
data/sources/reading_n5_n1.json, normalizes to Unicode NFC, writes deterministic gzip,
and verifies all constraints (including preservation of all 50 legacy IDs).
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
SRC_PATH = DATA_DIR / "sources" / "reading_n5_n1.json"
OUT_PATH = DATA_DIR / "reading_n5_n1.json.gz"

EXPECTED_LEVELS = ("N5", "N4", "N3", "N2", "N1")
EXPECTED_COUNTS = {"N5": 20, "N4": 20, "N3": 24, "N2": 28, "N1": 28}
EXPECTED_TOTAL = 120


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


def verify_pack() -> int:
    assert OUT_PATH.exists(), f"Missing {OUT_PATH}"
    size_kb = OUT_PATH.stat().st_size / 1024.0
    data = json.loads(gzip.decompress(OUT_PATH.read_bytes()).decode("utf-8"))
    nfd_count = count_nfd_strings(data)
    assert nfd_count == 0, f"Found {nfd_count} NFD strings in reading pack"
    assert len(data) == EXPECTED_TOTAL, f"Expected exactly {EXPECTED_TOTAL} passages, got {len(data)}"

    counts: dict[str, int] = {}
    seen_ids: set[str] = set()
    seen_titles: set[str] = set()
    total_q = 0
    for p in data:
        pid = (p.get("id") or "").strip()
        assert pid and pid not in seen_ids, f"Invalid/duplicate reading id: {pid}"
        seen_ids.add(pid)
        lvl = p.get("level", "")
        assert lvl in EXPECTED_LEVELS, f"Invalid level for {pid}: {lvl}"
        counts[lvl] = counts.get(lvl, 0) + 1
        for field in ("titleJp", "titleVi", "passageJp", "passageFurigana", "translationVi"):
            assert (p.get(field) or "").strip(), f"Empty {field} in {pid}"
        title_jp = p["titleJp"].strip()
        assert title_jp not in seen_titles, f"Duplicate titleJp '{title_jp}' in {pid}"
        seen_titles.add(title_jp)
        # Enforce strict ruby alignment on expanded passages (read_*_11..28)
        if pid.endswith(tuple(f"_{n:02d}" for n in range(11, 29))):
            stripped = re.sub(r"\[[^\]]+\]", "", p["passageFurigana"])
            assert stripped == p["passageJp"], f"Furigana mismatch in {pid}"
        kv = p.get("keyVocab")
        assert isinstance(kv, list) and len(kv) >= 2 and all(isinstance(w, str) and w.strip() for w in kv), (
            f"Invalid keyVocab in {pid}: {kv}"
        )
        qs = p.get("questions")
        assert isinstance(qs, list) and 2 <= len(qs) <= 4, (
            f"Expected 2-4 questions in {pid}, got {len(qs) if qs else 0}"
        )
        for qi, q in enumerate(qs):
            for qf in ("questionJp", "questionVi", "explanationVi"):
                assert (q.get(qf) or "").strip(), f"Empty {qf} in {pid}[q{qi}]"
            opts = q.get("options")
            assert isinstance(opts, list) and len(opts) == 4, f"Expected 4 options in {pid}[q{qi}]"
            cleaned = [o.strip() for o in opts if isinstance(o, str) and o.strip()]
            assert len(cleaned) == 4 and len(set(cleaned)) == 4, (
                f"Duplicate/empty options in {pid}[q{qi}]: {opts}"
            )
            ci = q.get("correctIndex")
            assert isinstance(ci, int) and 0 <= ci < 4, f"Invalid correctIndex in {pid}[q{qi}]: {ci}"
            total_q += 1

    # Verify all 50 legacy IDs preserved verbatim
    for lvl in EXPECTED_LEVELS:
        exp_n = EXPECTED_COUNTS[lvl]
        assert counts.get(lvl, 0) == exp_n, (
            f"Expected {exp_n} passages for {lvl}, got {counts}"
        )
        for i in range(1, 11):
            legacy_id = f"read_{lvl.lower()}_{i:02d}"
            assert legacy_id in seen_ids, f"Missing legacy reading id: {legacy_id}"

    assert total_q >= 310, f"Expected >= 310 questions, got {total_q}"
    assert size_kb <= 250.0, f"Reading pack too big: {size_kb:.1f} KB"

    print(
        f"[VERIFY] reading_n5_n1.json.gz: {len(data)} passages, {total_q} questions "
        f"({size_kb:.1f} KB) -> {counts}"
    )
    print("[OK] Offline Vietnamese JLPT N5-N1 Dokkai reading pack verified!")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description="Build KotoJP offline Vietnamese JLPT Dokkai reading pack")
    parser.add_argument("--verify", action="store_true", help="Only verify existing pack")
    args = parser.parse_args()
    if args.verify:
        return verify_pack()
    assert SRC_PATH.is_file(), f"Missing source dataset: {SRC_PATH}"
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    entries = nfc_deep(json.loads(SRC_PATH.read_text(encoding="utf-8")))
    raw = json.dumps(entries, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    OUT_PATH.write_bytes(gzip.compress(raw, compresslevel=9, mtime=0))
    return verify_pack()


if __name__ == "__main__":
    raise SystemExit(main())
