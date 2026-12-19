#!/usr/bin/env python3
"""Draft assembler for kant0's md_modernized.

    assemble.py build [--out DIR] [--only 009,022]   draft every A file from the alignment
    assemble.py check FILE...                        refuse a finished file that is not ready

A draft walks A's markdown block by block and replaces words only: A's punctuation, emphasis,
paragraphs, footnote references and page markers stay where they are. `same` sentences take
kant1's modernised words; `near` and `new` sentences take A's words through the spelling tables and
carry a `<!-- near ... -->` or `<!-- new ... -->` comment for the writer to resolve and delete.
"""

import argparse
import csv
import difflib
import re
import sys
from bisect import bisect_left
from collections import Counter, defaultdict
from dataclasses import dataclass, field
from pathlib import Path
from types import SimpleNamespace

import align
from align import KANT0, KANT1, HERE, Item, strict_word
from corpus import parse_blocks, read_file, read_dir, strip_front_matter
from sentsplit import (BOLD, ESCAPED_PERIOD, FOOTNOTE_REF_RE, LATIN, RUN_BREAK, SPERR, md_to_rich,
                       split_spans)

FN = "\ue000"
SCRATCH = Path("/tmp/claude-1000/s/569276203266/scratchpad/drafts")
WITNESS_FILE = HERE / "witness_rulings.tsv"
SUBORDINATORS = {"dass", "ob", "weil", "damit", "obgleich", "obschon", "obwohl", "sondern"}
ADJECTIVE_ENDINGS = {"e", "en", "er", "es", "em"}
E_ENDINGS = {"n", "s", "r", "m", "re", "res", "ren", "rem", "rer", "le", "les", "len", "lem", "ler"}
EINIG = {"einiger", "einigen", "einigem", "einige", "einiges"}
REQUIRED_COMMA_BEFORE = SUBORDINATORS | {"welche", "welcher", "welches", "welchem", "welchen", "wenn", "wie", "so",
                                           "wo", "indem", "da", "als", "weshalb", "woraus", "worin", "wobei",
                                           "wodurch", "was", "wer", "wann"}
WORD_RE = align.WORD_RE


@dataclass
class Parsed:
    text: str
    style: list
    events: list
    spans: list


def render_marker(kind, value):
    return "{{{ %s }}}" % value if kind == "aa" else "{{ %s }}" % value


def parse_text(md):
    """Clean text, per-character styles, events (offset, raw) and sentence spans of one block."""
    refs = []

    def stash(m):
        refs.append(m.group(0))
        return FN

    rich = md_to_rich(FOOTNOTE_REF_RE.sub(stash, md))
    fn_at = [i for i, c in enumerate(rich.text) if c == FN]

    def shift(offset):
        return offset - bisect_left(fn_at, offset)

    keep = [i for i, c in enumerate(rich.text) if c != FN]
    text = "".join(rich.text[i] for i in keep)
    style = [rich.style[i] for i in keep]
    events = [(shift(i), raw) for i, raw in zip(fn_at, refs)]
    events += [(shift(o), render_marker(k, v)) for o, k, v in rich.markers]
    events.sort(key=lambda e: e[0])
    forced = [shift(o) for o in rich.forced] + [i for i, c in enumerate(text) if c == RUN_BREAK]
    spans = split_spans(text, forced, "de") if text.strip() else []
    return Parsed(text, style, events, spans)


def trimmed_style(text, style):
    """Style with the white space at the edge of every run unstyled, as it is written."""
    out = list(style)
    i, n = 0, len(text)
    while i < n:
        if not out[i]:
            i += 1
            continue
        j = i
        while j < n and out[j] == out[i]:
            j += 1
        k, m = i, j
        while k < m and text[k].isspace():
            out[k] = 0
            k += 1
        while m > k and text[m - 1].isspace():
            out[m - 1] = 0
            m -= 1
        i = j
    return out


def style_open(bits):
    return ("***" if bits & SPERR else "") + ("**" if bits & BOLD else "") + ("_" if bits & LATIN else "")


def style_close(bits):
    return ("_" if bits & LATIN else "") + ("**" if bits & BOLD else "") + ("***" if bits & SPERR else "")


def tidy(text, style, events):
    """Drop the space left before punctuation that a page marker is about to move behind."""
    edits = []
    for offset, raw in events:
        if raw.startswith("{{") and offset < len(text) and text[offset] in ",;:.?!)" and offset > 0 and text[offset - 1] == " ":
            edits.append((offset - 1, offset, ""))
    if not edits:
        return text, style, events
    return apply_edits(text, style, events, sorted(set(edits)))


