#!/usr/bin/env python3
"""Sentence alignment of Kant's first edition (kant0, A) with kant1 (B).

    align.py run            align A with B, write alignment.tsv and summary.tsv
    align.py derive-spelling  derive the spelling-pair tables (A 1781 form -> modern form)
    align.py suspects       probable OCR misreadings left in kant1's modernised layer
    align.py check-layers   verify that kant1's three layers correspond 1:1
    align.py fetch FILE BLOCK SENT   the three kant1 layers at one position

Sentences are split exactly as the ingest pipeline splits them (sentsplit.py).
B is kant1's md_modernized: "same" means A's words, once the approved spelling
pairs are applied, are exactly the words of one B sentence (capitalisation
may differ and is flagged `case`). near (same sentence, words or division differ), new
(no counterpart in B).
"""

import argparse
import bisect
import csv
import difflib
from types import SimpleNamespace
import math
import re
import sys
import unicodedata
from collections import ChainMap, Counter, defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from corpus import read_dir  # noqa: E402

REPO = HERE.parents[2]
KANT1 = REPO / "assets" / "kant1" / "curated"
KANT0 = REPO / "assets" / "kant0" / "curated"

WORD_RE = re.compile(r"(?:[^\W_]|[\u0300-\u036f])+")
COMBINING_E = {"a": "ä", "o": "ö", "u": "ü", "A": "Ä", "O": "Ö", "U": "Ü"}

NEAR_THRESHOLD = 0.4
WEAK_BELOW = 0.6
CANDIDATES = 10
POSTING_CAP = 120
MAX_SPAN = 3
NEIGHBOURS = 3


def strict_word(token):
    token = re.sub("([aouAOU])\u0364", lambda m: COMBINING_E[m.group(1)], token)
    return unicodedata.normalize("NFC", token).replace("ſ", "s")


def loose_word(token):
    w = strict_word(token).lower()
    for old, new in (("ß", "ss"), ("ä", "e"), ("ö", "o"), ("ü", "u"), ("th", "t"),
                     ("ph", "f"), ("y", "i"), ("j", "i"), ("ck", "k")):
        w = w.replace(old, new)
    w = re.sub(r"c(?!h)", "k", w)
    w = w.replace("h", "")
    return re.sub(r"(.)\1+", r"\1", w)


def tokenize(sent):
    """(strict token, style bitmask) for each word of a sentence."""
    out = []
    text = sent.text
    keep = [i for i, c in enumerate(text) if c not in "[]"]
    clean = "".join(text[i] for i in keep)
    for m in WORD_RE.finditer(clean):
        at = keep[m.start()]
        style = sent.style[at] if at < len(sent.style) else 0
        out.append((strict_word(m.group()), style))
    return out


class Item:
    def __init__(self, sent):
        self.sent = sent
        self.tokens = tokenize(sent)
        self.words = [t for t, _ in self.tokens]
        self.loose = [loose_word(w) for w in self.words]
        self.count = len(self.words)


def _rows(path):
    if path and Path(path).exists():
        for line in Path(path).read_text(encoding="utf-8").splitlines():
            if line and not line.startswith("#") and not line.startswith("a_form"):
                yield line.split("\t")


def load_pairs(path):
    """Approved single-word pairs, lower case: A form to modern form."""
    return {cols[0]: cols[1] for cols in _rows(path) if len(cols) >= 2}


def load_phrases(path):
    """Approved multi-word pairs: tuple of A words to tuple of modern words."""
    return {tuple(c[0].split()): tuple(c[1].split()) for c in _rows(path) if len(c) >= 2}


def load_either(path):
    """A form to the set of modern forms that are both the same word."""
    out = defaultdict(set)
    for cols in _rows(path):
        if len(cols) >= 2:
            out[cols[0]].add(cols[1])
    return dict(out)


def load_spacing(path):
    """Joined forms of words kant1 writes both apart and together."""
    return frozenset(cols[1] for cols in _rows(path) if len(cols) >= 2)


def load_typos(path=None):
    """{typo: (intended, file prefix)} for misspellings in kant1's modernised text."""
    rows = _rows(path or HERE / "kant1_typos.tsv")
    return {c[0].lower(): (c[1].lower(), c[2] if len(c) > 2 else "*") for c in rows if len(c) >= 2 and c[0] != "typo"}


def fix_typos(tokens, typos, file):
    out, hit = [], False
    for word, style in tokens:
        fix = typos.get(word.lower())
        if fix and (fix[1] == "*" or file.startswith(fix[1])):
            word = fix[0].capitalize() if word[:1].isupper() else fix[0]
            hit = True
        out.append((word, style))
    return out, hit


def sequence_ratio(a, b):
    if not a or not b:
        return 0.0
    return difflib.SequenceMatcher(None, a, b, autojunk=False).ratio()


def lis_indices(seq):
    """Indices of a longest strictly increasing subsequence of seq."""
    tails, tail_idx, prev = [], [], [-1] * len(seq)
    for i, v in enumerate(seq):
        k = bisect.bisect_left(tails, v)
        if k == len(tails):
            tails.append(v)
            tail_idx.append(i)
        else:
            tails[k] = v
            tail_idx[k] = i
        prev[i] = tail_idx[k - 1] if k else -1
    out, i = [], tail_idx[-1] if tail_idx else -1
    while i != -1:
        out.append(i)
        i = prev[i]
    return out[::-1]


class Group:
    __slots__ = ("a", "b", "score", "moved")

    def __init__(self, a, b, score):
        self.a, self.b, self.score, self.moved = a, b, score, False


