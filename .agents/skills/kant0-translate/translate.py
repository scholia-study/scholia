#!/usr/bin/env python3
"""Worksheets for the English layer of kant0, and their assembly.

    translate.py sheet DIR FILE...      write DIR/NNN.txt, one record per sentence
    translate.py build DIR FILE...      merge DIR/NNN.txt with the translator's DIR/NNN.out
                                        into md_modernized_translated, or list what is wrong

FILE is a number such as 049 or a range such as 008-013. A sentence whose words, emphasis and page
markers agree with kant1's is `ready`: its English is taken over. Every other record needs a line
`id<TAB>English` in NNN.out, which may also replace a `ready` one. Nothing is written unless every
sentence is there, is one sentence, and has the German's markers, footnote references and emphasis.
"""

import csv
import difflib
import re
import sys
from collections import Counter

import corpus
from align import KANT0, KANT1
from sentsplit import (BOLD_RE, EMPH_RE, FOOTNOTE_REF_RE, ITALIC_TAG_RE, MARGIN_TOKEN_RE, RUN_BREAK,
                       SPERR_RE, _drop, _strip_events, _sub, md_to_rich, split_rich)

GERMAN = KANT0 / "md_modernized"
ENGLISH = KANT0 / "md_modernized_translated"
MARKER = re.compile(r"\{\{\{?\s*[^{}]+?\s*\}?\}\}")
SPELLINGS = [(re.compile(a), b) for a, b in (
    (r"\bhie(?=bei|mit|durch|von|zu|nach|her|in\b|aus)", "hier"), (r"\bdarnach\b", "danach"),
    (r"\b(ander|inner|äußer|unser|besser)(e?)n\b", r"\1en"), (r"\bandre(?=[nrsm]?\b)", "andere"),
    (r"\bsynthese\b", "synthesis"), (r"\bz b\b", "z e"), (r"\bu s w\b", "etc"), (r"\bnirgend\b", "nirgends"),
    (r"\bunsre(?=[nrsm]?\b)", "unsere"))]
TEXT_NODE = re.compile(r">([^<>]*[^\s<>][^<>]*)<")


def raw_sentences(md, lang):
    """The sentences of a block with their markup. Joined with a space they are the block again."""
    text, style = md, [i << 3 for i in range(len(md))]
    text, style = _drop(text, style, MARGIN_TOKEN_RE)
    text, style = _drop(text, style, FOOTNOTE_REF_RE)
    for regex in (SPERR_RE, BOLD_RE, EMPH_RE, ITALIC_TAG_RE):
        text, style = _sub(text, style, regex, 0)
    parts = split_rich(_strip_events(text, style), lang)[0]
    cuts = [0]
    for left, right in zip(parts, parts[1:]):
        lo, hi = (left.style[-1] >> 3) + 1, right.style[0] >> 3
        gap = re.search(r"\s", md[lo:hi])
        cuts.append(lo + gap.start() if gap else hi)
    cuts.append(len(md))
    return [md[a:b].strip() for a, b in zip(cuts, cuts[1:])]


def labelled_blocks(path):
    raw = path.read_text(encoding="utf-8")
    label = re.search(r'(?m)^label: "(.*)"$', raw).group(1)
    out, pos, notes = [], 0, 0
    for kind, text, extra in corpus.parse_blocks(corpus.strip_front_matter(raw), detail=True):
        if kind == "footnote":
            key, notes = f"f{notes}", notes + 1
        else:
            key, pos = str(pos), pos + 1
        out.append((key, kind, text, extra))
    return label, out


def by_number(directory):
    return {p.name[:3]: p for p in sorted(directory.glob("[0-9][0-9][0-9]_*.md"))}


def kant1_english():
    table, labels = {}, {}
    german, english = by_number(KANT1 / "md_modernized"), by_number(KANT1 / "md_modernized_translated")
    for n, path in german.items():
        if path.name.startswith("000_toc"):
            continue
        _, de = labelled_blocks(path)
        labels[n], en = labelled_blocks(english[n])
        for (key, kind, d, _), (_, _, e, _) in zip(de, en):
            if kind == "separator" or not d:
                continue
            ds, es = raw_sentences(d, "de"), raw_sentences(e, "en")
            assert len(ds) == len(es), (n, key)
            for i, pair in enumerate(zip(ds, es)):
                table[n, key, str(i)] = pair
    return table, labels


def words(md):
    return [w for w in (re.sub(r"[^\w§]", "", t).lower() for t in md_to_rich(md).text.split()) if w]


def canonical(md):
    """A sentence's letters, without the spelling differences that cannot reach the English."""
    text = " ".join(words(md))
    for regex, plain in SPELLINGS:
        text = regex.sub(plain, text)
    return text.replace(" ", "")