def emit(text, style, events):
    """Markdown of a block: styles as markers, events between the words they stood between."""
    text, style, events = tidy(text, style, events)
    eff = trimmed_style(text, style)
    at = defaultdict(list)
    for offset, raw in events:
        if raw.startswith("{{"):
            while offset < len(text) and text[offset] in ",;:.?!)":
                offset += 1
        at[offset].append(raw)
    out, cur = [], 0
    for i in range(len(text) + 1):
        if i in at:
            out.append(style_close(cur))
            cur = 0
            for raw in at[i]:
                if raw.startswith("[^"):
                    while out and out[-1] in ("", " "):
                        if out.pop() == " ":
                            break
                if raw.startswith("{{") and i > 0 and not text[i - 1].isspace() and text[i - 1] != RUN_BREAK:
                    out.append(" ")
                out.append(raw)
                if raw.startswith("{{") and i < len(text) and not text[i].isspace():
                    out.append(" ")
        if i == len(text):
            break
        if eff[i] != cur:
            out.append(style_close(cur) + style_open(eff[i]))
            cur = eff[i]
        out.append(text[i])
    out.append(style_close(cur))
    return "".join(out).replace(" " + RUN_BREAK, "\n+ ").replace(RUN_BREAK, "\n+ ")


def word_spans(text, lo=0, hi=None):
    """(start, end, strict word) per word of text[lo:hi], editorial brackets inside or at the edge included."""
    hi = len(text) if hi is None else hi
    seg = text[lo:hi]
    keep = [i for i, c in enumerate(seg) if c not in "[]"]
    clean = "".join(seg[i] for i in keep)
    out = []
    for m in WORD_RE.finditer(clean):
        s, e = keep[m.start()], keep[m.end() - 1] + 1
        while s > 0 and seg[s - 1] == "[":
            s -= 1
        while e < len(seg) and seg[e] == "]":
            e += 1
        out.append((lo + s, lo + e, strict_word(m.group())))
    return out


def styles_for(old, old_style, new):
    """Per-character styles for a replacement; a span of mixed styles follows the letters it keeps."""
    if not new:
        return []
    if not old_style:
        return [0] * len(new)
    if len(set(old_style)) == 1:
        return [old_style[0]] * len(new)
    out = [None] * len(new)
    matcher = difflib.SequenceMatcher(None, old.lower(), new.lower(), autojunk=False)
    for tag, i1, i2, j1, j2 in matcher.get_opcodes():
        if tag == "equal":
            out[j1:j2] = old_style[i1:i2]
        elif j2 > j1:
            fill = old_style[i2 - 1] if i2 > i1 else (old_style[i1 - 1] if i1 else old_style[0])
            out[j1:j2] = [fill] * (j2 - j1)
    return out


def apply_edits(text, style, events, edits):
    """Replace (start, end, new) spans; events inside a span move to its end."""
    edits = sorted(edits, key=lambda e: (e[0], e[1]))
    out_t, out_s, last = [], [], 0
    starts, deltas = [], []
    shift = 0
    for start, end, new in edits:
        if start < last:
            raise ValueError(f"overlapping edits at {start}")
        out_t.append(text[last:start])
        out_s.extend(style[last:start])
        out_t.append(new)
        out_s.extend(styles_for(text[start:end], style[start:end], new))
        starts.append((start, end, len(new)))
        last = end
    out_t.append(text[last:])
    out_s.extend(style[last:])

    def moved(offset):
        delta = 0
        for start, end, size in starts:
            if offset <= start:
                break
            if offset < end:
                return start + delta + size
            delta += size - (end - start)
        return offset + delta

    return "".join(out_t), out_s, [(moved(o), raw) for o, raw in events]


def strip_brackets(text, style, events):
    edits = [(i, i + 1, "") for i, c in enumerate(text) if c in "[]"]
    edits += [
        (i - 1, i, "")
        for i, c in enumerate(text)
        if c == "[" and i > 0 and text[i - 1] == " " and text[i + 1 : i + 2] in tuple(",;:.?!")
    ]
    return apply_edits(text, style, events, edits)


def capitalised_like(orig, word):
    return word[:1].upper() + word[1:] if orig[:1].isupper() and word[:1].islower() else word


def modernise_tokens(tokens, pairs, phrases, spacing, vocab):
    """[(first token, end token, text, unknown)] for A tokens (word, style) through the tables only."""
    out = []
    for m_start, m_end, words in group_mapped(align.map_words(tokens, pairs, phrases, spacing)):
        orig = tokens[m_start][0]
        joined = " ".join(words)
        low = orig.lower()
        if m_end - m_start == 1 and joined == low:
            if low == "ꝛc":
                out.append((m_start, m_end, "etc", False))
            else:
                known = low in vocab or any(c.isdigit() for c in orig) or len(low) == 1
                out.append((m_start, m_end, orig, not known))
        else:
            out.append((m_start, m_end, capitalised_like(orig, joined), False))
    return out


