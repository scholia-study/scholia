#!/usr/bin/env python3
"""Translation-independence gate for kant0 English files.

kant5's gate, run against kant1's control (the Cambridge text holds the A
edition's passages too). Page references printed inside the control's
sentences are dropped, so they can't hide a run. For the orchestrator only.

FAIL above 5% overlap. REVIEW from 3%, or for a shared run of 15 words: reword
only where an equally natural and accurate wording exists.

Usage: overlap_gate.py [--spans K] <file.md> [<file.md> ...]
"""

import html
import importlib.util
import re
from pathlib import Path

REPO = Path(__file__).resolve().parents[3]
CONTROL = REPO / "assets/kant1/control/text"

spec = importlib.util.spec_from_file_location(
    "kant5_gate", REPO / ".agents/skills/kant5-translate/overlap_gate.py"
)
gate = importlib.util.module_from_spec(spec)
spec.loader.exec_module(gate)


def controls():
    pages = sorted(CONTROL.glob("*.html"))
    if not pages:
        raise SystemExit(f"control text not found: {CONTROL}")
    raw = " ".join(p.read_text(encoding="utf-8", errors="ignore") for p in pages)
    text = html.unescape(re.sub(r"<[^>]+>", " ", raw))
    text = re.sub(r"\[?\b[AB]\s?(?:\d+|[ivxl]+)\b\]?(?:\s*/\s*B\s?\d+)?", " ", text)
    return [("cambridge", gate.tokenize(text))]


def verdict(overlap, longest):
    if overlap > 0.05:
        return "FAIL"
    return "REVIEW" if overlap >= 0.03 or longest >= 15 else "PASS"


gate.controls = controls
gate.verdict = verdict
gate.SOURCE_DIR = REPO / "assets/kant0/curated/md_modernized"

if __name__ == "__main__":
    gate.main()
