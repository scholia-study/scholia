"""Python port of the pipeline's sentence splitting for the Kant corpora.

Mirrors packages/common/src/sentences.rs (split_sentences_forced for German,
split_sentences_en_forced for English) and the markdown-to-plain step of
packages/md_prose_to_struct (html.rs md_to_plain, parse.rs strip_markers,
structure.rs build_block). Only the paths kant1 uses are ported: no
paren-protected, reference-protected, Greek or enumeration variants.

Text is carried as parallel lists: characters, a style bitmask per character,
and marker events (page markers, forced splits) at character offsets of the
final plain text.
"""

import re
from bisect import bisect_left, bisect_right
from dataclasses import dataclass, field

RUN_BREAK = "\u241e"
ESCAPED_PERIOD = "\\."

SPERR, BOLD, LATIN = 1, 2, 4

FOOTNOTE_REF_RE = re.compile(r"\[\^([^\]]+)\]")
SPERR_RE = re.compile(r"\*\*\*([^*]+)\*\*\*")
BOLD_RE = re.compile(r"\*\*([^*]+)\*\*")
EMPH_RE = re.compile(r"_([^_]+)_")
ITALIC_TAG_RE = re.compile(r"<i>([^<]*)</i>")
MARGIN_TOKEN_RE = re.compile(r"\{\{\$m\s+`([^`]*)`\}\}")
AA_MARKER_RE = re.compile(
    r"\{\{\{\s*([A-Za-z]+ [0-9]+:[0-9]+|[0-9]+\.[0-9]+|[0-9]+[a-z]?|[IVXLCDM]+)\s*\}\}\}"
)
B_MARKER_RE = re.compile(r"\{\{\s*([^}]+?)\s*\}\}")
ANY_MARKER_RE = re.compile(r"\{\{\{?\s*[^}]+?\s*\}?\}\}")

SPLIT_RE = re.compile(
    r"[.!?][)»\u00ab\"\u201c\u201d\u201e\u201f]*\s+(?:\u2014\s+)?(?:[A-ZÄÖÜ»\u201e\u201c\"(])"
)

SINGLE_ABBREVS_DE = [
    "bzw.", "usf.", "usw.", "vgl.", "sog.", "evtl.", "bes.", "Anm.", "Bd.",
    "Kap.", "Nr.", "St.", "Dr.", "Fr.", "Hr.", "Hofr.", " v.", "gl.", "Prof.",
    "Sr.", "Ew.", "Königl.", "Hochfürstl.", "Hochgräfl.", "transz.",
    "transsc.", "transc.", "transſc.", "transsz.", "transſz.", "transſcend.",
    "transscend.", "Äſthet.", "Ästhet.", "Äſth.", "Ästh.", "Log.", "log.",
    "Metaph.", "metaph.", "Metaphys.", "Beweisgr.", "Abschn.", "Hauptst.",
    "Vol.", "Sect.", "Wissensch.", "Wiſſenſch.", "Uebers.", "resp.", "lect.",
    "philos.", " s.", "(s.", " ſ.", "(ſ.",
]

MULTI_ABBREV_DE = [
    r"d\.\s*i\.", r"d\.\s*h\.", r"z\.\s*B\.", r"z\.\s*E\.", r"u\.\s*dgl\.",
    r"r\.\s*V\.", r"u\.\s*a\.", r"a\.\s*a\.", r"u\.\s*ö\.", r"s\.\s*o\.",
    r"s\.\s*u\.", r"o\.\s*ä\.", r"vor\.\s*Anm\.", r"vorherg\.\s*Anm\.",
    r"folg\.\s*Anm", r"betreff\.\s*Anm\.", r"rein\.\s*Vern\.",
    r"\d\.\s*(März|Maͤrz|Jul\.)",
]

SINGLE_ABBREVS_EN = [
    "Mr.", "Mrs.", "Ms.", "Dr.", "Prof.", "Rev.", "St.", "Jr.", "Sr.", "vs.",
    "Vol.", "No.", "Gen.", "Gov.", "Sgt.", "Corp.", "Inc.", "Ltd.", "Jan.",
    "Feb.", "Mar.", "Apr.", "Aug.", "Sept.", "Oct.", "Nov.", "Dec.",
    "Transc.", "transc.", "Aesth.", "aesth.", "Log.", "log.", "Metaph.",
    "metaph.", "Metaphys.", "metaphys.", "Sect.", "sect.", "Chap.", "chap.",
    "Introd.", "introd.", "Pref.", "pref.", " s.", "lect.", "philos.",
]

MULTI_ABBREV_EN = [r"\be\.?\s*g\.", r"\bi\.?\s*e\.", r"\bc\.?\s*f\."]