def emphasised(md):
    return [tuple(words(m)) for m in SPERR_RE.findall(md)]


def without_markers(english):
    """kant1's markers are Academy and B pages, so none of them carries over."""
    text = re.sub(r"\s+", " ", MARKER.sub("", english)).strip()
    return re.sub(r" (?=[,.;:?!—])(?!— )", "", text)


def marker_list(md):
    return re.findall(r"\{\{\{\s*([^}]+?)\s*\}\}\}", md)


def classify(german, rows, kant1):
    """(state, kant1's German, English draft)"""
    keys = [r for r in rows if r]
    if not keys:
        return "new", "", ""
    b_de = " ".join(kant1[k][0] for k in keys)
    draft = without_markers(" ".join(kant1[k][1] for k in keys))
    draft = FOOTNOTE_REF_RE.sub("[^*]", draft)
    lead = re.match(r"(?:\{\{\{[^}]*\}\}\}\s*)+", german)
    draft = (lead.group() if lead else "") + draft
    faults = []
    if canonical(german) != canonical(b_de):
        faults.append("near")
    if marker_list(draft) != marker_list(german):
        faults.append("markers")
    if emphasised(german) != emphasised(b_de):
        faults.append("emphasis")
    if len(FOOTNOTE_REF_RE.findall(draft)) != len(FOOTNOTE_REF_RE.findall(german)):
        faults.append("footnote")
    if german.rstrip("*_ )")[-1:] in "?" and "?" not in draft:
        faults.append("question")
    return " ".join(faults) or "ready", b_de, draft


def changes(german, b_de):
    a, b = words(german), words(b_de)
    ops = difflib.SequenceMatcher(None, b, a, autojunk=False).get_opcodes()
    return " | ".join(f"{' '.join(b[i:j]) or '∅'} → {' '.join(a[k:m]) or '∅'}" for op, i, j, k, m in ops if op != "equal")


def alignment():
    rows = csv.DictReader(open(KANT0 / "alignment/alignment.tsv", encoding="utf-8"), delimiter="\t")
    table = {}
    for r in rows:
        first = (r["b_file"][:3], r["b_block"], r["b_sent"]) if r["b_file"] else None
        more = [tuple([m.split(":")[0][:3], *m.split(":")[1:]]) for m in re.split(r"[;,\s]+", r["b_more"] or "") if m]
        table[r["a_file"][:3], r["a_block"], r["a_sent"]] = [first, *more]
    return table


def write_sheet(number, path, out_dir, kant1, labels, rows):
    label, blocks = labelled_blocks(path)
    sources = Counter(k[0] for (n, _, _), ks in rows.items() if n == number for k in ks if k)
    lines, states = [], Counter()
    hint = labels[sources.most_common(1)[0][0]] if sources else ""
    lines.append(f"== label | needed\nDE {label}\nB  {hint}\n")
    for key, kind, text, extra in blocks:
        if kind == "separator":
            continue
        if kind == "figure":
            for i, node in enumerate(TEXT_NODE.findall(extra)):
                lines.append(f"== {key}.t{i} | needed, words of a table\nDE {node.strip()}\n")
            continue
        for i, german in enumerate(raw_sentences(text, "de")):
            state, b_de, draft = classify(german, rows.get((number, key, str(i)), []), kant1)
            states[state if state in ("ready", "new") else "revise"] += 1
            head = f"== {key}.{i} | {state}" + (f" | {kind}" if kind != "paragraph" else "")
            if state == "ready":
                lines.append(f"{head}\nEN {draft}\n")
            elif state == "new":
                lines.append(f"{head}\nDE {german}\n")
            else:
                diff = changes(german, b_de) or "words agree"
                lines.append(f"{head}\nDE {german}\nWORDS (B → A) {diff}\nB  {draft}\n")
    (out_dir / f"{number}.txt").write_text("\n".join(lines), encoding="utf-8")
    print(number, dict(states))


def read_answers(number, out_dir):
    answers = {}
    for m in re.finditer(r"(?ms)^== (\S+) \| ready.*?\nEN (.*?)\n", (out_dir / f"{number}.txt").read_text(encoding="utf-8")):
        answers[m.group(1)] = m.group(2)
    own = out_dir / f"{number}.out"
    for line in own.read_text(encoding="utf-8").splitlines() if own.exists() else []:
        if line.strip():
            key, _, english = line.partition("\t")
            answers[key.strip()] = english.strip()
            if key.strip().endswith("!"):
                answers.pop(key.strip().rstrip("!"), None)
    return answers