def align_stream(A, B, threshold=NEAR_THRESHOLD):
    """Pair two lists of Items in document order; returns a list of Groups."""
    if not A or not B:
        return []
    df = Counter()
    for it in A + B:
        df.update(set(it.loose))
    n_docs = len(A) + len(B)
    idf = {w: math.log(n_docs / (1 + c)) + 0.01 for w, c in df.items()}
    bags_a = [Counter(it.loose) for it in A]
    bags_b = [Counter(it.loose) for it in B]
    postings = defaultdict(list)
    for j, bag in enumerate(bags_b):
        for w, c in bag.items():
            postings[w].append((j, c))
    norm_a = [math.sqrt(sum((c * idf[w]) ** 2 for w, c in bag.items())) or 1 for bag in bags_a]
    norm_b = [math.sqrt(sum((c * idf[w]) ** 2 for w, c in bag.items())) or 1 for bag in bags_b]

    candidates = []
    for i, bag in enumerate(bags_a):
        acc = defaultdict(float)
        for w, c in bag.items():
            plist = postings.get(w, ())
            if len(plist) > POSTING_CAP:
                continue
            for j, cj in plist:
                acc[j] += c * cj * idf[w] ** 2
        ranked = sorted(acc.items(), key=lambda kv: -kv[1] / (norm_a[i] * norm_b[kv[0]]))
        candidates.append([j for j, _ in ranked[:CANDIDATES]])

    cache = {}

    def ratio(a_span, b_span):
        key = (a_span, b_span)
        if key not in cache:
            wa = [w for i in a_span for w in A[i].loose]
            wb = [w for j in b_span for w in B[j].loose]
            cache[key] = sequence_ratio(wa, wb)
        return cache[key]

    singles = {}
    for i, cands in enumerate(candidates):
        for j in cands:
            singles[(i, j)] = ratio((i,), (j,))

    exp = _expected_positions(len(A), len(B), singles)
    same_words = defaultdict(list)
    for j, it in enumerate(B):
        same_words[tuple(it.loose)].append(j)
    for i, it in enumerate(A):
        near_exp = int(round(exp[i]))
        extra = set(range(max(0, near_exp - NEIGHBOURS), min(len(B), near_exp + NEIGHBOURS + 1)))
        twins = sorted(same_words.get(tuple(it.loose), ()), key=lambda j: abs(j - exp[i]))
        extra.update(twins[:NEIGHBOURS])
        for j in extra:
            if (i, j) not in singles:
                singles[(i, j)] = ratio((i,), (j,))

    groups = set()
    for (i, j), s in singles.items():
        groups.add(((i,), (j,)))
        if s >= 0.9:
            continue
        for lo in range(max(0, j - MAX_SPAN + 1), j + 1):
            for hi in range(j, min(len(B), lo + MAX_SPAN)):
                if hi > lo:
                    groups.add(((i,), tuple(range(lo, hi + 1))))
        for lo in range(max(0, i - MAX_SPAN + 1), i + 1):
            for hi in range(i, min(len(A), lo + MAX_SPAN)):
                if hi > lo:
                    groups.add((tuple(range(lo, hi + 1)), (j,)))

    scored = []
    for a_span, b_span in groups:
        r = ratio(a_span, b_span)
        extra = len(a_span) + len(b_span) - 2
        drift = abs(b_span[0] - exp[a_span[0]])
        scored.append((r - 0.03 * extra - min(0.1, 0.0003 * drift), r, a_span, b_span))
    scored.sort(key=lambda t: -t[0])

    used_a, used_b, chosen = set(), set(), []
    for _, r, a_span, b_span in scored:
        if r < threshold:
            break
        if used_a.intersection(a_span) or used_b.intersection(b_span):
            continue
        used_a.update(a_span)
        used_b.update(b_span)
        chosen.append(Group(a_span, b_span, r))
    chosen.sort(key=lambda g: g.a[0])
    keep = set(lis_indices([g.b[0] for g in chosen]))
    for k, g in enumerate(chosen):
        g.moved = k not in keep
    return chosen


def _expected_positions(n_a, n_b, singles):
    """Interpolated B index for each A index from unambiguous strong matches."""
    best = {}
    for (i, j), s in singles.items():
        if s >= 0.9:
            best.setdefault(i, []).append((s, j))
    anchors = []
    for i, lst in best.items():
        if len(lst) == 1:
            anchors.append((i, lst[0][1]))
    anchors.sort()
    keep = lis_indices([j for _, j in anchors])
    anchors = [anchors[k] for k in keep]
    if not anchors:
        return [i * n_b / max(1, n_a) for i in range(n_a)]
    xs = [a for a, _ in anchors]
    out = []
    for i in range(n_a):
        k = bisect.bisect_left(xs, i)
        if k == 0:
            out.append(anchors[0][1])
        elif k == len(xs):
            out.append(anchors[-1][1])
        else:
            (x0, y0), (x1, y1) = anchors[k - 1], anchors[k]
            out.append(y0 + (y1 - y0) * (i - x0) / max(1, x1 - x0))
    return out


PUNCT_NORMAL = str.maketrans({c: '"' for c in "„“”«»‟‚‘’'"} | {"–": "-", "—": "-", "⸗": "-", "=": "-"})


def punctuation(text):
    marks = [c for c in text.translate(PUNCT_NORMAL) if not c.isalnum() and not c.isspace() and c not in ",_"]
    return "".join(marks)


class Mapped:
    __slots__ = ("word", "style", "start", "end", "orig")

    def __init__(self, word, style, start, end, orig):
        self.word, self.style, self.start, self.end, self.orig = word, style, start, end, orig


def map_words(tokens, pairs, phrases, spacing=frozenset()):
    """Lower-cased words with approved phrase, spacing and word pairs applied."""
    words = [t.lower() for t, _ in tokens]
    out, i = [], 0
    while i < len(tokens):
        for n in (3, 2, 1):
            if i + n > len(tokens):
                continue
            if n > 1 and "".join(words[i:i + n]) in spacing:
                target = ("".join(words[i:i + n]),)
            else:
                target = phrases.get(tuple(words[i:i + n]))
            if target:
                style = 0
                for _, st in tokens[i:i + n]:
                    style |= st
                out.extend(Mapped(w, style, i, i + n, tokens[i][0]) for w in target)
                i += n
                break
        else:
            out.append(Mapped(pairs.get(words[i], words[i]), tokens[i][1], i, i + 1, tokens[i][0]))
            i += 1
    return out


def fold_w(word):
    """Spelling variation that does not make two printed words different."""
    w = strict_word(word).lower().replace("ꝛc", "etc")
    for old, new in (("ä", "ae"), ("ö", "oe"), ("ü", "ue"), ("th", "t"), ("y", "i"), ("j", "i")):
        w = w.replace(old, new)
    return re.sub(r"c(?!h)", "k", w).replace("tz", "z")


OCR_SWAPS = (("ß", "tz"), ("s", "f"), ("f", "s"), ("r", "x"), ("x", "r"), ("b", "v"), ("v", "b"))


def ocr_candidates(word):
    w = strict_word(word).lower()
    for old, new in OCR_SWAPS:
        at = w.find(old)
        while at != -1:
            yield w[:at] + new + w[at + len(old):]
            at = w.find(old, at + 1)


class Witness:
    """kant1's printed text (md_reviewed) as a word-level witness for what A printed."""

    def __init__(self, printed, vocab_modern, use_witness=True, use_usage=True):
        self.printed = printed
        self.vocab = frozenset(fold_w(w) for w in vocab_modern)
        self.use_witness, self.use_usage = use_witness, use_usage

    def equal(self, a_words, b_words):
        a_str = "".join(a_words)
        if fold_w(a_str) == fold_w("".join(b_words)):
            return len(a_words) == len(b_words) or fold_w(a_str) not in {fold_w(w) for w in SPACING_EXCEPTIONS}
        if len(b_words) != 1 or fold_w(b_words[0]) in self.vocab:
            return False
        want = fold_w(a_str)
        return any(fold_w(c) == want and fold_w(c) in self.vocab for c in ocr_candidates(b_words[0]))