INITIAL_RE = re.compile(r"\b[A-ZÄÖÜ]\.\s*\Z")
NUMBERED_LABEL_RE = re.compile(r"^\d{1,2}(st|nd|r?d|th)?\.\s*\Z")
ROMAN_LABEL_RE = re.compile(r"^[IVXLCDM]{1,5}\.\s*\Z")
SECTION_LABEL_RE = re.compile(r"§\s*\d{1,2}\.\s*\Z")
ORDINAL_NUM_RE = re.compile(r"\b\d{1,3}\.\Z")
ORDINAL_REF_NOUN_RE = re.compile(r"^(Chapters?\b|Cha\.|Psalms?\b|Epistles?\b|Elders\b)")


@dataclass
class Rich:
    text: str
    style: list
    forced: list = field(default_factory=list)
    markers: list = field(default_factory=list)


def _sub(text, style, regex, add):
    out_t, out_s, last = [], [], 0
    for m in regex.finditer(text):
        out_t.append(text[last : m.start()])
        out_s.extend(style[last : m.start()])
        inner = m.group(1)
        out_t.append(inner)
        out_s.extend(s | add for s in style[m.start(1) : m.end(1)])
        last = m.end()
    out_t.append(text[last:])
    out_s.extend(style[last:])
    return "".join(out_t), out_s


def _drop(text, style, regex):
    out_t, out_s, last = [], [], 0
    for m in regex.finditer(text):
        out_t.append(text[last : m.start()])
        out_s.extend(style[last : m.start()])
        last = m.end()
    out_t.append(text[last:])
    out_s.extend(style[last:])
    return "".join(out_t), out_s


def md_to_rich(md):
    """md_to_plain with per-character styles, then marker and `|||` removal."""
    text = MARGIN_TOKEN_RE.sub("", md)
    style = [0] * len(text)
    text, style = _drop(text, style, FOOTNOTE_REF_RE)
    text, style = _sub(text, style, SPERR_RE, SPERR)
    text, style = _sub(text, style, BOLD_RE, BOLD)
    text, style = _sub(text, style, EMPH_RE, LATIN)
    text, style = _sub(text, style, ITALIC_TAG_RE, LATIN)
    return _strip_events(text, style)


_EVENT_RE = re.compile(r"\|\|\||\{\{\{?\s*[^}]+?\s*\}?\}\}")


def _strip_events(text, style):
    out_t, out_s, markers, forced = [], [], [], []
    n_out = 0
    last = 0
    for m in _EVENT_RE.finditer(text):
        seg = text[last : m.start()]
        out_t.append(seg)
        out_s.extend(style[last : m.start()])
        n_out += len(seg)
        last = m.end()
        raw = m.group()
        if raw == "|||":
            forced.append(n_out)
            continue
        aa = AA_MARKER_RE.fullmatch(raw)
        if aa:
            markers.append((n_out, "aa", aa.group(1)))
        else:
            b = B_MARKER_RE.fullmatch(raw)
            if b:
                markers.append((n_out, "b", b.group(1)))
        if text[last : last + 1] == " ":
            last += 1
    seg = text[last:]
    out_t.append(seg)
    out_s.extend(style[last:])
    return Rich("".join(out_t), out_s, forced, markers)


def _byte_offsets(text):
    offs, n = [], 0
    for ch in text:
        offs.append(n)
        n += len(ch.encode())
    offs.append(n)
    return offs


def _is_multi_abbrev(text, offs, match_start, patterns):
    ms = offs[match_start]
    wb, we = max(0, ms - 10), min(offs[-1], ms + 15)
    first = bisect_right(offs, wb) - 1
    last = bisect_left(offs, we)
    window = text[first:last]
    base = offs[first]
    for pat in patterns:
        m = pat.search(window)
        if m:
            start = base + len(window[: m.start()].encode())
            end = base + len(window[: m.end()].encode())
            if start <= ms < end:
                return True
    return False


_MULTI_CACHE = {}


def _compiled(patterns):
    key = tuple(patterns)
    if key not in _MULTI_CACHE:
        _MULTI_CACHE[key] = [re.compile(p) for p in patterns]
    return _MULTI_CACHE[key]


def find_split_positions(text, single_abbrevs, multi_patterns):
    multi = _compiled(multi_patterns)
    offs = None
    positions = []
    for m in SPLIT_RE.finditer(text):
        matched = m.group()
        ws_start = next(i for i, c in enumerate(matched) if c.isspace())
        after_ws = next(i for i, c in enumerate(matched[ws_start:]) if not c.isspace())
        split_pos = m.start() + ws_start + after_ws
        preceding = text[: m.start() + ws_start]
        trimmed = preceding.rstrip()
        skip = False
        for ab in single_abbrevs:
            if trimmed.endswith(ab):
                head = trimmed[: len(trimmed) - len(ab)]
                if not ab[0].isalpha() or not (head and head[-1].isalpha()):
                    skip = True
                    break
        if skip:
            continue
        if offs is None:
            offs = _byte_offsets(text)
        if _is_multi_abbrev(text, offs, m.start(), multi):
            continue
        if INITIAL_RE.search(preceding):
            continue
        if NUMBERED_LABEL_RE.match(preceding):
            continue
        if ROMAN_LABEL_RE.match(preceding):
            continue
        if SECTION_LABEL_RE.search(preceding):
            continue
        if ORDINAL_NUM_RE.search(trimmed) and ORDINAL_REF_NOUN_RE.match(text[split_pos:]):
            continue
        positions.append(split_pos)
    return positions