def group_mapped(mapped):
    """Consecutive Mapped items that stand for the same tokens, as (start, end, [words])."""
    out = []
    for m in mapped:
        if out and out[-1][0] == m.start and out[-1][1] == m.end:
            out[-1][2].append(m.word)
        else:
            out.append((m.start, m.end, [m.word]))
    return out


def span_of(raw_spans, lo, hi):
    starts = [raw_spans[k][0] for k in range(lo, hi) if raw_spans[k]]
    ends = [raw_spans[k][1] for k in range(lo, hi) if raw_spans[k]]
    return (min(starts), max(ends)) if starts else None


def map_raw_to_corrected(raw, corrected_words):
    """Raw word spans for each corrected word; also the (raw reading, correction) pairs that differ."""
    raw_words = [w for _, _, w in raw]
    if raw_words == corrected_words:
        return [(s, e) for s, e, _ in raw], []
    sm = difflib.SequenceMatcher(None, raw_words, corrected_words, autojunk=False)
    spans = [None] * len(corrected_words)
    fixes = []
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == "equal" or (tag == "replace" and i2 - i1 == j2 - j1):
            for k in range(j2 - j1):
                spans[j1 + k] = (raw[i1 + k][0], raw[i1 + k][1])
            if tag == "replace":
                fixes.append((" ".join(raw_words[i1:i2]), " ".join(corrected_words[j1:j2])))
        elif tag == "replace":
            spans[j1] = (raw[i1][0], raw[i2 - 1][1])
            fixes.append((" ".join(raw_words[i1:i2]), " ".join(corrected_words[j1:j2])))
        else:
            raise ValueError(f"raw words {raw_words[i1:i2]} / corrected {corrected_words[j1:j2]}")
    return spans, fixes


def lev(a, b):
    prev = list(range(len(b) + 1))
    for i, ca in enumerate(a, 1):
        cur = [i]
        for j, cb in enumerate(b, 1):
            cur.append(min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (ca != cb)))
        prev = cur
    return prev[-1]


def propose(a_words, b_words, pairs):
    """('kant1'|'print', reason) for a word the printed text shares with A but kant1 modernised differently."""
    a = " ".join(a_words)
    b = " ".join(b_words)
    a_mod = " ".join(t for _, _, t, _ in modernise_tokens([(w, 0) for w in a_words], pairs, {}, frozenset(), set())).lower()
    bl = b.lower()
    if a_mod == bl:
        return "kant1", "spelling"
    if align.fold_w(a_mod) == align.fold_w(bl):
        return "kant1", "spelling"
    if a_mod.replace(" ", "") == bl.replace(" ", ""):
        return "kant1", "words written apart or together"
    if len(a_words) != 1 or len(b_words) != 1:
        return "print", "words differ"
    p = 0
    while p < min(len(a_mod), len(bl)) and a_mod[p] == bl[p]:
        p += 1
    sa, sb = a_mod[p:], bl[p:]
    noun = a[:1].isupper()
    if a_mod in EINIG and bl.startswith("einzig"):
        return "kant1", "einig meaning only would mislead"
    if p < 3 or lev(a_mod, bl) > 3:
        return "print", "other word"
    if {sa, sb} == {"s", "es"} or {sa, sb} == {"et", "t"}:
        return "kant1", "genitive or verb ending spelling"
    if (sb == "e" + sa and sa in E_ENDINGS) or (sa == "e" + sb and sb in E_ENDINGS):
        return "kant1", "e dropped or kept in the ending (andern, unsres)"
    if noun:
        return "print", "noun number or form"
    if sa in ADJECTIVE_ENDINGS and sb in ADJECTIVE_ENDINGS:
        return "kant1", "adjective ending"
    return "print", "ending added or dropped, tense, mood or other change"


def read_witness_rulings(path=WITNESS_FILE):
    rulings = {}
    if Path(path).exists():
        for row in csv.DictReader(open(path, encoding="utf-8"), delimiter="\t"):
            rulings[(row["a"], row["printed"], row["kant1"])] = row
    return rulings


@dataclass
class Context:
    a_sents: dict
    b_sents: dict
    rows: dict
    pairs: dict
    phrases: dict
    either: dict
    spacing: frozenset
    wit: object
    typos: dict
    vocab: set
    rulings: dict
    witness_changes: dict = field(default_factory=dict)
    misprints: list = field(default_factory=list)


def load_context():
    a, b = align.load_sents(KANT0 / "md_reviewed", KANT1 / "md_modernized")
    pairs = align.load_pairs(HERE / "spelling_pairs.tsv")
    ctx = Context(
        a_sents={s.key: s for s in a}, b_sents={s.key: s for s in b},
        rows={}, pairs=pairs,
        phrases=align.load_phrases(HERE / "spelling_pairs_multiword.tsv"),
        either=align.load_either(HERE / "spelling_pairs_either.tsv"),
        spacing=align.load_spacing(HERE / "spelling_spacing.tsv"),
        wit=align.make_witness(b, KANT1 / "md_reviewed"),
        typos=align.load_typos(),
        vocab={w.lower() for s in b for w in Item(s).words},
        rulings=read_witness_rulings(),
    )
    with open(KANT0 / "alignment" / "alignment.tsv", encoding="utf-8") as fh:
        for row in csv.DictReader(fh, delimiter="\t"):
            ctx.rows[(row["a_file"], row["a_block"], int(row["a_sent"]))] = row
    return ctx