def printed_spans(mod_words, printed_words):
    """For each modern token the printed token range it stands for (None if unknown)."""
    sm = difflib.SequenceMatcher(None, [loose_word(w) for w in mod_words],
                                 [loose_word(w) for w in printed_words], autojunk=False)
    spans = [None] * len(mod_words)
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == "equal" or (tag == "replace" and i2 - i1 == j2 - j1):
            for k in range(i2 - i1):
                spans[i1 + k] = (j1 + k, j1 + k + 1)
        elif tag == "replace":
            for i in range(i1, i2):
                spans[i] = (j1, j2)
    return spans


USAGE = {"vor": "für", "denn": "dann"}


def judge_ops(ops, a_tokens, b_tokens, mapped_a, mapped_b, p_tokens, wit):
    """Split the differing ops into unresolved ones and the ones B's printed text settles."""
    spans = printed_spans([t for t, _ in b_tokens], [t for t, _ in p_tokens]) if p_tokens else []
    open_ops, witnessed, notes, resolved = [], False, [], []
    usage = False
    for op in ops:
        tag, a1, a2, b1, b2 = op
        if tag == "equal":
            continue
        if wit.use_usage and a2 - a1 == 1 and b2 - b1 == 1 and USAGE.get(mapped_a[a1].word) == mapped_b[b1].word:
            usage = True
            notes.append(f"usage {mapped_a[a1].word}>{mapped_b[b1].word}")
            resolved.append({"kind": "usage", "op": op, "printed": []})
            continue
        if wit.use_witness and p_tokens and a2 > a1 and b2 > b1:
            a_lo, a_hi = mapped_a[a1].start, mapped_a[a2 - 1].end
            b_lo, b_hi = mapped_b[b1].start, mapped_b[b2 - 1].end
            sp = [spans[k] for k in range(b_lo, b_hi)]
            if all(sp):
                lo, hi = min(x[0] for x in sp), max(x[1] for x in sp)
                a_words = [a_tokens[k][0] for k in range(a_lo, a_hi)]
                b_words = [p_tokens[k][0] for k in range(lo, hi)]
                if wit.equal(a_words, b_words):
                    witnessed = True
                    resolved.append({"kind": "witness", "op": op, "printed": b_words})
                    notes.append(" ".join(a_tokens[k][0] for k in range(a_lo, a_hi)) + " > " + " ".join(b_words)
                                 + " > " + " ".join(b_tokens[k][0] for k in range(b_lo, b_hi)))
                    continue
        open_ops.append(op)
    return open_ops, witnessed, usage, notes, resolved


def describe_diffs(a_tokens, b_tokens, mapped_a, mapped_b, ops):
    def text(tokens, mapped, lo, hi):
        return " ".join(t for t, _ in tokens[mapped[lo].start:mapped[hi - 1].end]) if hi > lo else "∅"

    return " | ".join(f"{text(a_tokens, mapped_a, a1, a2)}→{text(b_tokens, mapped_b, b1, b2)}"
                      for tag, a1, a2, b1, b2 in ops if tag != "equal")


def case_differs(orig, modern):
    return orig[:1].isupper() != modern[:1].isupper() or (len(orig) > 1 and orig.isupper() != modern.isupper())


def analyse(group, A, B, pairs, phrases=None, either=None, spacing=frozenset(), wit=None, typos=None):
    """Everything classify decides, plus the word-level material the draft assembler needs."""
    a_items = [A[i] for i in group.a]
    b_items = [B[j] for j in group.b]
    a_tokens = [t for it in a_items for t in it.tokens]
    b_tokens = [t for it in b_items for t in it.tokens]
    if either:
        b_words = {t.lower() for t, _ in b_tokens}
        chosen = {}
        for t, _ in a_tokens:
            options = either.get(t.lower())
            if options:
                present = sorted(options & b_words)
                if present:
                    chosen[t.lower()] = present[0]
        if chosen:
            pairs = ChainMap(chosen, pairs)
    typo_hit = False
    if typos:
        a_tokens, _ = fix_typos(a_tokens, typos, a_items[0].sent.file)
        b_tokens, typo_hit = fix_typos(b_tokens, typos, b_items[0].sent.file)
    mapped_a = map_words(a_tokens, pairs, phrases or {}, spacing)
    mapped_b = map_words(b_tokens, pairs, phrases or {}, spacing)
    ops = difflib.SequenceMatcher(None, [m.word for m in mapped_a], [m.word for m in mapped_b],
                                  autojunk=False).get_opcodes()
    one = len(a_items) == 1 and len(b_items) == 1
    witnessed = usage = False
    notes = []
    open_ops = [op for op in ops if op[0] != "equal"]
    resolved = []
    if wit is not None and one and open_ops:
        printed = wit.printed.get(b_items[0].sent.key)
        p_tokens = printed.tokens if printed else []
        open_ops, witnessed, usage, notes, resolved = judge_ops(ops, a_tokens, b_tokens, mapped_a, mapped_b, p_tokens, wit)
    cls = "same" if not open_ops and one else "near"
    flags = []
    if typo_hit:
        flags.append("kant1_typo")
    if witnessed:
        flags.append("witness")
    if usage:
        flags.append("usage")
    if cls == "near" and a_items[0].sent.kind == "heading":
        flags.append("heading")
    emphasis = case = False
    for tag, a1, a2, b1, b2 in ops:
        if tag == "equal" or (tag == "replace" and a2 - a1 == b2 - b1):
            for k in range(a2 - a1):
                if mapped_a[a1 + k].style != mapped_b[b1 + k].style:
                    emphasis = True
                if tag == "equal" and case_differs(mapped_a[a1 + k].orig, mapped_b[b1 + k].orig):
                    case = True
    if emphasis:
        flags.append("emphasis")
    if case:
        flags.append("case")
    if (a_items[0].sent.starts_block != b_items[0].sent.starts_block
            or a_items[-1].sent.ends_block != b_items[-1].sent.ends_block):
        flags.append("paragraph")
    pa = "".join(punctuation(it.sent.text) for it in a_items)
    pb = "".join(punctuation(it.sent.text) for it in b_items)
    if pa != pb:
        flags.append("punctuation")
    if any(getattr(it.sent, "misprint", False) for it in a_items):
        flags.append("misprint")
    if group.moved:
        flags.append("moved")
    if group.score < WEAK_BELOW:
        flags.append("weak")
    return SimpleNamespace(
        cls=cls, flags=flags, diffs=describe_diffs(a_tokens, b_tokens, mapped_a, mapped_b, open_ops),
        notes=" | ".join(notes), a_tokens=a_tokens, b_tokens=b_tokens, mapped_a=mapped_a,
        mapped_b=mapped_b, ops=ops, open_ops=open_ops, resolved=resolved, pairs=pairs)


