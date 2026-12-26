#!/usr/bin/env python3
"""Terminology gate for the English of a staged Plato dialogue, or of Aristotle.

    python3 scripts/plato_staged_terminology_gate.py <corpus>

Two checks:

  1. TABLE INTEGRITY — no English rendering is claimed by two different Greek
     terms unless the collision is declared deliberate. Pure property of the
     table; runs even before a word is translated.

  2. RENDERING CONSISTENCY — where a Greek sentence carries a governed term,
     its English counterpart carries the governed rendering. The editions are
     sentence-parity locked, so sentence N of the Greek faces sentence N of the
     English and the comparison is exact rather than approximate.

Check 2 is reported as a per-term compliance rate with a floor rather than a
per-occurrence abort: a translator may legitimately carry a term across a
sentence boundary, and a rule that forbids that would be gamed by writing worse
English. A term that drifts genuinely shows up as a rate collapse, not a single
miss.

Sentences come from the parser that feeds the import (plato_staged_structs), so
headings and speaker lines are already apart from the text. A Greek and an
English block with different sentence counts fail the run: past that point
sentence N no longer faces sentence N, and nothing there could be checked.

The table's scope column names the conversations a term is governed in, for a
dialogue grouped into them (plato2: gorgias / polus / callicles), or the books of a
work in books (aristotle1: book_iii); elsewhere it is `*`.
"""

import argparse
import re
import sys
import tempfile
import unicodedata
from pathlib import Path

from plato_staged_structs import parse_edition, text_blocks


def fold(s):
    """Accent- and breathing-folded Greek, final sigma normalised.

    Mirrors the SQL grc_fold in migration 0029: iota subscript (U+0345) is
    kept, everything else combining is dropped.
    """
    s = unicodedata.normalize("NFD", s.lower())
    s = "".join(c for c in s if not unicodedata.combining(c) or c == "ͅ")
    return unicodedata.normalize("NFC", s).replace("ς", "σ")


def load_table(path):
    if not path.exists():
        return []
    rows = []
    for line in path.read_text(encoding="utf-8").splitlines():
        if not line.startswith("|") or line.startswith("|---"):
            continue
        cells = [c.strip().replace(r"\|", "|")
                 for c in re.split(r"(?<!\\)\|", line.strip().strip("|"))]
        if len(cells) < 4 or cells[0] in ("Greek",):
            continue
        greek, stem, english, root = cells[0], cells[1], cells[2], cells[3]
        conversations = cells[4] if len(cells) > 4 else "*"
        note = cells[5] if len(cells) > 5 else ""
        rows.append(
            {
                "greek": greek,
                "stem": stem,
                "english": english,
                "root": root.lower(),
                "conversations": conversations,
                "note": note,
                # A collision is deliberate only if the note says so in the
                # agreed form; anything else is an accident and fails.
                "alias_ok": "same rendering as" in note.lower(),
            }
        )
    return rows


def check_table(rows):
    """No rendering shared by two governed terms."""
    by_rendering = {}
    for r in rows:
        by_rendering.setdefault(r["english"].lower(), []).append(r)
    problems = []
    for rendering, group in sorted(by_rendering.items()):
        if len(group) < 2:
            continue
        if all(g["alias_ok"] for g in group[1:]):
            print(
                f"  declared alias: {' / '.join(g['greek'] for g in group)}"
                f" -> {rendering!r}"
            )
            continue
        problems.append(
            f"  {rendering!r} claimed by "
            + ", ".join(g["greek"] for g in group)
            + " with no declared alias"
        )
    return problems


def conversation_of(node):
    """A division's path opens with the conversation it is grouped under."""
    return node["path"].split(".")[0]


def in_scope(row, conversation):
    """A term listed `*` is governed everywhere; a comma-separated list scopes
    it to those conversations only. `-` means
    advisory: never enforced, because no stem can separate the senses."""
    if row["conversations"] == "-":
        return False
    if row["conversations"] == "*":
        return True
    return conversation in {c.strip() for c in row["conversations"].split(",")}


def sentence_pairs(greek, english):
    """(node, Greek sentence, English sentence) throughout, and every place
    where the two editions stop facing each other."""
    pairs, unpaired = [], []
    if len(greek) != len(english):
        unpaired.append(f"{len(greek)} Greek divisions, {len(english)} English")
    for gnode, enode in zip(greek, english):
        gblocks, eblocks = text_blocks(gnode), text_blocks(enode)
        where = gnode["source_ref"]
        if len(gblocks) != len(eblocks):
            unpaired.append(f"{where}: {len(gblocks)} Greek blocks, "
                            f"{len(eblocks)} English")
            continue
        for gb, eb in zip(gblocks, eblocks):
            gsents = [s["text"] for s in gb["sentences"]]
            esents = [s["text"] for s in eb["sentences"]]
            if len(gsents) != len(esents):
                unpaired.append(f"{where}: {len(gsents)} Greek sentences, "
                                f"{len(esents)} English: {eb['text'][:60]}")
                continue
            pairs += [(gnode, g, e) for g, e in zip(gsents, esents)]
    return pairs, unpaired


def holds_root(root, english):
    """A root cell is one substring, or alternatives separated by `|`."""
    return any(alt and alt in english for alt in root.split("|"))


