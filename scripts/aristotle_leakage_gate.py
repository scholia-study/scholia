#!/usr/bin/env python3
"""Per-sentence leakage gate for the English of a work of Aristotle.

    python3 scripts/aristotle_leakage_gate.py <corpus>

The rule and the measuring are those of `plato_staged_leakage_gate.py`: every
sentence is scored against independent published translations held in
`assets/<corpus>/control/` (never shipped), and one sentence that shares too long
a run of words with any of them fails the run. Its output quotes the shared
words, so a translating agent must never see it.

The controls are keyed by book and chapter ("3.5"). A sentence is scored against
its own chapter and the one on either side.

One long run is not the only sign. Wording half remembered from one version shows as
many middling runs against that version, each under the limit. So the share of our
words that stand in a run of `DENSITY_RUN` or more is also taken against each
control, and may be at most `DENSITY_FACTOR` times the highest share any other
control has against it, over the same chapters.

`--calibrate` scores the controls against one another, which is where the
thresholds come from.
"""

import argparse
import os
import re
import sys
from pathlib import Path

from plato_staged_leakage_gate import (
    CONTROL_SPLIT_RE, load_controls, longest_shared_run, ngrams, shared_span, words)
from plato_staged_structs import parse_edition, text_blocks

MAX_N = 40
DENSITY_RUN = 10
DENSITY_FACTOR = 1.5


def order_of(key):
    return tuple(int(n) for n in key.split("."))


def index_controls(controls):
    """{control: {chapter: {n: n-grams}}}, each chapter with its neighbours."""
    index = {}
    for name, data in controls.items():
        keys = sorted(data, key=order_of)
        index[name] = {}
        for i, key in enumerate(keys):
            toks = words(" ".join(data[k] for k in keys[max(0, i - 1) : i + 2]))
            index[name][key] = {n: ngrams(toks, n) for n in range(3, MAX_N + 1)}
    return index


def chapters(nodes):
    """(chapter key, node) for each node that carries text."""
    book = 0
    for node in nodes:
        if node["depth"] == 0:
            book += 1
        elif number := re.match(r"(\d+)\. ", node["label"]):
            yield f"{book}.{number[1]}", node


def worst_match(text, key, index, skip=None):
    toks = words(text)
    best = (0, None, "")
    if len(toks) < 6:
        return best
    for name, by_chapter in index.items():
        if name == skip or key not in by_chapter:
            continue
        run = longest_shared_run(toks, by_chapter[key], min(MAX_N, len(toks)))
        if run > best[0]:
            best = (run, name, shared_span(toks, by_chapter[key], run))
    return best


def scan(nodes, index):
    for key, node in chapters(nodes):
        for block in text_blocks(node):
            for sentence in block["sentences"]:
                kind = "verse" if sentence.get("segment") else "prose"
                run, name, span = worst_match(sentence["text"], key, index)
                yield key, kind, run, name, span


def density(texts, by_chapter):
    """Percent of the words of `texts` that stand in a run shared with one control."""
    total = shared = 0
    for key, text in texts:
        toks = words(text)
        total += len(toks)
        grams = by_chapter[key][DENSITY_RUN]
        hit = set()
        for i in range(len(toks) - DENSITY_RUN + 1):
            if not grams.isdisjoint(ngrams(toks[i : i + DENSITY_RUN], DENSITY_RUN)):
                hit.update(range(i, i + DENSITY_RUN))
        shared += len(hit)
    return 100 * shared / total


def dense_controls(nodes, controls, index):
    ours = [(key, sentence["text"]) for key, node in chapters(nodes)
            for block in text_blocks(node) for sentence in block["sentences"]]
    keys = sorted({key for key, _ in ours}, key=order_of)
    print(f"\npercent of words in a shared run of {DENSITY_RUN} or more:")
    dense = []
    for name in controls:
        share = density(ours, index[name])
        limit = DENSITY_FACTOR * max(
            density([(k, data[k]) for k in keys], index[name])
            for other, data in controls.items() if other != name)
        print(f"  vs {name:<10} ours {share:5.2f}   limit {limit:5.2f}")
        if share > limit:
            dense.append(name)
    return dense


def calibrate(controls, index):
    pooled = []
    for name, data in controls.items():
        runs = sorted(
            worst_match(s, key, index, skip=name)[0]
            for key, text in data.items()
            for s in CONTROL_SPLIT_RE.split(text)
            if len(words(s)) >= 6)
        pooled += runs
        print_runs(name, runs)
    print_runs("all", sorted(pooled))


def print_runs(name, runs):
    at = lambda p: runs[min(len(runs) - 1, int(len(runs) * p))]
    print(f"  {name:<10} n={len(runs):>5}  median={at(.5):>2}  p95={at(.95):>2}  "
          f"p99={at(.99):>2}  p99.9={at(.999):>2}  max={runs[-1]:>2}")


def self_test(controls, index, threshold):
    """A passage lifted from a control must fail, an independent one must pass."""
    name = next(iter(controls))
    key = min(controls[name], key=order_of)
    leaked = " ".join(controls[name][key].split()[:60])
    clean = ("Tell me plainly whether you think the man worth hearing, because for my "
             "part I would rather walk on toward the harbour than sit through this.")
    ok = (worst_match(leaked, key, index)[0] >= threshold
          and worst_match(clean, key, index)[0] < threshold)
    print("self-test passed" if ok else "SELF-TEST BROKEN")
    return 0 if ok else 1


def main():
    ap = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("corpus", help="e.g. aristotle1")
    ap.add_argument("--threshold", type=int, default=20)
    ap.add_argument("--verse-threshold", type=int, default=31)
    ap.add_argument("--review", type=int, default=13,
                    help="report, without failing, from this length")
    ap.add_argument("--calibrate", action="store_true")
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    os.chdir(Path(__file__).resolve().parent.parent)
    base = Path("assets") / args.corpus
    controls = load_controls(base / "control")
    index = index_controls(controls)
    print(f"controls: {', '.join(controls)}")
    if args.calibrate:
        calibrate(controls, index)
        return 0
    if args.self_test:
        return self_test(controls, index, args.threshold)

    nodes = parse_edition(args.corpus, translation=True)
    scored = list(scan(nodes, index))
    unplaced = {k for k, _ in chapters(nodes)} - set.intersection(*map(set, controls.values()))
    if unplaced:
        sys.exit(f"FAIL — a control has no text for {', '.join(sorted(unplaced, key=order_of))}")
    limit = {"verse": args.verse_threshold, "prose": args.threshold}
    failures = [f for f in scored if f[2] >= limit[f[1]]]
    review = [f for f in scored if args.review <= f[2] < limit[f[1]]]
    print_runs("ours", sorted(f[2] for f in scored if f[2]))
    for title, found in (("review", review), ("FAIL", failures)):
        if found:
            print(f"\n{title} — {len(found)} sentence(s):")
        for key, kind, run, name, span in sorted(found, key=lambda f: -f[2]):
            print(f"  {run:>3} {kind} {key} vs {name}: {span}")
    dense = dense_controls(nodes, controls, index)
    if dense:
        print(f"FAIL — too much of the wording is shared with {', '.join(dense)}")
    if failures or dense:
        return 1
    print(f"PASS — no sentence of {len(scored)} shares {args.threshold} words in a row "
          f"(verse {args.verse_threshold}).")
    return 0


if __name__ == "__main__":
    sys.exit(main())