def classify(*args, **kwargs):
    an = analyse(*args, **kwargs)
    return an.cls, an.flags, an.diffs, an.notes


def streams(sents):
    out = defaultdict(list)
    for s in sents:
        out[s.kind].append(Item(s))
    return out


def run_alignment(a_sents, b_sents, pairs, threshold=NEAR_THRESHOLD, phrases=None, either=None,
                  spacing=frozenset(), wit=None, typos=None):
    """Rows (dicts), one per A sentence."""
    a_streams, b_streams = streams(a_sents), streams(b_sents)
    rows = []
    for kind, A in a_streams.items():
        B = b_streams.get(kind, [])
        groups = align_stream(A, B, threshold)
        matched = set()
        for g in groups:
            cls, flags, diffs, notes = classify(g, A, B, pairs, phrases, either, spacing, wit, typos)
            b_items = [B[j].sent for j in g.b]
            for n, i in enumerate(g.a):
                s = A[i].sent
                rows.append(_row(s, kind, cls, b_items, g, flags, diffs if n == 0 else "(group)",
                                 notes if n == 0 else ""))
                matched.add(i)
        for i, it in enumerate(A):
            if i not in matched:
                rows.append(_row(it.sent, kind, "new", [], None, [], "", ""))
    order = {s.key: n for n, s in enumerate(a_sents)}
    rows.sort(key=lambda r: order[(r["a_file"], r["a_block"], int(r["a_sent"]))])
    return rows


def _row(s, kind, cls, b_items, group, flags, diffs, notes=""):
    first = b_items[0] if b_items else None
    return {
        "a_file": s.file, "a_block": s.block, "a_sent": s.index, "a_kind": kind,
        "a_page": s.page_aa, "a_words": len(tokenize(s)), "class": cls,
        "b_file": first.file if first else "", "b_block": first.block if first else "",
        "b_sent": first.index if first else "", "b_page": first.page_b if first else "",
        "b_more": ";".join(f"{b.file}:{b.block}:{b.index}" for b in b_items[1:]),
        "shape": f"{len(group.a)}:{len(group.b)}" if group else "",
        "similarity": f"{group.score:.3f}" if group else "",
        "flags": ",".join(flags), "diffs": diffs, "witness_words": notes,
    }


ROW_COLUMNS = ["a_file", "a_block", "a_sent", "a_kind", "a_page", "a_words", "class",
               "b_file", "b_block", "b_sent", "b_page", "b_more", "shape",
               "similarity", "flags", "diffs", "witness_words"]


def write_tsv(path, rows, columns):
    with open(path, "w", encoding="utf-8", newline="") as fh:
        w = csv.writer(fh, delimiter="\t", lineterminator="\n")
        w.writerow(columns)
        for r in rows:
            w.writerow([str(r.get(c, "")).replace("\t", " ").replace("\n", " ") for c in columns])


def summarize(rows):
    total = defaultdict(lambda: [0, 0])
    per_file = defaultdict(lambda: defaultdict(lambda: [0, 0]))
    for r in rows:
        for bucket in (total[r["class"]], per_file[r["a_file"]][r["class"]]):
            bucket[0] += 1
            bucket[1] += int(r["a_words"])
    return total, per_file


def summary_rows(rows):
    total, per_file = summarize(rows)
    out = []
    for cls in ("same", "near", "new"):
        out.append({"section": "TOTAL", "class": cls, "sentences": total[cls][0], "words": total[cls][1]})
    for f in sorted(per_file):
        for cls in ("same", "near", "new"):
            out.append({"section": f, "class": cls, "sentences": per_file[f][cls][0], "words": per_file[f][cls][1]})
    return out


def print_summary(rows):
    total, per_file = summarize(rows)
    n = sum(v[0] for v in total.values())
    w = sum(v[1] for v in total.values())
    print(f"{'section':<60} {'same':>11} {'near':>11} {'new':>11}   sentences/words")
    for name, d in [("TOTAL", total)] + [(f, per_file[f]) for f in sorted(per_file)]:
        cells = " ".join(f"{d[c][0]:>5}/{d[c][1]:>5}" for c in ("same", "near", "new"))
        print(f"{name[:60]:<60} {cells}")
    print(f"A sentences {n}, words {w}")
    flag_counts = Counter(f for r in rows for f in r["flags"].split(",") if f)
    print("flags:", dict(flag_counts))


def read_layers(root):
    """The three kant1 layers, keyed by the reviewed layer's file names.

    The English files carry English names, so files are paired by their NNN_ prefix.
    """
    root = Path(root)
    layers = {}
    canonical = {}
    for name, sub, lang in (("reviewed", "md_reviewed", "de"),
                            ("modernized", "md_modernized", "de"),
                            ("english", "md_modernized_translated", "en")):
        sents, summ = read_dir(root / sub, lang)
        if name == "reviewed":
            canonical = {f.split("_", 1)[0]: f for f in summ}
        else:
            rename = {f: canonical.get(f.split("_", 1)[0], f) for f in summ}
            for s in sents:
                s.file = rename[s.file]
            summ = {rename[f]: v for f, v in summ.items()}
        layers[name] = ({s.key: s for s in sents}, summ)
    return layers


def check_layers(layers):
    """Mismatches between the layers: (file, block, counts per layer)."""
    names = list(layers)
    problems = []
    files = sorted(set().union(*[set(layers[n][1]) for n in names]))
    for f in files:
        per = {n: layers[n][1].get(f) for n in names}
        if any(v is None for v in per.values()):
            problems.append((f, "-", {n: (None if v is None else len(v)) for n, v in per.items()}))
            continue
        blocks = {n: {b: (kind, cnt) for b, kind, cnt in per[n]} for n in names}
        labels = sorted(set().union(*[set(b) for b in blocks.values()]), key=_block_sort)
        for label in labels:
            counts = {n: blocks[n].get(label, (None, None)) for n in names}
            if len({c[1] for c in counts.values()}) > 1 or len({c[0] for c in counts.values()}) > 1:
                problems.append((f, label, counts))
    return problems


def _block_sort(label):
    return (1, int(label[1:])) if label.startswith("f") else (0, int(label))


def cmd_check_layers(args):
    layers = read_layers(args.b_root)
    for name, (sents, _) in layers.items():
        print(f"{name}: {len(sents)} sentences")
    problems = check_layers(layers)
    print(f"{len(problems)} block(s) where the layers differ")
    for f, label, counts in problems:
        print(f"  {f} block {label}: {counts}")
    return 1 if problems else 0