def b_group(row, ctx):
    refs = [(row["b_file"], row["b_block"], int(row["b_sent"]))]
    refs += [(x.split(":")[0], x.split(":")[1], int(x.split(":")[2])) for x in row["b_more"].split(";") if x]
    return [ctx.b_sents[k] for k in refs if k in ctx.b_sents]


@dataclass
class Plan:
    edits: list = field(default_factory=list)
    marks: list = field(default_factory=list)
    kind: str = "finished"
    flavours: list = field(default_factory=list)


def b_token_spans(sent):
    return [(s, e) for s, e, _ in word_spans(sent.text)]


def plan_sentence(sent_c, raw_spans, block_text, row, ctx, n):
    """Edits and marks for one A sentence. `raw_spans` are the block offsets of its corrected words."""
    plan = Plan()
    a_item = Item(sent_c)
    cls = row["class"] if row else "new"
    b_sents = b_group(row, ctx) if row and row["b_file"] else []
    base_pairs = ctx.pairs
    if cls == "new" or not b_sents:
        unknown = table_only(plan, a_item.tokens, raw_spans, base_pairs, ctx)
        plan.kind = "new"
        plan.marks.append(f"new s{n}" + (f" (unknown: {', '.join(unknown)})" if unknown else ""))
        plan.flavours.append("unknown" if unknown else "tables")
        return plan
    one = row["shape"] == "1:1" and len(b_sents) == 1
    if not one:
        unknown = table_only(plan, a_item.tokens, raw_spans, base_pairs, ctx)
        plan.kind = "near"
        plan.marks.append(note("near", n, row, b_sents, unknown, ""))
        plan.flavours.append("unknown" if unknown else "tables")
        return plan
    group = SimpleNamespace(a=[0], b=[0], moved="moved" in row["flags"], score=float(row["similarity"] or 0))
    b_item = Item(b_sents[0])
    an = align.analyse(group, [a_item], [b_item], base_pairs, ctx.phrases, ctx.either, ctx.spacing, ctx.wit, ctx.typos)
    covered = [False] * len(an.a_tokens)
    unknown = []
    decided = []

    def take(a_lo, a_hi, text):
        span = span_of(raw_spans, a_lo, a_hi)
        for k in range(a_lo, a_hi):
            covered[k] = True
        if span:
            decided.append((a_lo, a_hi, span, text))

    resolved_ops = {r["op"]: r for r in an.resolved}
    for op in an.ops:
        tag, a1, a2, b1, b2 = op
        a_range = (an.mapped_a[a1].start, an.mapped_a[a2 - 1].end) if a2 > a1 else None
        b_range = (an.mapped_b[b1].start, an.mapped_b[b2 - 1].end) if b2 > b1 else None
        if tag == "equal":
            last = None
            for k in range(a2 - a1):
                ma, mb = an.mapped_a[a1 + k], an.mapped_b[b1 + k]
                key = (ma.start, ma.end)
                if key == last:
                    decided[-1] = (*decided[-1][:3], decided[-1][3] + " " + b_text_of(an, mb))
                    continue
                last = key
                take(ma.start, ma.end, b_text_of(an, mb))
            continue
        res = resolved_ops.get(op)
        if res and res["kind"] == "usage":
            take(a_range[0], a_range[1], " ".join(w for w, _ in an.b_tokens[b_range[0]:b_range[1]]))
            continue
        if res and res["kind"] == "witness":
            a_words = [w for w, _ in an.a_tokens[a_range[0]:a_range[1]]]
            b_words = [w for w, _ in an.b_tokens[b_range[0]:b_range[1]]]
            key = (" ".join(a_words), " ".join(res["printed"]), " ".join(b_words))
            ruling = witness_choice(key, a_words, b_words, ctx)
            if ruling == "print":
                text = " ".join(t for _, _, t, _ in modernise_tokens(
                    an.a_tokens[a_range[0]:a_range[1]], an.pairs, ctx.phrases, ctx.spacing, ctx.vocab))
            else:
                text = " ".join(b_words)
            plan.flavours.append("witness")
            take(a_range[0], a_range[1], text)
            continue
    for op in an.ops:
        tag, a1, a2, b1, b2 = op
        if tag == "replace" and a2 - a1 == 1 and b2 - b1 == 1 and op not in resolved_ops and not covered[an.mapped_a[a1].start]:
            ma, mb = an.mapped_a[a1], an.mapped_b[b1]
            if ma.end - ma.start == 1 and propose([an.a_tokens[ma.start][0]], [an.b_tokens[mb.start][0]], an.pairs)[0] == "kant1":
                take(ma.start, ma.end, b_text_of(an, mb))
    leftovers = modernise_tokens(an.a_tokens, an.pairs, ctx.phrases, ctx.spacing, ctx.vocab)
    for first, end, text, unk in leftovers:
        if any(covered[k] for k in range(first, end)):
            continue
        span = span_of(raw_spans, first, end)
        if unk:
            unknown.append(an.a_tokens[first][0])
        if span:
            decided.append((first, end, span, text))
    for _, _, span, text in decided:
        if text != block_text[span[0]:span[1]]:
            plan.edits.append((span[0], span[1], text))
    comma_marks(plan, an, raw_spans, block_text, sent_c, b_sents[0], n)
    if an.cls == "same":
        plan.kind = "same"
        plan.flavours.extend(f for f in an.flags if f in ("witness", "usage", "kant1_typo"))
    else:
        plan.kind = "near"
        plan.marks.append(note("near", n, row, b_sents, unknown, an.diffs))
        plan.flavours.append("unknown" if unknown else "tables")
    return plan