def _terminal_period(text, pos):
    before = text[:pos].rstrip().rstrip("\u2014\u2013").rstrip()
    before = before.rstrip(")»«\"„‟“”")
    return len(before) - 1 if before.endswith(".") else None


def _positions(text, forced, lang):
    if lang == "en":
        pos = find_split_positions(text, SINGLE_ABBREVS_EN, MULTI_ABBREV_EN)
    else:
        pos = find_split_positions(text, SINGLE_ABBREVS_DE, MULTI_ABBREV_DE)
    return sorted(set(pos) | set(forced))


def split_spans(text, forced=(), lang="de"):
    """Sentence (start, end) character spans, trimmed, empties dropped."""
    if not text:
        return []
    if ESCAPED_PERIOD not in text:
        positions = _positions(text, list(forced), lang)
        return _spans(text, positions)
    plain = text.replace(ESCAPED_PERIOD, ".")
    escaped = [i - k for k, i in enumerate(_find_all(text, ESCAPED_PERIOD))]
    fplain = [p - text[:p].count(ESCAPED_PERIOD) for p in forced]
    suppressed = set()
    kept = []
    for p in _positions(plain, fplain, lang):
        if p in fplain:
            kept.append(p)
            continue
        q = _terminal_period(plain, p)
        if q is not None and q in escaped:
            suppressed.add(q)
            continue
        kept.append(p)
    stale = [q for q in escaped if q not in suppressed]
    if stale:
        raise ValueError(f"stale escape `\\.` after ...{plain[max(0, stale[0] - 40):stale[0]]}")
    return _spans(plain, kept)


def _find_all(text, sub):
    out, i = [], text.find(sub)
    while i != -1:
        out.append(i)
        i = text.find(sub, i + 1)
    return out


def _spans(text, positions):
    if not positions:
        return [(0, len(text))]
    bounds = [0] + list(positions) + [len(text)]
    spans = []
    for a, b in zip(bounds, bounds[1:]):
        seg = text[a:b]
        lead = len(seg) - len(seg.lstrip())
        trail = len(seg) - len(seg.rstrip())
        if lead == len(seg):
            continue
        spans.append((a + lead, b - trail))
    return spans


@dataclass
class Sentence:
    text: str
    style: list
    page_aa: str
    page_b: str
    starts_block: bool
    ends_block: bool
    run_start: bool = False


def split_rich(rich, lang="de", page_aa="", page_b=""):
    """Split a rich block; RUN_BREAK is a forced split kept as a sentinel."""
    text, style = rich.text, rich.style
    forced = list(rich.forced)
    forced += [i for i, c in enumerate(text) if c == RUN_BREAK]
    markers = sorted(rich.markers)
    spans = split_spans(text, forced, lang)
    if ESCAPED_PERIOD in text:
        shift = lambda p: p - text[:p].count(ESCAPED_PERIOD)
        text_plain = text.replace(ESCAPED_PERIOD, ".")
        style = _unescape_style(text, style)
        markers = [(shift(o), k, v) for o, k, v in markers]
    sentences = []
    mi = 0
    cur_aa, cur_b = page_aa, page_b
    for n, (a, b) in enumerate(spans):
        while mi < len(markers) and markers[mi][0] <= a:
            if markers[mi][1] == "aa":
                cur_aa = markers[mi][2]
            else:
                cur_b = markers[mi][2]
            mi += 1
        seg = (text_plain if ESCAPED_PERIOD in text else text)[a:b]
        sty = style[a:b]
        run = seg.startswith(RUN_BREAK)
        if run:
            seg, sty = seg[1:], sty[1:]
        sentences.append(
            Sentence(seg, sty, cur_aa, cur_b, n == 0, n == len(spans) - 1, run)
        )
        inner_aa, inner_b = cur_aa, cur_b
        k = mi
        while k < len(markers) and markers[k][0] < b:
            if markers[k][1] == "aa":
                inner_aa = markers[k][2]
            else:
                inner_b = markers[k][2]
            k += 1
        cur_aa, cur_b = inner_aa, inner_b
        mi = k
    while mi < len(markers):
        if markers[mi][1] == "aa":
            cur_aa = markers[mi][2]
        else:
            cur_b = markers[mi][2]
        mi += 1
    return sentences, cur_aa, cur_b


def _unescape_style(text, style):
    out, i = [], 0
    while i < len(text):
        if text.startswith(ESCAPED_PERIOD, i):
            out.append(style[i + 1])
            i += 2
        else:
            out.append(style[i])
            i += 1
    return out