def cmd_fetch(args):
    layers = read_layers(args.b_root)
    key = (args.file, args.block, args.sent)
    for name, (sents, _) in layers.items():
        s = sents.get(key)
        print(f"{name}: {s.text if s else '(none at this position)'}")


def _context_score(sent_words, at, context_words, ctx_at):
    score = 0
    for step in (-2, -1, 1, 2):
        i, j = at + step, ctx_at + step
        if 0 <= i < len(sent_words) and 0 <= j < len(context_words) and sent_words[i] == context_words[j]:
            score += 1
    return score


def correction_rows(doubts_path=None, errata_path=None):
    """(page, sic, corr, context) of known misprints; source_doubts wins over errata."""
    doubts_path = doubts_path or KANT0 / "source_doubts.tsv"
    errata_path = errata_path or KANT0 / "errata.tsv"
    rows, seen = [], set()
    for line in Path(doubts_path).read_text(encoding="utf-8").splitlines()[1:]:
        c = line.split("\t")
        if len(c) >= 5 and c[4] == "misprint":
            rows.append((c[0], c[1], c[2], c[3]))
            seen.add((c[0], strict_word(c[1])))
    for line in Path(errata_path).read_text(encoding="utf-8").splitlines()[1:]:
        c = line.split("\t")
        if len(c) >= 5 and (c[1], strict_word(c[2])) not in seen:
            rows.append((c[1], c[2], c[3], c[4]))
            seen.add((c[1], strict_word(c[2])))
    return rows


def apply_misprints(sents, rows):
    """Replace known printing errors in A by their corrections and mark the sentences.

    Returns the rows that matched no sentence on their page."""
    by_page = defaultdict(list)
    for n, s in enumerate(sents):
        by_page[s.page_aa].append(n)
    unmatched = []
    for page, sic, corr, context in rows:
        sic, corr = (re.sub(r"-? ", "", x) for x in (sic, corr))
        key = page[1:] if page.startswith("A") else page
        idx = by_page.get(key, [])
        if not idx:
            unmatched.append((page, sic, "no sentences on this page"))
            continue
        candidates = ([idx[0] - 1] if idx[0] > 0 else []) + idx + [idx[-1] + 1]
        ctx_words = [strict_word(m.group()).lower() for m in WORD_RE.finditer(context)]
        target = strict_word(sic).lower()
        ctx_hits = [i for i, w in enumerate(ctx_words) if w == target] or [None]
        best = None
        wide = sorted({n for p in range(int(key) - 6, int(key) + 7) for n in by_page.get(str(p), [])}) if key.isdigit() else []
        for n in candidates + [w for w in wide if w not in candidates]:
            words = [(strict_word(m.group()).lower(), m) for m in WORD_RE.finditer(sents[n].text)]
            lows = [w for w, _ in words]
            for at, (w, m) in enumerate(words):
                if w != target:
                    continue
                score = max((_context_score(lows, at, ctx_words, h) for h in ctx_hits if h is not None), default=0)
                if best is None or score > best[0]:
                    best = (score, n, m)
        if best is None:
            hits = [(n, m) for n, t in enumerate(sents) for m in WORD_RE.finditer(t.text)
                    if strict_word(m.group()).lower() == target]
            if len(hits) != 1:
                unmatched.append((page, sic, f"{len(hits)} occurrences in the whole text"))
                continue
            best = (0, *hits[0])
        _, n, m = best
        t = sents[n].text
        sents[n].text = t[:m.start()] + corr + t[m.end():]
        if len(corr) != m.end() - m.start() and sents[n].style:
            sents[n].style = sents[n].style[:m.start()] + [sents[n].style[min(m.start(), len(sents[n].style) - 1)]] * len(corr) + sents[n].style[m.end():]
        sents[n].misprint = True
    return unmatched


def load_sents(a_dir, b_dir):
    a, _ = read_dir(a_dir, "de")
    if Path(a_dir).resolve() == (KANT0 / "md_reviewed").resolve():
        unmatched = apply_misprints(a, correction_rows())
        for u in unmatched:
            print("misprint not applied:", u, file=sys.stderr)
    b, _ = read_dir(b_dir, "de")
    return a, b


def make_witness(b_sents, printed_dir, use_witness=True, use_usage=True):
    printed, _ = read_dir(printed_dir, "de")
    vocab = {w for s in b_sents for w in Item(s).words}
    return Witness({s.key: Item(s) for s in printed}, vocab, use_witness, use_usage)


def cmd_run(args):
    a, b = load_sents(args.a, args.b)
    pairs = load_pairs(args.pairs)
    phrases = load_phrases(args.phrases)
    wit = make_witness(b, args.printed, not args.no_witness, not args.no_usage)
    rows = run_alignment(a, b, pairs, args.threshold, phrases, load_either(args.either),
                         load_spacing(args.spacing), wit, load_typos())
    if args.with_layers:
        layers = read_layers(args.b_root)
        for r in rows:
            refs = []
            if r["b_file"]:
                refs.append((r["b_file"], r["b_block"], int(r["b_sent"])))
                refs += [(x.split(":")[0], x.split(":")[1], int(x.split(":")[2])) for x in r["b_more"].split(";") if x]
            for col, name in (("b_modernized", "modernized"), ("b_english", "english")):
                parts = [layers[name][0][k].text for k in refs if k in layers[name][0]]
                r[col] = " ".join(parts)
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    cols = ROW_COLUMNS + (["b_modernized", "b_english"] if args.with_layers else [])
    write_tsv(out / "alignment.tsv", rows, cols)
    write_tsv(out / "summary.tsv", summary_rows(rows), ["section", "class", "sentences", "words"])
    print_summary(rows)
    return 0


KNOWN_REJECTED = [
    ("dem", "den", "case/number: dative singular vs accusative"),
    ("den", "dem", "case/number: accusative vs dative"),
    ("ihm", "ihn", "case: dative vs accusative"),
    ("ihn", "ihm", "case: accusative vs dative"),
    ("denn", "dann", "different words: conjunction vs adverb"),
    ("dann", "denn", "different words: adverb vs conjunction"),
    ("vor", "für", "different words: preposition"),
    ("für", "vor", "different words: preposition"),
    ("wenn", "wann", "different words: conditional vs interrogative"),
    ("wann", "wenn", "different words: interrogative vs conditional"),
    ("sei", "ist", "mood and person: subjunctive vs indicative"),
    ("ist", "sei", "mood and person: indicative vs subjunctive"),
    ("könnte", "konnte", "mood: subjunctive vs indicative"),
    ("konnte", "könnte", "mood: indicative vs subjunctive"),
    ("daß", "das", "different words: conjunction vs article/pronoun"),
    ("das", "daß", "different words: article/pronoun vs conjunction"),
    ("der", "die", "case/gender: article"),
    ("die", "der", "case/gender: article"),
    ("seine", "seinen", "case/number: inflectional ending"),
    ("der", "den", "case: inflected article"),
    ("wieder", "wider", "different words: again vs against"),
    ("wider", "wieder", "different words: against vs again"),
]
KNOWN_REJECTED_REASON = {(a, b): r for a, b, r in KNOWN_REJECTED}