def b_text_of(an, mapped_b):
    return " ".join(w for w, _ in an.b_tokens[mapped_b.start:mapped_b.end])


def witness_choice(key, a_words, b_words, ctx):
    ctx.witness_changes.setdefault(key, [0, None])[0] += 1
    row = ctx.rulings.get(key)
    if row and row.get("ruling"):
        return row["ruling"]
    return propose(a_words, b_words, ctx.pairs)[0]


def table_only(plan, tokens, raw_spans, pairs, ctx):
    unknown = []
    for first, end, text, unk in modernise_tokens(tokens, pairs, ctx.phrases, ctx.spacing, ctx.vocab):
        span = span_of(raw_spans, first, end)
        if unk:
            unknown.append(tokens[first][0])
        if span:
            plan.edits.append((span[0], span[1], text))
    return unknown


def note(kind, n, row, b_sents, unknown, diffs):
    parts = [f"{kind} s{n}", f"sim {row['similarity']}" if row and row["similarity"] else ""]
    head = " ".join(p for p in parts if p)
    extra = []
    if unknown:
        extra.append("unknown: " + ", ".join(unknown))
    if diffs:
        extra.append("diffs: " + diffs)
    if b_sents:
        extra.append("kant1: " + " ".join(s.text for s in b_sents))
    return head + (" | " + " | ".join(extra) if extra else "")


def comma_marks(plan, an, raw_spans, block_text, a_sent, b_sent, n):
    """kant1's commas where A and kant1 differ only by commas: dropped or added, except before a clause."""
    strip = lambda s: align.punctuation(s).replace(",", "")
    if strip(a_sent.text) != strip(b_sent.text):
        return
    b_spans = b_token_spans(b_sent)
    changes = []
    for tag, a1, a2, b1, b2 in an.ops:
        if tag != "equal":
            continue
        for k in range(a2 - a1):
            ma, mb = an.mapped_a[a1 + k], an.mapped_b[b1 + k]
            span = span_of(raw_spans, ma.start, ma.end)
            if not span or mb.end - 1 >= len(b_spans):
                continue
            a_next = block_text[span[1]:span[1] + 1]
            b_end = b_spans[mb.end - 1][1]
            b_next = b_sent.text[b_end:b_end + 1]
            word = " ".join(w for w, _ in an.a_tokens[ma.start:ma.end])
            a_follow = an.mapped_a[a1 + k + 1].word if a1 + k + 1 < len(an.mapped_a) else ""
            b_follow = an.mapped_b[b1 + k + 1].word if b1 + k + 1 < len(an.mapped_b) else ""
            if a_next == "," and b_next != ",":
                if a_follow in REQUIRED_COMMA_BEFORE:
                    changes.append(f'kept after "{word}" (before "{a_follow}")')
                else:
                    plan.edits.append((span[1], span[1] + 1, ""))
                    changes.append(f'dropped after "{word}"')
            elif a_next in ("", " ") and b_next == ",":
                plan.edits.append((span[1], span[1], ","))
                changes.append(f'added after "{word}"' + (f' (before "{b_follow}")' if b_follow else ""))
    if changes:
        plan.marks.append(f"comma s{n}: " + "; ".join(changes))


def merge_edits(edits):
    """Drop an insertion that falls inside, or at the end of, a replacement of the same word."""
    out = []
    replaced = [(s, e) for s, e, t in edits if e > s]
    for s, e, t in sorted(edits):
        if e == s and any(a < s <= b for a, b in replaced):
            idx = next(i for i, (x, y, _) in enumerate(out) if y == s and y > x)
            x, y, old = out[idx]
            out[idx] = (x, y, old + t)
            continue
        out.append((s, e, t))
    return out


