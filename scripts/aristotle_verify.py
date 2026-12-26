#!/usr/bin/env python3
"""Verify a work of Aristotle: its curated Greek and, when it exists, its English.

    python3 scripts/aristotle_verify.py <corpus>

What the corpus is expected to contain is data in `assets/<corpus>/GOLDEN.md`.
The contents list is read from `packages/common/src/<corpus>/toc.rs` as TEXT, not
through the crate, so a converter and `common` regressing together still have to
get past this file. While only the first books are published, the list may run on
past the last file.

Gates:
  structure    every contents entry has its file, with matching front matter
  markers      the expected number, each once, strictly ascending; each
               chapter stays inside its own lines; no fifth line is missing
  hygiene      no `{{ }}` marker, no U+02BC, no dagger, no fused punctuation
  goldens      the parsed Greek has the expected sentences and markers
  translation  front matter, headings, blocks, verse lines, brackets and markers
               pair with the Greek, sentence by sentence as the importer sees it
"""

import json
import os
import re
import statistics
import sys
from collections import Counter
from itertools import pairwise
from pathlib import Path

from plato_staged_structs import parse_edition
from plato_staged_verify import FUSED, MARKER, SPACED, Gate, blocks_of, slugify, split_file

ENTRY = re.compile(
    r'FlatEntry \{\s*bekker: "([^"]+)",\s*depth: (\d+),\s*label: "((?:[^"\\]|\\.)*)"')
BEKKER = re.compile(r"(\d+)([ab])(\d+)$")
SWALLOWED = re.compile(r"[.?][\]⟩)]+\s(?=[A-Z])")
# In the English a second one may stand before a bracket, where the splitter needs it.
FORCED_END = r"\|\|\|(?!(?:\{\{\{ \w+ \}\}\} )?[\[⟨])"
LAST_LINE = 25  # every Bekker column of the Ethics has at least this many lines


def line_key(ref):
    m = BEKKER.match(ref)
    return (int(m[1]), m[2], int(m[3])) if m else None


def expected_files(corpus):
    source = Path(f"packages/common/src/{corpus}/toc.rs").read_text(encoding="utf-8")
    entries = ENTRY.findall(source)
    if len(entries) != source.count("FlatEntry {") - source.count("struct FlatEntry {"):
        sys.exit(f"{corpus}: could not read every entry of the contents list")
    files, book = {}, None
    for i, (bekker, depth, label) in enumerate(entries, 1):
        if depth == "0":
            book = slugify(label).replace("book_", "bk_", 1)
            name = f"{i:03}_{book}.md"
        else:
            name = f"{i:03}_{book}_{slugify(label)}.md"
        files[name] = (str(i), label, depth, bekker)
    return files


def load_golden(corpus):
    rows = re.findall(r"^\| ([^|]+?) \| (\d+) \|$",
                      Path(f"assets/{corpus}/GOLDEN.md").read_text(encoding="utf-8"), re.M)
    return {name: int(n) for name, n in rows}


def load_absent_lines(corpus):
    """Fifth lines Bekker's page does not have, listed in GOLDEN.md."""
    m = re.search(r"^Absent lines: (.+)$",
                  Path(f"assets/{corpus}/GOLDEN.md").read_text(encoding="utf-8"), re.M)
    return set(m[1].split(", ")) if m else set()


def missing_fifths(keys):
    """Fifth lines the markers skip. A column's last ones are not counted, since
    columns differ in length."""
    present = set(keys)
    for (page, side, _), last in {k[:2] + (0,): k for k in keys}.items():
        first_column = (page, side) == keys[0][:2]
        final_column = (page, side) == keys[-1][:2]
        start = keys[0][2] if first_column else 1
        end = last[2] if final_column else LAST_LINE
        for line in range(5, end + 1, 5):
            if line >= start and (page, side, line) not in present:
                yield f"{page}{side}{line}"


def check_greek(directory, expected, golden, absent):
    structure, marks, hygiene = Gate("structure"), Gate("markers"), Gate("hygiene")
    files = sorted(p.name for p in directory.glob("*.md"))
    published = list(expected)[: len(files)]
    for name in sorted(set(files) ^ set(published)):
        structure.check(False, f"{'unexpected' if name in files else 'missing'} file {name}")

    markers = []
    starts = [line_key(row[3]) for row in expected.values()]
    for i, name in enumerate(n for n in published if n in files):
        position, label, depth, bekker = expected[name]
        front, body = split_file(directory / name)
        got = tuple(front.get(k, "").strip('"') for k in ("position", "label", "depth", "page_bekker"))
        structure.check(got == (position, label, depth, bekker), f"{name}: front matter {got}")
        structure.check(re.findall(r"^#+ .*$", body, re.M) == [f"## {label}"], f"{name}: heading")

        text = [b for b in blocks_of(body) if not b.startswith("## ")]
        found = [line_key(m) for m in MARKER.findall(body)]
        markers += found
        structure.check(bool(text) == (depth == "1"), f"{name}: a book heading has no text, a chapter has some")
        marks.check(None not in found, f"{name}: a marker is not a Bekker line")
        if found and None not in found:
            marks.check(found[0] >= starts[i], f"{name}: starts before {bekker}")
            marks.check(i + 1 >= len(starts) or found[-1] <= starts[i + 1],
                        f"{name}: runs past the next chapter")

        hygiene.check(not re.search(r"(?<!\{)\{\{(?!\{)", body), f"{name}: secondary marker")
        hygiene.check(not re.search("[ʼ†]", body), f"{name}: U+02BC or a dagger")
        hygiene.check(all(body.count(a) == body.count(b) for a, b in ("{}", "[]", "⟨⟩", "()")),
                      f"{name}: unbalanced brackets")
        for m in FUSED.finditer(body):
            hygiene.check(False, f"{name}: fused punctuation …{body[max(0, m.start() - 15):m.end() + 10]!r}")

    marks.check(len(markers) == golden["Bekker markers"],
                f"{len(markers)} markers, expected {golden['Bekker markers']}")
    if None not in markers:
        for a, b in pairwise(markers):
            marks.check(a < b, f"{b[0]}{b[1]}{b[2]} does not follow {a[0]}{a[1]}{a[2]}")
        missing = set(missing_fifths(markers))
        for ref in sorted(missing - absent):
            marks.check(False, f"no marker for {ref}")
        for ref in sorted(absent - missing):
            marks.check(False, f"{ref} is marked, but GOLDEN.md lists it as absent")
    return all([structure.report(f"{len(files)} of {len(expected)} files"),
                marks.report(f"{len(markers)} markers"),
                hygiene.report("markup clean")])