SEED_APPROVED = {
    "sey": "sei", "bey": "bei", "iezt": "jetzt", "fodern": "fordern", "alsdenn": "alsdann",
    "zweener": "zweier", "kan": "kann", "wol": "wohl",
}

ATTESTED_IN_B = 3
DOMINANT = 0.85
COMMON_IN_A = 10
SHORT_WORD = 3


def orth_canon(word, drop_h=True):
    """Spelling-insensitive key: two forms with the same key differ only in 1781 vs modern letters."""
    w = strict_word(word).lower().replace("æ", "ae")
    w = re.sub(r"^(ae|oe|ue)", lambda m: {"ae": "ä", "oe": "ö", "ue": "ü"}[m.group()], w)
    w = re.sub(r"(?<=[aeiou])ü", "u", w)
    for old, new in (("ä", "e"), ("ß", "s"), ("th", "t"), ("y", "i"), ("j", "i"), ("tz", "z"),
                     ("ck", "k"), ("fod", "ford"), ("ier", "ir"), ("scept", "skept"), ("gieb", "gib"), ("elung", "lung")):
        w = w.replace(old, new)
    w = re.sub(r"c(?=[eiy])", "z", w)
    w = re.sub(r"c(?!h)", "k", w)
    if drop_h:
        w = re.sub(r"(?<=[aeiouäöü])h", "", w)
    w = re.sub(r"(.)\1+", r"\1", w)
    return re.sub(r"e(?=t$)|e(?=te[nrsm]?$)", "", w)


def levenshtein(a, b):
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]


def _ending_variant(x, y):
    return x != y and (x.startswith(y) or y.startswith(x))


def _sz(word):
    return "ß" if "ß" in word else "ss" if "ss" in word else ""


def _sz_clash(a, b, vocab_b):
    """ß and ss are one letter to the canon; refuse where kant1 has both words (Maße and Masse)."""
    kind = _sz(b)
    if not kind or _sz(a) == kind:
        return ""
    alt = b.replace("ß", "ss") if kind == "ß" else b.replace("ss", "ß")
    if vocab_b.get(alt, 0) >= ATTESTED_IN_B:
        return f"'{alt}' is another word in kant1 (x{vocab_b[alt]}): ß and ss must not be joined"
    return ""


def classify_pair(a, b, count, vocab_a, vocab_b, alternatives=(), suspects=()):
    """('approved'|'rejected'|'doubtful', reason) for an A form to modern form pair (lower case)."""
    if (a, b) in KNOWN_REJECTED_REASON:
        return "rejected", KNOWN_REJECTED_REASON[(a, b)]
    clash = _sz_clash(a, b, vocab_b)
    if clash:
        return "rejected", clash
    in_b = vocab_b.get(a, 0)
    if in_b >= ATTESTED_IN_B and orth_canon(a) == orth_canon(b) and vocab_b.get(b, 0) >= ATTESTED_IN_B:
        return "doubtful", (f"kant1 itself keeps '{a}' (x{in_b}) beside '{b}' (x{vocab_b.get(b, 0)}): "
                            "old spelling left over, or two words?")
    if in_b >= ATTESTED_IN_B:
        why = f"the A form is itself an ordinary word in kant1 (x{in_b}): the pair would change the word"
        if b in suspects:
            why += f"; the kant1 form '{b}' (x{vocab_b.get(b, 0)}) is probably a misreading"
        return "rejected", why
    if len(alternatives) > 1:
        top, top_count = max(alternatives, key=lambda t: t[1])
        top_key = orth_canon(top)
        siblings = {x for x, _ in alternatives if x != top and _ending_variant(orth_canon(x), top_key)}
        rivals = sum(c for x, c in alternatives if x != top and x not in siblings)
        if top_count >= DOMINANT * (top_count + rivals):
            if b != top:
                what = "inflection" if b in siblings else "form or word"
                return "rejected", f"minority mapping: the usual modern form of '{a}' is '{top}' (x{top_count}); this one changes the {what}"
        elif count >= 2:
            forms = sorted((x for x in alternatives if x[1] >= 2), key=lambda t: -t[1])
            return "doubtful", "one A form with several modern forms: " + ", ".join(f"{x} x{c}" for x, c in forms)
        else:
            return "rejected", "seen once beside other mappings of the same A form: probably misaligned"
    if SEED_APPROVED.get(a) == b:
        return "approved", "ruled"
    if orth_canon(a) == orth_canon(b):
        if min(len(a), len(b)) <= SHORT_WORD and orth_canon(a, False) != orth_canon(b, False):
            return "rejected", "short word: spelling rules are not safe here, may be another word"
        return "approved", "systematic respelling"
    ca, cb = orth_canon(a), orth_canon(b)
    if _ending_variant(ca, cb):
        return "rejected", "only the ending differs: inflection (number, case, person, tense)"
    if b in suspects:
        return "rejected", f"the kant1 form is probably a misreading (x{vocab_b.get(b, 0)})"
    if min(len(a), len(b)) >= 5 and levenshtein(orth_canon(a), orth_canon(b)) <= 1 and count >= 2:
        return "doubtful", "one letter differs after normalising: variant spelling, or another form or word?"
    return "rejected", "different word or form"


def _context(words, lo, hi, span=4):
    return " ".join(words[max(0, lo - span):lo]) + " [" + " ".join(words[lo:hi]) + "] " + " ".join(words[hi:hi + span])