def label_of(raw):
    m = re.search(r'^label:\s*"(.*)"\s*$', raw, re.M)
    return m.group(1) if m else ""


def slugify(label):
    s = label.lower()
    for old, new in (("ä", "ae"), ("ö", "oe"), ("ü", "ue"), ("ß", "ss")):
        s = s.replace(old, new)
    return re.sub(r"[^a-z0-9]+", "_", s).strip("_")


def modernise_text(text, ctx):
    """Words of a free string (a label, a figure's text) through the tables; unknown words listed."""
    spans = word_spans(text)
    tokens = [(w, 0) for _, _, w in spans]
    edits, unknown = [], []
    for first, end, new, unk in modernise_tokens(tokens, ctx.pairs, ctx.phrases, ctx.spacing, ctx.vocab):
        s, e = spans[first][0], spans[end - 1][1]
        if unk:
            unknown.append(tokens[first][0])
        if new != text[s:e]:
            edits.append((s, e, new))
    out, _, _ = apply_edits(text, [0] * len(text), [], edits)
    return out.replace("[", "").replace("]", ""), unknown


def modernise_figure(raw, ctx):
    unknown = []

    def node(m):
        new, unk = modernise_text(m.group(1), ctx)
        unknown.extend(unk)
        return ">" + new + "<"

    return re.sub(r">([^<>]+)<", node, raw), unknown


@dataclass
class FileDraft:
    name: str
    text: str
    stats: Counter
    flavours: Counter
    sentences: int


def draft_file(path, ctx):
    raw = Path(path).read_text(encoding="utf-8")
    stem = Path(path).stem
    front = raw.split("\n---\n", 1)[0] + "\n---\n" if raw.startswith("---") else ""
    body = strip_front_matter(raw)
    label = label_of(front)
    new_label, label_unknown = modernise_text(label, ctx)
    new_front = front.replace(f'label: "{label}"', f'label: "{new_label}"') if front else ""
    out = [new_front.rstrip("\n")] if new_front else []
    if label_unknown:
        out.append(f"<!-- label: unknown words {', '.join(label_unknown)} -->")
    stats, flavours = Counter(), Counter()
    pos = fn_k = total = 0
    chunks = []
    for kind, text, extra in parse_blocks(body, True):
        if kind == "footnote":
            label_id, fn_k = f"f{fn_k}", fn_k + 1
        else:
            label_id, pos = str(pos), pos + 1
        if kind == "separator":
            chunks.append(([], extra))
            continue
        if kind == "figure":
            new_fig, unk = modernise_figure(extra, ctx)
            marks = [f"<!-- figure: unknown words {', '.join(unk)} -->"] if unk else []
            if re.search(r"[^\W\d_]", re.sub(r"\{\{[^}]*\}\}", "", text)):
                row = ctx.rows.get((stem, label_id, 0))
                kant1 = " ".join(x.text for x in b_group(row, ctx)) if row and row["b_file"] else ""
                kind_row = "near" if kant1 else "new"
                marks.append(f"<!-- {kind_row} caption of the figure" + (f" | kant1: {kant1}" if kant1 else "") + " -->")
                stats[kind_row] += 1
                total += 1
            chunks.append((marks, new_fig))
            continue
        if kind == "remark":
            raise ValueError(f"{stem}: remark blocks are not supported")
        sent_kind = {"paragraph": "body"}.get(kind, kind)
        parsed = parse_text(text)
        edits, marks = [], []
        for n, (a, b) in enumerate(parsed.spans):
            key = (stem, label_id, n)
            sent_c = ctx.a_sents.get(key)
            if sent_c is None:
                raise ValueError(f"no sentence {key}")
            seg_start = a + 1 if parsed.text[a:a + 1] == RUN_BREAK else a
            raw_words = word_spans(parsed.text, seg_start, b)
            raw_spans, fixes = map_raw_to_corrected(raw_words, Item(sent_c).words)
            for sic, corr in fixes:
                ctx.misprints.append((stem, sent_c.page_aa, sic, corr))
            plan = plan_sentence(sent_c, raw_spans, parsed.text, ctx.rows.get(key), ctx, n)
            edits.extend(plan.edits)
            marks.extend(plan.marks)
            stats[plan.kind + ("+marks" if any(m.startswith("comma") for m in plan.marks) and plan.kind == "same" else "")] += 1
            for f in plan.flavours:
                flavours[f"{plan.kind}:{f}"] += 1
            total += 1
        new_text, new_style, events = apply_edits(parsed.text, parsed.style, parsed.events, merge_edits(edits))
        new_text, new_style, events = strip_brackets(new_text, new_style, events)
        line = emit(new_text, new_style, events)
        if kind == "heading":
            line = "## " + line
        elif kind == "footnote":
            line = f"[^{extra}]: " + line
        chunks.append((["<!-- " + m + " -->" for m in marks], line))
    for marks, line in chunks:
        out.append("\n".join(marks + [line]) if marks else line)
    text = "\n\n".join(out) + "\n"
    name = f"{stem}.md"
    return FileDraft(name, text, stats, flavours, total)