def check_consistency(rows, pairs):
    """A governed term's rendering, everywhere it occurs."""
    stats = {r["greek"]: [0, 0] for r in rows}
    misses = []
    for node, gs, es in pairs:
        gf, ef = fold(gs), es.lower()
        for r in rows:
            if not in_scope(r, conversation_of(node)):
                continue
            # Anchored at a word start: an unanchored stem matches
            # mid-word, which no English wording could ever satisfy.
            if r["stem"] and re.search(rf"(?<![Ͱ-Ͽἀ-῿])(?:{r['stem']})", gf):
                stats[r["greek"]][1] += 1
                if holds_root(r["root"], ef):
                    stats[r["greek"]][0] += 1
                else:
                    misses.append((r["greek"], r["english"],
                                   node["source_ref"], " ".join(es.split())[:90]))
    return stats, misses


def main():
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("corpus", help="e.g. plato2")
    ap.add_argument("--floor", type=float, default=0.90,
                    help="minimum per-term compliance rate (default 0.90)")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()
    import os
    os.chdir(Path(__file__).resolve().parent.parent)

    if args.self_test:
        return self_test()

    base = Path("assets") / args.corpus
    table = base / "TERMINOLOGY.md"
    english_dir = base / "curated/md_modernized_translated"

    if not table.exists():
        print(f"no terminology table yet — skipped ({table} not written).")
        print("Gate is ready.")
        return 0

    rows = load_table(table)
    print(f"terminology table: {len(rows)} governed terms")

    problems = check_table(rows)
    if problems:
        print("\nFAIL — table integrity:")
        print("\n".join(problems))
        return 1
    print("  table integrity ok — no undeclared collisions")

    if not english_dir.exists() or not any(english_dir.glob("*.md")):
        print(f"\nNo translation in {english_dir} yet; consistency check "
              f"skipped. Gate is ready.")
        return 0

    pairs, unpaired = sentence_pairs(
        parse_edition(args.corpus), parse_edition(args.corpus, translation=True))
    if unpaired:
        print(f"\nFAIL — the editions do not pair at {len(unpaired)} place(s):")
        for problem in unpaired:
            print(f"  {problem}")
        return 1
    stats, misses = check_consistency(rows, pairs)
    print(f"\nchecked {len(pairs)} sentence pairs")
    failed = []
    for term, (hit, total) in sorted(stats.items(), key=lambda kv: kv[1][1],
                                     reverse=True):
        if not total:
            continue
        rate = hit / total
        flag = "" if rate >= args.floor else "  << below floor"
        print(f"  {term:<14} {hit:>4}/{total:<4} {rate:6.1%}{flag}")
        if rate < args.floor:
            failed.append((term, rate, total))
    if failed:
        print(f"\nFAIL — {len(failed)} term(s) below the {args.floor:.0%} floor:")
        for term, rate, total in failed:
            print(f"  {term}: {rate:.1%} of {total} occurrences")
        for term, english, ref, sent in misses[:15]:
            print(f"    {term} -> expected {english!r}: {ref}: {sent}")
        return 1
    print("\nPASS — every governed term holds its rendering.")
    return 0


def self_test():
    """Prove every check still fires, on a synthetic table and nodes."""
    ok = True
    row = {"greek": "ῥητορική", "stem": "ρητορικ", "english": "rhetoric",
           "root": "rhetoric", "conversations": "*", "note": "",
           "alias_ok": False}
    bad = [row, dict(row, greek="πειθώ", stem="πειθ", alias_ok=False)]
    if not check_table(bad):
        print("  SELF-TEST BROKEN: a duplicate rendering was not caught")
        ok = False
    else:
        print("  duplicate rendering -> caught [ok]")

    def node(*sentences):
        return {"source_ref": "002", "path": "gorgias.x", "content_blocks": [
            {"block_type": "speaker", "text": "x", "sentences": [{"text": "x"}]},
            {"block_type": "paragraph", "text": " ".join(sentences),
             "sentences": [{"text": s} for s in sentences]}]}

    greek = [node("περὶ ῥητορικῆς λέγομεν.")]
    pairs, _ = sentence_pairs(greek, [node("We speak about persuasion.")])
    hit, total = check_consistency([row], pairs)[0]["ῥητορική"]
    if (hit, total) == (0, 1):
        print("  wrong rendering of ῥητορική -> caught [ok]")
    else:
        print(f"  SELF-TEST BROKEN: expected 0/1, got {hit}/{total}")
        ok = False

    either = dict(row, root="correct|restrain")
    for english, want in (("We correct them.", 1), ("We restrain them.", 1),
                          ("We indulge them.", 0)):
        pairs, _ = sentence_pairs(greek, [node(english)])
        hit, total = check_consistency([either], pairs)[0]["ῥητορική"]
        if (hit, total) == (want, 1):
            print(f"  alternative roots, {english!r} -> {hit}/{total} [ok]")
        else:
            print(f"  SELF-TEST BROKEN: {english!r} expected {want}/1, "
                  f"got {hit}/{total}")
            ok = False

    with tempfile.TemporaryDirectory() as tmp:
        table = Path(tmp) / "TERMINOLOGY.md"
        table.write_text(
            "| κόλασις | κολα | correction | correct\\|restrain | * | x |\n",
            encoding="utf-8")
        root = load_table(table)[0]["root"]
    if root == "correct|restrain":
        print("  escaped pipe in a root cell -> alternatives [ok]")
    else:
        print(f"  SELF-TEST BROKEN: escaped pipe read as {root!r}")
        ok = False

    if sentence_pairs(greek, [node("We speak.", "About rhetoric.")])[1]:
        print("  unequal sentence counts -> caught [ok]")
    else:
        print("  SELF-TEST BROKEN: unequal sentence counts were not caught")
        ok = False
    print("self-test passed" if ok else "SELF-TEST BROKEN")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