def observe_pairs(a_sents, b_sents, min_similarity=0.85):
    """Single-word and multi-word replacements inside well-matched 1:1 sentence pairs.

    Only a replaced block between agreeing words counts, so a rewritten sentence adds nothing.
    """
    a_streams, b_streams = streams(a_sents), streams(b_sents)
    vocab_a, vocab_b = Counter(), Counter()
    b_text = []
    for it in sum(a_streams.values(), []):
        vocab_a.update(w.lower() for w in it.words)
    for it in sum(b_streams.values(), []):
        vocab_b.update(w.lower() for w in it.words)
        b_text.append(" " + " ".join(w.lower() for w in it.words) + " ")
    singles, phrases = Counter(), Counter()
    examples = {}
    for kind, A in a_streams.items():
        B = b_streams.get(kind, [])
        for g in align_stream(A, B):
            if len(g.a) != 1 or len(g.b) != 1 or g.score < min_similarity:
                continue
            aw = [w.lower() for w in A[g.a[0]].words]
            bw = [w.lower() for w in B[g.b[0]].words]
            for tag, a1, a2, b1, b2 in difflib.SequenceMatcher(None, aw, bw, autojunk=False).get_opcodes():
                if tag != "replace" or a2 - a1 > 3 or b2 - b1 > 3:
                    continue
                if a2 - a1 == b2 - b1:
                    if a2 - a1 > 1 and any(loose_word(aw[a1 + k]) != loose_word(bw[b1 + k]) for k in range(a2 - a1)):
                        continue
                    for k in range(a2 - a1):
                        pair = (aw[a1 + k], bw[b1 + k])
                        singles[pair] += 1
                        examples.setdefault(pair, (_context(aw, a1 + k, a1 + k + 1), _context(bw, b1 + k, b1 + k + 1)))
                elif (a2 - a1 == 1) != (b2 - b1 == 1) and (a2 - a1 == 1 or all(vocab_a[w] >= ATTESTED_IN_B for w in aw[a1:a2])):
                    pair = (" ".join(aw[a1:a2]), " ".join(bw[b1:b2]))
                    phrases[pair] += 1
                    examples.setdefault(pair, (_context(aw, a1, a2), _context(bw, b1, b2)))
    return singles, phrases, examples, vocab_a, vocab_b, " ".join(b_text)


PAIR_FILES = {"approved": "spelling_pairs.tsv", "rejected": "spelling_pairs_rejected.tsv",
              "doubtful": "spelling_pairs_doubtful.tsv", "multiword": "spelling_pairs_multiword.tsv",
              "either": "spelling_pairs_either.tsv", "spacing": "spelling_spacing.tsv"}
PAIR_HEADERS = {
    "approved": "# approved: A form (1781) -> modern form; the only word differences allowed inside a 'same' sentence\n",
    "rejected": "# rejected: never spelling (inflection, case, tense, meaning, different word, kant1 misreading)\n",
    "doubtful": "# doubtful: needs a ruling; add it to spelling_rulings.tsv\n",
    "multiword": "# approved multi-word spellings: A words -> modern words (the same word, written apart or together)\n",
    "either": "# one A form, several modern spellings of the same word: kant1's own form decides\n",
    "spacing": "# words kant1 writes both apart and together: apart or together is not a difference (second column is the joined form)\n",
}
SIMPLE_BUCKETS = ("approved", "multiword", "either", "spacing")
RULINGS_FILE = "spelling_rulings.tsv"
SPACING_EXCEPTIONS = {"sowohl", "sobald", "solange", "nachdem", "indem"}


def read_pair_file(path):
    return {(c[0], c[1]): c[2:] for c in _rows(path) if len(c) >= 2}


def _phrase_parts_ok(a, b, vocab_a, vocab_b):
    a_parts, b_parts = a.split() * (len(a.split()) > 1), b.split() * (len(b.split()) > 1)
    return not (any(vocab_a.get(p, 0) < COMMON_IN_A and vocab_b.get(p, 0) < ATTESTED_IN_B for p in a_parts)
                or any(vocab_b.get(p, 0) < ATTESTED_IN_B for p in b_parts))


def classify_phrase(a, b, count, b_text, vocab_a, vocab_b):
    """('spacing'|'approved'|'rejected'|'doubtful'|None, reason) for a multi-word spelling."""
    if count < 2 or not _phrase_parts_ok(a, b, vocab_a, vocab_b):
        return None, ""
    joined_a, joined_b = a.replace(" ", ""), b.replace(" ", "")
    ja, jb = orth_canon(joined_a), orth_canon(joined_b)
    if jb in {orth_canon(x) for x in SPACING_EXCEPTIONS}:
        return "rejected", "apart or together can change the meaning: the spacing must match B's printed text"
    if joined_a == joined_b:
        return "spacing", "same word written apart or together"
    in_b = b_text.count(f" {a} ")
    if in_b >= ATTESTED_IN_B:
        return "rejected", f"the A words are ordinary text in kant1 (x{in_b}): different words"
    if ja == jb:
        return "approved", "same word written apart or together, with a respelling"
    if not _ending_variant(ja, jb) and levenshtein(ja, jb) <= 2:
        return "doubtful", "multi-word difference close in letters: same word?"
    return None, ""


def _entry(bucket, count, reason, example):
    if bucket in SIMPLE_BUCKETS:
        return [str(count), example[0], example[1]]
    return [str(count), reason, example[0], example[1]]


def _move(tables, pair, bucket, reason):
    """Move a pair between tables, keeping count and contexts."""
    for name, t in tables.items():
        if pair in t:
            row = t.pop(pair)
            count = row[0]
            ctx = row[1:3] if name in SIMPLE_BUCKETS else row[2:4]
            break
    else:
        return False
    target = bucket
    if bucket == "approved" and (" " in pair[0] or " " in pair[1]):
        target = "multiword"
    tables[target][pair] = _entry(target, count, reason, ctx)
    return True


def apply_rulings(tables, directory):
    """Hand rulings (spelling_rulings.tsv): a_form, b_form, approve|reject|either, note."""
    ruled = set()
    for c in _rows(Path(directory) / RULINGS_FILE):
        if len(c) < 3:
            continue
        a, b, how = c[0], c[1], c[2]
        bucket = {"approve": "approved", "reject": "rejected", "either": "either"}[how]
        if _move(tables, (a, b), bucket, c[3] if len(c) > 3 else "ruled"):
            ruled.add((a, b))
    return ruled


def derive_tables(a_sents, b_sents, directory, min_similarity=0.85):
    """Merge newly observed pairs into the tables, keeping earlier rulings."""
    singles, phrases, examples, vocab_a, vocab_b, b_text = observe_pairs(a_sents, b_sents, min_similarity)
    tables = {bucket: read_pair_file(Path(directory) / name) for bucket, name in PAIR_FILES.items()}
    decided = {pair for bucket, t in tables.items() for pair in t}
    suspects = suspects_from_vocab(vocab_b)
    alternatives = defaultdict(list)
    for (a, b), c in singles.items():
        alternatives[a].append((b, c))
    for pair, c in singles.items():
        if pair in decided:
            continue
        bucket, reason = classify_pair(pair[0], pair[1], c, vocab_a, vocab_b, alternatives[pair[0]], suspects)
        tables[bucket][pair] = _entry(bucket, c, reason, examples[pair])
    for pair, c in phrases.items():
        bucket, reason = classify_phrase(pair[0], pair[1], c, b_text, vocab_a, vocab_b)
        if bucket and pair not in decided:
            if bucket == "spacing":
                tables["spacing"][(pair[0], pair[1].replace(" ", ""))] = _entry("spacing", c, reason, examples[pair])
            else:
                tables["multiword" if bucket == "approved" else bucket][pair] = _entry(bucket, c, reason, examples[pair])
    for a, b, reason in KNOWN_REJECTED:
        if (a, b) not in decided and (a, b) not in singles:
            tables["rejected"][(a, b)] = ["0", reason, "", ""]
    _demote_ambiguous(tables)
    apply_rulings(tables, directory)
    return tables


