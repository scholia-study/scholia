#!/usr/bin/env python3
"""Verify a staged or narrated Plato dialogue: its curated Greek and, when it exists, its
English translation.

    python3 scripts/plato_staged_verify.py <corpus> [<corpus> ...]

What a corpus is expected to contain is data in `assets/<corpus>/GOLDEN.md`:
the Stephanus marker count, the sentence counts, and each speaker's name in
both languages with the number of turns. A narrated dialogue has no speaker
table, and none of the speaker checks apply to it. The contents list is read from
`packages/common/src/<corpus>.rs` as TEXT, not through the crate, so a
converter and `common` regressing together still have to get past this file.

Gates:
  structure    every heading has its file, with matching front matter
  markers      the expected number, each once, strictly ascending
  hygiene      no `{{ }}` marker, no U+02BC, no punctuation fused to a letter
  speakers     every division opens on a speaker and the turn counts hold
  span         no division is empty or strays outside its declared sections
  goldens      sentence counts, plus the median that would jump if the Greek
               splitter regressed to a Latin-script one
  translation  markers, speakers and blocks pair with the Greek; nothing that
               would split or merge an English sentence unseen, or leave a space
               before punctuation in the parsed text; every parsed block has as
               many sentences as its Greek
"""

import json
import os
import re
import statistics
import sys
from collections import Counter
from pathlib import Path

from plato_staged_structs import NARRATED, parse_edition

MARKER = re.compile(r"\{\{\{\s*([^}]+?)\s*\}\}\}")
DIVISION = re.compile(
    r'Division \{\s*stephanus: "([^"]+)",\s*depth: (\d+),\s*label: "((?:[^"\\]|\\.)*)",'
    r"\s*opens: Opening::(\w+)"
)
FUSED = re.compile(r"[.,;·][Ͱ-Ͽἀ-῿]")
ABBREVIATED = re.compile(
    r"\b(?:Hom|Od|Il|Pind|fr|Eur|Aesch|Soph|Hes|cf|ed|vol|p|pp|ff)\.\s"
)
SPACED = re.compile(r"\s[,;:.?!)\]]")


class Gate:
    def __init__(self, name):
        self.name = name
        self.problems = []

    def check(self, ok, message):
        if not ok:
            self.problems.append(message)

    def report(self, summary):
        print(f"  {self.name:<12} {'FAIL' if self.problems else 'ok  '} {summary}")
        for problem in self.problems[:12]:
            print(f"      {problem}")
        return not self.problems


def slugify(label):
    out = []
    for ch in label:
        if ch.isascii() and ch.isalnum():
            out.append(ch.lower())
        elif ch in "'’":
            continue
        elif not (out and out[-1] == "_"):
            out.append("_")
    return "".join(out).strip("_")


def section_key(ref):
    m = re.match(r"(\d+)([a-e])$", ref)
    return int(m.group(1)) * 10 + "abcde".index(m.group(2)) if m else None


def expected_files(corpus):
    """filename -> (position, label, depth, stephanus, is_container, opening)"""
    source = Path(f"packages/common/src/{corpus}.rs").read_text(encoding="utf-8")
    rows = [
        (s, int(d), l.replace('\\"', '"'), o) for s, d, l, o in DIVISION.findall(source)
    ]
    if len(rows) != source.count("Division {"):
        sys.exit(f"{corpus}: parsed {len(rows)} of the contents list's entries")
    files, group = {}, None
    for i, (steph, depth, label, opening) in enumerate(rows):
        container = i + 1 < len(rows) and rows[i + 1][1] > depth
        if container:
            group = slugify(label).removeprefix("the_conversation_with_")
            group = re.sub("^book_", "bk_", group)
            name = f"{i + 1:03}_{group}.md"
        elif depth:
            name = f"{i + 1:03}_{group}_{slugify(label)}.md"
        else:
            name = f"{i + 1:03}_{slugify(label)}.md"
        files[name] = (i + 1, label, depth, steph, container, opening)
    return files


def load_golden(corpus):
    path = Path(f"assets/{corpus}/GOLDEN.md")
    if not path.exists():
        sys.exit(f"{path} is missing")
    counts, speakers = {}, {}
    for line in path.read_text(encoding="utf-8").splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) == 2 and cells[1].isdigit():
            counts[cells[0]] = int(cells[1])
        elif len(cells) == 3 and cells[2].isdigit():
            speakers[cells[0]] = (cells[1], int(cells[2]))
    for name in ("toc nodes", "Stephanus markers", "total sentences",
                 "median words/sentence", "max words/sentence"):
        if name not in counts:
            sys.exit(f"{path} has no '{name}' row")
    if bool(speakers) == (corpus in NARRATED):
        sys.exit(f"{path}: only a staged dialogue has a speaker table")
    return counts, speakers


def split_file(path):
    _, front, body = path.read_text(encoding="utf-8").split("---", 2)
    return dict(re.findall(r"^(\w+):\s*(.*)$", front, re.M)), body


