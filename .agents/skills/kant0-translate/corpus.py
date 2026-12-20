"""Read a curated markdown directory into sentences with stable positions.

A position is (file stem, block, sentence). `block` is the index among the
file's non-footnote blocks (the pipeline's `position`), or `f<k>` for the
k-th footnote definition of the file. Headings, paragraphs, remarks, figures
and separators all count as blocks, so positions agree with the struct JSON.
"""

import re
from dataclasses import dataclass
from pathlib import Path

from sentsplit import RUN_BREAK, md_to_rich, split_rich

FOOTNOTE_START_RE = re.compile(r"^\[\^([^\]]+)\]:\s*(.*)$")
FIGCAPTION_RE = re.compile(r"(?s)<figcaption[^>]*>(.*?)</figcaption>")
HTML_TAG_RE = re.compile(r"<[^>]+>")


@dataclass
class Sent:
    file: str
    block: str
    index: int
    kind: str
    text: str
    style: list
    page_aa: str
    page_b: str
    starts_block: bool
    ends_block: bool

    @property
    def key(self):
        return (self.file, self.block, self.index)


def strip_front_matter(raw):
    lines = raw.split("\n")
    if lines and lines[0].strip() == "---":
        for i in range(1, len(lines)):
            if lines[i].strip() == "---":
                return "\n".join(lines[i + 1 :])
    return raw


def parse_blocks(body, detail=False):
    """Mirror of parse.rs parse_blocks: (kind, text) in file order.

    With `detail`, a third item: a footnote's label, a figure's raw lines, a separator's line."""
    lines = body.split("\n")
    blocks = []
    i = 0
    in_remark = False
    while i < len(lines):
        line = lines[i].strip()
        if not line:
            i += 1
            continue
        if line == "::: remark":
            in_remark = True
            i += 1
            continue
        if line == ":::":
            in_remark = False
            i += 1
            continue
        fm = FOOTNOTE_START_RE.match(line)
        if fm:
            text = fm.group(2).strip()
            i += 1
            while i < len(lines):
                nxt = lines[i].strip()
                if not nxt or FOOTNOTE_START_RE.match(nxt):
                    break
                text += " " + nxt
                i += 1
            blocks.append(("footnote", text, fm.group(1)))
            continue
        if line.startswith("<figure"):
            fig = []
            while i < len(lines):
                fig.append(lines[i])
                done = "</figure>" in lines[i]
                i += 1
                if done:
                    break
            blocks.append(("figure", figure_caption("\n".join(fig)), "\n".join(fig)))
            continue
        if line in ("---", "***"):
            blocks.append(("separator", "", line))
            i += 1
            continue
        if line.startswith("## "):
            blocks.append(("heading", line[3:], None))
            i += 1
            continue
        para = [_run_marker(line)]
        i += 1
        while i < len(lines):
            nxt = lines[i].strip()
            if not nxt or nxt.startswith("## ") or nxt == ":::":
                break
            if FOOTNOTE_START_RE.match(nxt):
                break
            para.append(_run_marker(nxt))
            i += 1
        blocks.append(("remark" if in_remark else "paragraph", " ".join(para), None))
    return blocks if detail else [b[:2] for b in blocks]


def figure_caption(html):
    m = FIGCAPTION_RE.search(html)
    if not m:
        return ""
    return " ".join(HTML_TAG_RE.sub(" ", m.group(1)).split())


def _run_marker(line):
    return RUN_BREAK + line[2:] if line.startswith("+ ") else line


def read_file(path, lang, page_aa="", page_b=""):
    """Sentences of one file plus carried page state and block summary."""
    stem = Path(path).stem
    body = strip_front_matter(Path(path).read_text(encoding="utf-8"))
    blocks = parse_blocks(body)
    sents = []
    summary = []
    pos = 0
    fn_k = 0
    for kind, text in blocks:
        if kind == "footnote":
            label = f"f{fn_k}"
            fn_k += 1
        else:
            label = str(pos)
            pos += 1
        if kind == "separator" or (kind == "figure" and not text):
            summary.append((label, kind, 0))
            continue
        rich = md_to_rich(text)
        parts, page_aa, page_b = split_rich(rich, lang, page_aa, page_b)
        out_kind = {"remark": "body", "paragraph": "body"}.get(kind, kind)
        for n, p in enumerate(parts):
            sents.append(
                Sent(stem, label, n, out_kind, p.text, p.style, p.page_aa,
                     p.page_b, p.starts_block, p.ends_block)
            )
        summary.append((label, kind, len(parts)))
    return sents, summary, page_aa, page_b


def read_dir(directory, lang):
    """All files of a layer, in file-name order. Returns (sents, summaries)."""
    sents, summaries = [], {}
    page_aa = page_b = ""
    for path in sorted(Path(directory).glob("*.md")):
        if not re.match(r"\d{3}_", path.name) or path.name.startswith("000_toc"):
            continue
        s, summ, page_aa, page_b = read_file(path, lang, page_aa, page_b)
        sents.extend(s)
        summaries[path.stem] = summ
    return sents, summaries