def write_witness_table(ctx, path=WITNESS_FILE):
    old = read_witness_rulings(path)
    rows = []
    for (a, printed, b), (count, _) in sorted(ctx.witness_changes.items(), key=lambda kv: -kv[1][0]):
        a_words, b_words = a.split(), b.split()
        if len(a.replace(" ", "")) <= 1 or len(b.replace(" ", "")) <= 1:
            continue
        proposed, reason = propose(a_words, b_words, ctx.pairs)
        rows.append({"a": a, "printed": printed, "kant1": b, "count": count, "proposed": proposed,
                     "reason": reason, "ruling": old.get((a, printed, b), {}).get("ruling", "")})
    cols = ["a", "printed", "kant1", "count", "proposed", "reason", "ruling"]
    with open(path, "w", encoding="utf-8", newline="") as fh:
        w = csv.DictWriter(fh, cols, delimiter="\t", lineterminator="\n")
        w.writeheader()
        w.writerows(rows)
    return rows


def cmd_build(args):
    ctx = load_context()
    out = Path(args.out)
    out.mkdir(parents=True, exist_ok=True)
    only = [p for p in (args.only or "").split(",") if p]
    totals, flavours = Counter(), Counter()
    for path in sorted((KANT0 / "md_reviewed").glob("*.md")):
        if path.name.startswith("000_toc") or (only and path.name[:3] not in only):
            continue
        draft = draft_file(path, ctx)
        (out / draft.name).write_text(draft.text, encoding="utf-8")
        totals.update(draft.stats)
        flavours.update(draft.flavours)
    rows = None if only else write_witness_table(ctx)
    with open(out / "misprints_applied.tsv", "w", encoding="utf-8") as fh:
        fh.write("file\tpage\tprint\tcorrection\n")
        for stem, page, sic, corr in ctx.misprints:
            fh.write(f"{stem}\t{page}\t{sic}\t{corr}\n")
    print("sentences:", dict(totals))
    print("flavours:", dict(sorted(flavours.items())))
    if rows is not None:
        print(f"witness changes: {len(rows)} distinct, proposed {Counter(r['proposed'] for r in rows)}")
    print(f"misprints applied: {len(ctx.misprints)}")
    return 0


def parse_draft_blocks(raw):
    return parse_blocks(strip_front_matter(raw), True)


def without_brackets(md):
    parts, last = [], 0
    for m in FOOTNOTE_REF_RE.finditer(md):
        parts.append(md[last:m.start()].replace("[", "").replace("]", ""))
        parts.append(m.group(0))
        last = m.end()
    parts.append(md[last:].replace("[", "").replace("]", ""))
    return "".join(parts)


def run_counts(style):
    counts = Counter()
    for bit in (SPERR, BOLD, LATIN):
        prev = False
        for s in style + [0]:
            cur = bool(s & bit)
            if cur and not prev:
                counts[bit] += 1
            prev = cur
    return counts


def find_original(path):
    prefix = Path(path).name[:4]
    found = sorted((KANT0 / "md_reviewed").glob(prefix + "*.md"))
    if not found:
        raise SystemExit(f"no md_reviewed file starts with {prefix}")
    return found[0]


def check_inputs():
    vocab_b = Counter(w.lower() for s in read_dir(KANT1 / "md_modernized", "de")[0] for w in Item(s).words)
    a_all, _ = align.load_sents(KANT0 / "md_reviewed", KANT1 / "md_modernized")
    vocab_a = Counter(w.lower() for s in a_all for w in Item(s).words)
    a_by_file = defaultdict(dict)
    for s in a_all:
        a_by_file[s.file][(s.block, s.index)] = s
    pairs = align.load_pairs(HERE / "spelling_pairs.tsv")
    phrases = align.load_phrases(HERE / "spelling_pairs_multiword.tsv")
    spacing = align.load_spacing(HERE / "spelling_spacing.tsv")
    return a_by_file, vocab_a, vocab_b, pairs, phrases, spacing


def cmd_check(args):
    status = 0
    inputs = check_inputs()
    for file in args.files:
        errors, review = check_file(Path(file), *inputs)
        for e in errors:
            print(f"{file}: {e}")
        if review:
            print(f"{file}: words to read ({len(review)}):")
            for line in review:
                print("  " + line)
        if errors:
            status = 1
        else:
            print(f"{file}: ready" + (" (read the list above)" if review else ""))
    return status