def blocks_of(body):
    return [b.strip() for b in re.split(r"\n\s*\n", body) if b.strip()]


def speakers_of(body):
    return [w.strip() for w in re.findall(r"^@ (.+)$", body, re.M)]


def check_greek(directory, expected, counts, speakers, narrated):
    files = sorted(p.name for p in directory.glob("*.md"))
    structure, marks, hygiene = Gate("structure"), Gate("markers"), Gate("hygiene")
    speech, span = Gate("speakers"), Gate("span")

    for name in sorted(set(files) ^ set(expected)):
        structure.check(False, f"{'unexpected' if name in files else 'missing'} file {name}")

    markers, turns, divisions = [], Counter(), 0
    starts = [section_key(row[3]) for row in expected.values()]
    for name in (n for n in expected if n in files):
        position, label, depth, steph, container, opening = expected[name]
        front, body = split_file(directory / name)
        got = (
            front.get("position"),
            front.get("label", "").strip('"'),
            front.get("depth"),
            front.get("page_stephanus", "").strip('"'),
        )
        want = (str(position), label, str(depth), steph)
        structure.check(got == want, f"{name}: front matter {got} != {want}")

        found = MARKER.findall(body)
        markers += found

        hygiene.check(not re.search(r"(?<!\{)\{\{(?!\{)", body), f"{name}: secondary marker")
        hygiene.check("ʼ" not in body, f"{name}: U+02BC elision mark")
        hygiene.check(body.count("{") == body.count("}"), f"{name}: unbalanced braces")
        for m in FUSED.finditer(body):
            hygiene.check(False, f"{name}: fused punctuation …{body[max(0, m.start() - 15):m.end() + 10]!r}")

        blocks = [b for b in blocks_of(body) if not b.startswith("## ")]
        if container:
            structure.check(not blocks, f"{name}: a grouping heading carries text")
            continue
        divisions += 1
        speaks = bool(blocks) and blocks[0].startswith("@ ")
        if narrated:
            speech.check(not speakers_of(body), f"{name}: speaker line in a narrated dialogue")
        elif opening == "Sentence":
            speech.check(not speaks, f"{name}: opens inside a speech, so takes no speaker line")
        else:
            speech.check(speaks, f"{name}: does not open on a speaker")
        turns.update(speakers_of(body))

        span.check(bool(found), f"{name}: no marker, so the division is empty")
        keys = [section_key(m) for m in found]
        if keys and None not in keys:
            # A division may open partway through a section, whose marker is
            # then in the previous file, so its first marker may follow the
            # declared start but never precede it.
            following = starts[position] if position < len(starts) else None
            span.check(keys[0] >= starts[position - 1], f"{name}: starts before {steph}")
            span.check(following is None or keys[-1] <= following, f"{name}: runs past the next division")

    marks.check(len(markers) == counts["Stephanus markers"],
                f"{len(markers)} markers, expected {counts['Stephanus markers']}")
    for value in (v for v, n in Counter(markers).items() if n > 1):
        marks.check(False, f"{value} appears more than once")
    keys = [section_key(m) for m in markers]
    marks.check(None not in keys, "a marker is not a Stephanus section")
    if None not in keys:
        for a, b, name in zip(keys, keys[1:], markers[1:]):
            marks.check(a < b, f"{name} is out of order")

    want = {greek: n for greek, (_, n) in speakers.items()}
    speech.check(dict(turns) == want, f"turns {dict(turns)} != {want}")

    return all([
        structure.report(f"{len(files)} files"),
        marks.report(f"{len(markers)} markers"),
        hygiene.report("markup clean"),
        speech.report(f"{sum(turns.values())} turns, {len(turns)} speakers"),
        span.report(f"{divisions} divisions"),
    ])


def check_struct(path, expected, counts):
    gate = Gate("goldens")
    if not path.exists():
        gate.check(False, f"{path} is missing — run `just struct` first")
        return gate.report("")
    nodes = json.loads(path.read_text(encoding="utf-8"))["toc_nodes"]
    depths = [row[2] for row in expected.values()]
    gate.check([n["depth"] for n in nodes] == depths, "node depths differ from the contents list")
    for n in nodes:
        gate.check(n["depth"] == 0 or bool(n.get("parent_source_ref")), f"{n['path']}: no parent")

    sentences = [
        s for n in nodes for b in (n.get("content_blocks") or [])
        if b.get("block_type") not in ("speaker", "heading")
        for s in (b.get("sentences") or [])
    ]
    lengths = [len(s["text"].split()) for s in sentences]
    carried = sum(len(s.get("page_markers") or [])
                  for n in nodes for b in (n.get("content_blocks") or [])
                  for s in (b.get("sentences") or []))
    for name, got in (
        ("toc nodes", len(nodes)),
        ("Stephanus markers", carried),
        ("total sentences", len(lengths)),
        ("max words/sentence", max(lengths, default=0)),
    ):
        gate.check(got == counts[name], f"{name}: {got}, golden {counts[name]}")
    median = statistics.median(lengths) if lengths else 0
    golden = counts["median words/sentence"]
    gate.check(abs(median - golden) <= 1, f"median {median} words per sentence, golden {golden}")
    return gate.report(f"{len(lengths)} sentences, median {median:.0f}, max {max(lengths, default=0)}")