def check_struct(nodes, golden):
    gate = Gate("goldens")
    sentences = [s for n in nodes for b in n["content_blocks"]
                 if b["block_type"] != "heading" for s in b["sentences"]]
    lengths = [len(s["text"].split()) for s in sentences]
    for name, got in (
        ("toc nodes", len(nodes)),
        ("Bekker markers", sum(len(s.get("page_markers") or []) for s in sentences)),
        ("total sentences", len(sentences)),
        ("median words/sentence", int(statistics.median(lengths))),
        ("max words/sentence", max(lengths)),
    ):
        gate.check(got == golden[name], f"{name}: {got}, golden {golden[name]}")
    return gate.report(f"{len(sentences)} sentences, the longest {max(lengths)} words")


def refs(sentence):
    return [m["ref_value"] for m in sentence.get("page_markers") or []]


def check_translation(corpus, greek_nodes, greek_dir, english_dir):
    files = sorted(english_dir.glob("*.md")) if english_dir.is_dir() else []
    if not files:
        print("  translation  --   not written yet")
        return True
    gate = Gate("translation")
    for name in sorted({p.name for p in files} ^ {p.name for p in greek_dir.glob("*.md")}):
        gate.check(False, f"{name} stands in only one edition")
    if gate.problems:
        return gate.report("")

    for path in files:
        name = path.name
        greek_front, greek = split_file(greek_dir / name)
        front, body = split_file(path)
        gate.check(front == greek_front, f"{name}: front matter differs")
        for pattern, what in ((r"^## .*$", "heading"), (r"^\+ ", "verse lines")):
            gate.check(Counter(re.findall(pattern, body, re.M)) == Counter(re.findall(pattern, greek, re.M)),
                       f"{name}: {what} differ")
        # English may need one more: "the line C." is not split without it.
        gate.check(len(re.findall(FORCED_END, body)) >= len(re.findall(FORCED_END, greek)),
                   f"{name}: a forced sentence end is missing")
        for a, b in ("[]", "⟨⟩"):
            # A bracketed article or particle may have no English word to carry it.
            gate.check(body.count(a) == body.count(b) and body.count(a) <= greek.count(a),
                       f"{name}: {a}{b} do not pair with the Greek")
        for m in re.finditer(r"[!†“”‘’]", body):
            gate.check(False, f"{name}: {m[0]!r} in …{body[max(0, m.start() - 25):m.end()]!r}")
        gate.check(body.count("…") == greek.count("…"), f"{name}: … differs from the Greek")
        for m in SWALLOWED.finditer(body):
            gate.check(False, f"{name}: swallowed boundary …{body[max(0, m.start() - 25):m.end()]!r}")

    count = 0
    for greek_node, node in zip(greek_nodes, parse_edition(corpus, translation=True), strict=True):
        where = node["source_ref"]
        a, b = greek_node["content_blocks"], node["content_blocks"]
        gate.check(len(a) == len(b), f"{where}: {len(b)} blocks, Greek has {len(a)}")
        for k, (x, y) in enumerate(zip(a, b)):
            gate.check(len(x["sentences"]) == len(y["sentences"]),
                       f"{where} block {k}: {len(y['sentences'])} sentences, Greek has {len(x['sentences'])}")
            for s, t in zip(x["sentences"], y["sentences"]):
                count += 1
                gate.check(refs(s) == refs(t), f"{where}: markers {refs(t)}, Greek has {refs(s)}")
                if m := SPACED.search(t["text"]):
                    gate.check(False, f"{where}: space before punctuation …{t['text'][max(0, m.start() - 25):m.end() + 10]!r}")
    return gate.report(f"{len(files)} files, {count} sentences pair with the Greek")


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: aristotle_verify.py <corpus>")
    os.chdir(Path(__file__).resolve().parent.parent)
    corpus = sys.argv[1]
    print(f"{corpus}:")
    base = Path("assets") / corpus
    greek_dir = base / "curated/md_modernized"
    golden = load_golden(corpus)
    nodes = parse_edition(corpus)
    built = base / "derived/output.json"
    current = built.exists() and json.loads(built.read_text(encoding="utf-8"))["toc_nodes"] == nodes
    if not current:
        print(f"  note: {built} is out of date; run `just struct {corpus}` before an import")
    ok = all([check_greek(greek_dir, expected_files(corpus), golden,
                          load_absent_lines(corpus)),
              check_struct(nodes, golden),
              check_translation(corpus, nodes, greek_dir, base / "curated/md_modernized_translated")])
    print(f"{corpus}: {'all gates pass' if ok else 'FAILURES above'}")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