def _demote_ambiguous(tables):
    by_a = defaultdict(list)
    for (a, b) in tables["approved"]:
        by_a[a].append(b)
    for a, bs in by_a.items():
        if len(bs) > 1:
            for b in bs:
                row = tables["approved"].pop((a, b))
                tables["doubtful"][(a, b)] = [row[0], "one A form with several modern forms: " + ", ".join(bs), row[1], row[2]]


def write_tables(tables, directory):
    for bucket, name in PAIR_FILES.items():
        simple = bucket in SIMPLE_BUCKETS
        cols = ["a_form", "b_form", "count", "a_context", "b_context"] if simple else ["a_form", "b_form", "count", "reason", "a_context", "b_context"]
        rows = sorted(tables[bucket].items(), key=lambda kv: (-int(kv[1][0]), kv[0]))
        with open(Path(directory) / name, "w", encoding="utf-8", newline="") as fh:
            fh.write(PAIR_HEADERS[bucket] + "\t".join(cols) + "\n")
            for (a, b), rest in rows:
                fh.write("\t".join([a, b] + rest) + "\n")
        print(f"{name}: {len(rows)} pairs, {sum(int(r[0]) for _, r in rows)} occurrences")


def write_singletons(tables, path):
    """Approved pairs seen once: the reviewer reads every one with its context."""
    rows = sorted((pair, r) for bucket in ("approved", "multiword") for pair, r in tables[bucket].items() if r[0] == "1")
    Path(path).parent.mkdir(parents=True, exist_ok=True)
    with open(path, "w", encoding="utf-8", newline="") as fh:
        fh.write("a_form\tmodern_form\ta_context\tb_context\n")
        for (a, b), r in rows:
            fh.write("\t".join([a, b, r[1], r[2]]) + "\n")
    print(f"{path}: {len(rows)} approved pairs seen once")


def cmd_derive(args):
    a, b = load_sents(args.a, args.b)
    d = Path(args.out_dir)
    d.mkdir(parents=True, exist_ok=True)
    tables = derive_tables(a, b, d, args.min_similarity)
    write_tables(tables, d)
    write_singletons(tables, args.singletons)
    return 0


OCR_CONFUSIONS = (("f", "s"), ("r", "x"), ("ß", "tz"), ("j", "i"), ("ß", "ss"), ("rn", "m"), ("ii", "u"),
                  ("e", "c"), ("l", "t"), ("h", "b"), ("ſ", "f"))


def suspects_from_vocab(vocab):
    """Rare words one OCR confusion away from a common word: {word: (candidate, count, candidate count)}."""
    found = {}
    for w, c in vocab.items():
        if c > 2:
            continue
        for x, y in OCR_CONFUSIONS:
            for src, dst in ((x, y), (y, x)):
                for k in [i for i in range(len(w)) if w.startswith(src, i)][:4]:
                    cand = w[:k] + dst + w[k + len(src):]
                    if cand != w and vocab.get(cand, 0) >= 5:
                        found[w] = (cand, c, vocab[cand])
    return found


def find_suspects(b_dir):
    """(word, candidate, count, candidate count, [(file, line)]) for probable misreadings in kant1."""
    vocab, where = Counter(), defaultdict(list)
    for path in sorted(Path(b_dir).glob("*.md")):
        if path.name.startswith("000_toc"):
            continue
        for n, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            for m in WORD_RE.finditer(line):
                w = strict_word(m.group()).lower()
                vocab[w] += 1
                if len(where[w]) < 6:
                    where[w].append((path.name, n))
    return [(w, cand, c, cc, where[w]) for w, (cand, c, cc) in sorted(suspects_from_vocab(vocab).items())]


def cmd_suspects(args):
    for typo, (intended, prefix) in load_typos().items():
        print(f"{typo}\tkant1 typo, read as {intended} (file {prefix}), see kant1_typos.tsv")
    for w, cand, c, cc, loc in find_suspects(args.b):
        print(f"{w}\tx{c}\t(common: {cand} x{cc})\t" + " ".join(f"{f}:{n}" for f, n in loc))
    return 0


def main(argv=None):
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = p.add_subparsers(dest="cmd", required=True)

    def common(sp):
        sp.add_argument("--a", default=str(KANT0 / "md_reviewed"), help="A md_reviewed directory")
        sp.add_argument("--b", default=str(KANT1 / "md_modernized"), help="B md_modernized directory")
        sp.add_argument("--b-root", default=str(KANT1), help="kant1 curated root (three layers)")

    r = sub.add_parser("run")
    common(r)
    r.add_argument("--pairs", default=str(HERE / "spelling_pairs.tsv"))
    r.add_argument("--phrases", default=str(HERE / "spelling_pairs_multiword.tsv"))
    r.add_argument("--printed", default=str(KANT1 / "md_reviewed"), help="kant1 printed text, the word-level witness")
    r.add_argument("--no-witness", action="store_true")
    r.add_argument("--no-usage", action="store_true")
    r.add_argument("--either", default=str(HERE / "spelling_pairs_either.tsv"))
    r.add_argument("--spacing", default=str(HERE / "spelling_spacing.tsv"))
    r.add_argument("--out", default=str(KANT0 / "alignment"))
    r.add_argument("--threshold", type=float, default=NEAR_THRESHOLD)
    r.add_argument("--with-layers", action="store_true", help="add kant1 modernised German and English columns")
    r.set_defaults(fn=cmd_run)

    d = sub.add_parser("derive-spelling")
    common(d)
    d.add_argument("--out-dir", default=str(HERE))
    d.add_argument("--singletons", default=str(KANT0 / "alignment" / "singleton_pairs.tsv"))
    d.add_argument("--min-similarity", type=float, default=0.85)
    d.set_defaults(fn=cmd_derive)

    su = sub.add_parser("suspects")
    common(su)
    su.set_defaults(fn=cmd_suspects)

    c = sub.add_parser("check-layers")
    common(c)
    c.set_defaults(fn=cmd_check_layers)

    f = sub.add_parser("fetch")
    common(f)
    f.add_argument("file")
    f.add_argument("block")
    f.add_argument("sent", type=int)
    f.set_defaults(fn=cmd_fetch)

    args = p.parse_args(argv)
    return args.fn(args) or 0


if __name__ == "__main__":
    sys.exit(main())