def check_translation(corpus, greek_dir, english_dir, speakers):
    narrated = corpus in NARRATED
    gate = Gate("translation")
    files = sorted(english_dir.glob("*.md")) if english_dir.is_dir() else []
    if not files:
        print("  translation  --   not written yet")
        return True
    names = {p.name for p in files}
    for p in greek_dir.glob("*.md"):
        gate.check(p.name in names, f"missing file {p.name}")

    english = {greek: name for greek, (name, _) in speakers.items()}
    for path in files:
        name = path.name
        if not (greek_dir / name).exists():
            gate.check(False, f"unexpected file {name}")
            continue
        greek_front, greek = split_file(greek_dir / name)
        front, body = split_file(path)
        gate.check(front == greek_front, f"{name}: front matter differs from the Greek")
        gate.check(re.findall(r"^## .*$", body, re.M) == re.findall(r"^## .*$", greek, re.M),
                   f"{name}: heading differs from the Greek")
        a, b = len(blocks_of(body)), len(blocks_of(greek))
        gate.check(a == b, f"{name}: {a} blocks, Greek has {b}")
        gate.check(MARKER.findall(body) == MARKER.findall(greek), f"{name}: markers differ")
        gate.check(speakers_of(body) == [english.get(w, w) for w in speakers_of(greek)],
                   f"{name}: speaker lines differ")
        for prefix, what in ((r"^[|+] ", "verse lines"), (r"\[\^", "footnote marks")):
            gate.check(len(re.findall(prefix, body, re.M)) == len(re.findall(prefix, greek, re.M)),
                       f"{name}: {what} differ in number")

        # The English splitter ends a sentence at `!` and `…`; the Greek one
        # does not, and Greek has no `!`.
        gate.check("!" not in body, f"{name}: exclamation mark")
        gate.check(body.count("…") == greek.count("…"), f"{name}: ellipsis count differs")
        # The splitter needs whitespace straight after the terminator, so a
        # closing mark in between silently merges two sentences. At the end of
        # a paragraph there is no second sentence to lose. The prose splitter
        # used for a narrated dialogue does see past closing quotes.
        swallows = r"[.?…][\]⟩]+\s(?=\S)" if narrated else r"[.?…][\"'”’)\]⟩]+\s(?=\S)"
        for m in re.finditer(swallows, body):
            gate.check(False, f"{name}: swallowed boundary …{body[max(0, m.start() - 25):m.end()]!r}")
        rate = 1000 * body.count('"') / max(len(body.split()), 1)
        gate.check(narrated or rate <= 20, f"{name}: {rate:.0f} quotation marks per 1,000 words")
        # Footnotes go through the same splitter, which knows no abbreviations.
        for note in re.findall(r"^\[\^[^\]]+\]:\s*(.+)$", body, re.M):
            gate.check(not ABBREVIATED.search(note), f"{name}: abbreviated citation {note[:50]!r}")
    # Only the parsed text shows this: taking out a `{{{ }}}` marker that
    # stood before a comma leaves the space in front of it.
    greek_nodes, english_nodes = parse_edition(corpus), parse_edition(corpus, translation=True)
    for greek_node, node in zip(greek_nodes, english_nodes):
        pairs = zip(greek_node["content_blocks"], node["content_blocks"])
        for k, (a, b) in enumerate(pairs, 1):
            n, m = len(a.get("sentences") or []), len(b.get("sentences") or [])
            gate.check(n == m, f"{node['source_ref']} block {k}: {m} sentences, Greek has {n}")
        for block in node["content_blocks"]:
            for sentence in block.get("sentences") or []:
                for m in SPACED.finditer(sentence["text"]):
                    around = sentence["text"][max(0, m.start() - 25):m.end() + 10]
                    gate.check(False, f"{node['source_ref']}: space before punctuation …{around!r}")
    return gate.report(f"{len(files)} files pair with the Greek")


def verify(corpus):
    print(f"{corpus}:")
    base = Path("assets") / corpus
    expected = expected_files(corpus)
    counts, speakers = load_golden(corpus)
    greek_dir = base / "curated/md_modernized"
    results = [
        check_greek(greek_dir, expected, counts, speakers, corpus in NARRATED),
        check_struct(base / "derived/output.json", expected, counts),
        check_translation(corpus, greek_dir, base / "curated/md_modernized_translated", speakers),
    ]
    print(f"{corpus}: {'all gates pass' if all(results) else 'FAILURES above'}\n")
    return all(results)


def main():
    corpora = sys.argv[1:]
    if not corpora:
        sys.exit("usage: plato_staged_verify.py <corpus> [<corpus> ...]")
    os.chdir(Path(__file__).resolve().parent.parent)
    return 0 if all([verify(c) for c in corpora]) else 1


if __name__ == "__main__":
    sys.exit(main())