def check_file(path, a_by_file, vocab_a, vocab_b, pairs, phrases, spacing):
    errors, review = [], []
    original = find_original(path)
    raw = path.read_text(encoding="utf-8")
    a_raw = original.read_text(encoding="utf-8")
    for n, line in enumerate(raw.split("\n"), 1):
        if "<!--" in line:
            errors.append(f"line {n}: comment left")
    d_blocks, a_blocks = parse_draft_blocks(raw), parse_draft_blocks(a_raw)
    if [b[0] for b in d_blocks] != [b[0] for b in a_blocks]:
        errors.append(f"block kinds differ: {len(d_blocks)} blocks, md_reviewed has {len(a_blocks)}")
        return errors, review
    d_front = raw.split("\n---\n", 1)[0].split("\n")[1:] if raw.startswith("---") else []
    a_front = a_raw.split("\n---\n", 1)[0].split("\n")[1:] if a_raw.startswith("---") else []
    for df, af in zip(d_front, a_front):
        if not df.startswith("label:") and df != af:
            errors.append(f"front matter differs: {df!r} against {af!r}")
    sents = Counter()
    pos = fn_k = 0
    stem = original.stem
    for (kind, d_text, d_extra), (_, a_text, a_extra) in zip(d_blocks, a_blocks):
        if kind == "footnote":
            label, fn_k = f"f{fn_k}", fn_k + 1
        else:
            label, pos = str(pos), pos + 1
        if kind in ("figure", "separator"):
            continue
        dp, ap = parse_text(d_text), parse_text(without_brackets(re.sub(r"-(_|\*\*\*|\*\*)( \{\{\{? ?[^}]*\}\}\}?)? \1", r"-\2", a_text)))
        where = f"block {label}"
        if len(dp.spans) != len(ap.spans):
            errors.append(f"{where}: {len(dp.spans)} sentences, md_reviewed has {len(ap.spans)}")
        if [r for _, r in dp.events] != [r for _, r in ap.events]:
            errors.append(f"{where}: markers or footnote references differ")
        if run_counts(dp.style) != run_counts(ap.style):
            errors.append(f"{where}: emphasis spans differ")
        if kind == "footnote" and d_extra != a_extra:
            errors.append(f"{where}: footnote label differs")
        if re.search(r"\s[,.;:?!)]", re.sub(r"\.(?: \.)+", "\u2026", re.sub(r"\{\{\{?[^}]*\}?\}\}", "", dp.text.replace(RUN_BREAK, " "))).strip()):
            errors.append(f"{where}: space before punctuation")
        for n, (da, db) in enumerate(dp.spans):
            if n >= len(ap.spans):
                break
            a_sent = a_by_file[stem].get((label, n))
            if a_sent is None:
                continue
            d_words = [w for _, _, w in word_spans(dp.text, da, db)]
            review.extend(compare_words(f"{label}.{n}", Item(a_sent).words, d_words, vocab_a, vocab_b,
                                        pairs, phrases, spacing))
    for n, line in enumerate(raw.split("\n"), 1):
        if "ſ" in line or "\u0364" in line:
            errors.append(f"line {n}: long s or combining e")
        if re.search(r"\[(?!\^)", line) or re.search(r"(?<!\])\]", re.sub(r"\[\^[^\]]*\]", "", line)):
            errors.append(f"line {n}: editorial bracket")
    return errors, review


def compare_words(where, a_words, d_words, vocab_a, vocab_b, pairs, phrases, spacing):
    mapped = align.map_words([(w, 0) for w in a_words], pairs, phrases, spacing)
    a_mapped = [m.word for m in mapped]
    d_lower = [w.lower() for w in d_words]
    out = []
    sm = difflib.SequenceMatcher(None, a_mapped, d_lower, autojunk=False)
    for tag, i1, i2, j1, j2 in sm.get_opcodes():
        if tag == "equal":
            continue
        a_txt = " ".join(a_words[mapped[i1].start:mapped[i2 - 1].end]) if i2 > i1 else "∅"
        d_txt = " ".join(d_words[j1:j2]) if j2 > j1 else "∅"
        if a_txt.lower() == "ꝛc" and d_txt == "etc":
            continue
        if tag == "replace" and i2 - i1 == j2 - j1 == 1:
            verdict, _ = align.classify_pair(a_mapped[i1], d_lower[j1], 1, vocab_a, vocab_b)
            if verdict == "approved":
                continue
        out.append(f"s{where}: {a_txt} -> {d_txt}")
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    b = sub.add_parser("build")
    b.add_argument("--out", default=str(SCRATCH))
    b.add_argument("--only")
    b.set_defaults(fn=cmd_build)
    c = sub.add_parser("check")
    c.add_argument("files", nargs="+")
    c.set_defaults(fn=cmd_check)
    args = ap.parse_args(argv)
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