def kept_wording(number, out_dir, answers, overrides):
    """Sentences whose kant1 English was rewritten further than A's German asks for."""
    sheet = (out_dir / f"{number}.txt").read_text(encoding="utf-8")
    for m in re.finditer(r"(?ms)^== (\S+) \| ([^\n]*)\n(.*?)(?=^== |\Z)", sheet):
        key, body = m.group(1), m.group(3)
        draft = re.search(r"(?m)^(?:B |EN) (.*)$", body)
        if key not in answers or key in overrides or key == "label" or not draft:
            continue
        changed = re.search(r"(?m)^WORDS \(B → A\) (.*)$", body)
        changed = changed.group(1) if changed and changed.group(1) != "words agree" else ""
        german = sum(max(len(side.split()) for side in c.split(" → ")) for c in changed.split(" | ")) if changed else 0
        ops = difflib.SequenceMatcher(None, words(draft.group(1)), words(answers[key]), autojunk=False).get_opcodes()
        english = sum(max(b - a, d - c) for op, a, b, c, d in ops if op != "equal")
        if english > (3 + 4 * german if german else 0):
            yield key, english, german


def faults_of(german, english):
    faults = []
    if len(raw_sentences(english, "en")) != 1:
        faults.append(f"is {len(raw_sentences(english, 'en'))} sentences")
    for name, pick in (("page markers", marker_list), ("footnote references", FOOTNOTE_REF_RE.findall)):
        if pick(german) != pick(english):
            faults.append(f"{name}: German {pick(german)}, English {pick(english)}")
    de, en = len(SPERR_RE.findall(german)), len(SPERR_RE.findall(english))
    if de != en:
        faults.append(f"emphasis: German {de}, English {en}")
    if FOOTNOTE_REF_RE.sub("", english).count("*") % 2:
        faults.append("odd number of *")
    if re.search(r"\b(i\.e\.|e\.g\.|etc\.|cf\.)", english):
        faults.append("abbreviation")
    return faults


def build(number, path, out_dir):
    answers = read_answers(number, out_dir)
    overrides = {k.rstrip("!") for k in answers if k.endswith("!")}
    answers = {k.rstrip("!"): v for k, v in answers.items()}
    problems, notes = [], []
    for key, english, german_words in kept_wording(number, out_dir, answers, overrides):
        problems.append(f"{number} {key}: {english} words of kant1's English changed for {german_words} German")

    def answer(key, german):
        english = answers.pop(key, None)
        if english is None:
            problems.append(f"{number} {key}: missing")
            return ""
        for fault in faults_of(german, english) if german is not None else []:
            (notes if fault.startswith("emphasis") else problems).append(f"{number} {key}: {fault}")
        return english

    label, blocks = labelled_blocks(path)
    front = path.read_text(encoding="utf-8").split("\n---\n", 1)[0] + "\n---\n"
    front = front.replace(f'label: "{label}"', f'label: "{answer("label", None)}"')
    body = []
    for key, kind, text, extra in blocks:
        if kind == "separator":
            body.append(extra)
        elif kind == "figure":
            count = iter(range(10_000))
            put = lambda m: f">{answer(f'{key}.t{next(count)}', None)}<"
            body.append(TEXT_NODE.sub(put, extra))
        else:
            german = raw_sentences(text, "de")
            joined = " ".join(answer(f"{key}.{i}", g) for i, g in enumerate(german))
            if len(raw_sentences(joined, "en")) != len(german) and not problems:
                problems.append(f"{number} {key}: the sentences don't divide as in German when joined")
            joined = joined.replace(" " + RUN_BREAK, "\n+ ").replace(RUN_BREAK, "+ ")
            body.append({"heading": "## ", "footnote": f"[^{extra}]: "}.get(kind, "") + joined)
            if kind == "remark":
                body[-1] = f"::: remark\n{body[-1]}\n:::"
    problems += [f"{number} {key}: no such sentence" for key in answers]
    for line in notes + problems:
        print(("note  " if line in notes else "WRONG ") + line)
    if problems:
        return False
    ENGLISH.mkdir(exist_ok=True)
    (ENGLISH / path.name).write_text(front + "\n" + "\n\n".join(body) + "\n", encoding="utf-8")
    print(number, "written")
    return True


def main():
    command, out_dir, *wanted = sys.argv[1:]
    from pathlib import Path
    out_dir = Path(out_dir)
    numbers = []
    for w in wanted:
        a, _, b = w.partition("-")
        numbers += [f"{n:03}" for n in range(int(a), int(b or a) + 1)]
    files = by_number(GERMAN)
    if command == "sheet":
        out_dir.mkdir(parents=True, exist_ok=True)
        kant1, labels = kant1_english()
        rows = alignment()
        for n in numbers:
            write_sheet(n, files[n], out_dir, kant1, labels, rows)
        return 0
    return 0 if all([build(n, files[n], out_dir) for n in numbers]) else 1


if __name__ == "__main__":
    sys.exit(main())
