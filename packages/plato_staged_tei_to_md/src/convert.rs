//! Tree → markdown rendering. Two mutually recursive renderers plus a
//! turn-aware finisher, mirroring `plato1_tei_to_md::convert` (same milestone,
//! bracket, and quote-report handling) but built around speech turns instead
//! of reconstructed prose paragraphs:
//!
//! - [`render_block`] walks block-level content. `div`/`p`/`cit` are
//!   transparent wrappers; `l`/`add`/`del`/`gap`/`milestone` produce
//!   [`Piece`]s; `bibl` and `quote`/`q` have report side effects; `said`
//!   additionally opens a [`Piece::TurnStart`] (unless `rend="merge"`, which
//!   folds its content into the turn already open) and `label` is dropped
//!   entirely — Burnet's ΣΩ./ΚΑΛ. abbreviations never reach the markdown.
//! - [`render_inline`] walks the text-only content of `<l>`, `<add>` and
//!   `<del>` — the only elements confirmed to nest inside them (an ellipsis
//!   gap inside a verse line) — and returns a plain `String`.

use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::xml::Node;

#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    Prose(String),
    /// One `<l>`, rendered but not yet whitespace-collapsed or `| `-prefixed.
    Line(String),
    /// An `ed="P" unit="para"` milestone: a paragraph break hint.
    ParaBreak,
    /// Where a speech inside a narrated dialogue begins or ends. The source
    /// marks these even where it lost Burnet's dash between two of them.
    SpeechEdge {
        opens: bool,
    },
    /// A genuine (non-merge) `<said>`: the speaker line a division renderer
    /// must emit before the pieces that follow, up to the next `TurnStart`.
    TurnStart {
        speaker: String,
        said_index: usize,
        section: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuoteKind {
    Verse,
    Prose,
    Q,
}

impl QuoteKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            QuoteKind::Verse => "verse",
            QuoteKind::Prose => "prose",
            QuoteKind::Q => "q",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ReportRow {
    pub stephanus: String,
    pub kind: QuoteKind,
    pub perseus_bibl: String,
    pub greek_text: String,
}

#[derive(Default)]
pub struct Ctx {
    /// One voice tells the whole dialogue, so `<said>` starts no speaker line.
    pub narrated: bool,
    pub current_stephanus: Option<String>,
    pub report: Vec<ReportRow>,
    pub said_index: usize,
    /// (section, element, text) for every `<sic>` and `<corr>`: readings Perseus
    /// itself doubted, which the reviewer must rule on.
    pub doubted: Vec<(String, String, String)>,
    last_report_idx: Option<usize>,
    said_depth: usize,
    opening_book: bool,
}

static WS_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

pub fn collapse_ws(s: &str) -> String {
    WS_RE.replace_all(s, " ").to_string()
}

/// `{{{ 447a }}}`, built by concatenation rather than `format!`'s brace
/// escaping so the literal token is easy to eyeball here.
pub fn marker_text(n: &str) -> String {
    let mut s = String::from("{{{ ");
    s.push_str(n);
    s.push_str(" }}}");
    s
}

/// The value inside a piece's text if it is exactly one marker token, e.g.
/// `marker_value("{{{ 447a }}}") == Some("447a")`.
static MARKER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{\{\{[^}]*\}\}\}").unwrap());

pub fn marker_value(s: &str) -> Option<&str> {
    s.strip_prefix("{{{ ")?.strip_suffix(" }}}")
}

/// A line with every `{{{ ... }}}` token removed. Used by the self-check word
/// count, which has no interest in Stephanus markers.
pub fn marker_free(line: &str) -> String {
    MARKER_RE.replace_all(line, "").to_string()
}

static SECTION_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+[a-e]$").unwrap());

enum MilestoneKind {
    /// A printed page or, in the *Apology*, one of its three speeches. The
    /// section markers and the contents list already carry both.
    Redundant,
    Para,
    Section(String),
}

fn milestone_kind(attrs: &HashMap<String, String>) -> MilestoneKind {
    let unit = attrs.get("unit").map(String::as_str);
    let resp = attrs.get("resp").map(String::as_str);
    let ed = attrs.get("ed").map(String::as_str);
    match (unit, resp, ed) {
        (Some("page" | "speech"), _, _) => MilestoneKind::Redundant,
        (Some("para"), _, Some("P")) => MilestoneKind::Para,
        (Some("section"), None, _)
            if attrs.get("n").map(String::as_str) == Some("imbedded dialogue") =>
        {
            MilestoneKind::Para
        }
        (Some("section"), None | Some("Stephanus"), _) => {
            let n = attrs
                .get("n")
                .unwrap_or_else(|| panic!("section milestone missing n attribute"));
            assert!(SECTION_RE.is_match(n), "not a Stephanus section: {n:?}");
            MilestoneKind::Section(n.clone())
        }
        other => panic!("unexpected <milestone> shape: unit/resp/ed = {other:?}"),
    }
}

fn validate_gap(attrs: &HashMap<String, String>) {
    if attrs.get("reason").map(String::as_str) != Some("lost") {
        panic!(
            "unexpected <gap> reason: {:?} (only \"lost\" is handled)",
            attrs.get("reason")
        );
    }
}

fn validate_div_shape(attrs: &HashMap<String, String>) {
    let t = attrs.get("type").map(String::as_str);
    let subtype = attrs.get("subtype").map(String::as_str);
    let resp = attrs.get("resp").map(String::as_str);
    match (t, subtype, resp) {
        (Some("edition"), None, None) => {}
        (Some("textpart"), Some("section"), Some("perseus")) => {}
        (Some("textpart"), Some("letter" | "book"), None) => {}
        other => panic!("unexpected <div> shape: type/subtype/resp = {other:?}"),
    }
}

/// Removes the books after `last`. The one named must be in the source.
pub fn drop_books_after(nodes: &mut Vec<Node>, last: u32) -> Result<(), String> {
    let mut found = false;
    keep_books(nodes, last, &mut found)?;
    found
        .then_some(())
        .ok_or_else(|| format!("the source has no book {last}"))
}

fn keep_books(nodes: &mut Vec<Node>, last: u32, found: &mut bool) -> Result<(), String> {
    let mut kept = Vec::with_capacity(nodes.len());
    for mut node in nodes.drain(..) {
        if let Node::Element {
            name,
            attrs,
            children,
        } = &mut node
            && name == "div"
        {
            if attrs.get("subtype").map(String::as_str) == Some("book") {
                let n = attrs.get("n").map_or("", String::as_str);
                let n: u32 = n
                    .parse()
                    .map_err(|_| format!("book with the number {n:?}"))?;
                *found |= n == last;
                if n > last {
                    continue;
                }
            } else {
                keep_books(children, last, found)?;
            }
        }
        kept.push(node);
    }
    *nodes = kept;
    Ok(())
}

/// Concatenates every descendant text node verbatim, ignoring markup. Used
/// only to build the quotations report's `greek_text` preview, never for
/// body output.
pub fn plain_text(node: &Node) -> String {
    match node {
        Node::Text(s) => s.clone(),
        Node::Element { children, .. } => children.iter().map(plain_text).collect(),
    }
}

fn truncate80(s: &str) -> String {
    s.chars().take(80).collect()
}

/// Text-only rendering for `<l>`, `<add>` and `<del>` content.
pub fn render_inline(nodes: &[Node], ctx: &mut Ctx) -> String {
    let mut out = String::new();
    for node in nodes {
        match node {
            Node::Text(s) => out.push_str(s),
            Node::Element {
                name,
                attrs,
                children,
            } => match name.as_str() {
                "milestone" => match milestone_kind(attrs) {
                    MilestoneKind::Redundant | MilestoneKind::Para => {}
                    MilestoneKind::Section(n) => {
                        ctx.current_stephanus = Some(n.clone());
                        out.push_str(&marker_text(&n));
                    }
                },
                "gap" => {
                    validate_gap(attrs);
                    out.push('…');
                }
                "add" => {
                    out.push('⟨');
                    out.push_str(&render_inline(children, ctx));
                    out.push('⟩');
                }
                "del" => {
                    out.push('[');
                    out.push_str(&render_inline(children, ctx));
                    out.push(']');
                }
                "sic" | "corr" => {
                    record_doubted(node, name, ctx);
                    out.push_str(&render_inline(children, ctx));
                }
                "q" | "term" | "emph" | "persName" | "placeName" | "name" | "rs" => {
                    out.push_str(&render_inline(children, ctx))
                }
                other => panic!("unexpected inline element <{other}> nested inside add/del/l"),
            },
        }
    }
    out
}

fn record_doubted(node: &Node, name: &str, ctx: &mut Ctx) {
    ctx.doubted.push((
        ctx.current_stephanus.clone().unwrap_or_default(),
        name.to_string(),
        collapse_ws(&plain_text(node)).trim().to_string(),
    ));
}

fn record_quote_report(node: &Node, ctx: &mut Ctx, kind: QuoteKind) {
    let stephanus = ctx.current_stephanus.clone().unwrap_or_default();
    let greek_text = truncate80(collapse_ws(&plain_text(node)).trim());
    ctx.report.push(ReportRow {
        stephanus,
        kind,
        perseus_bibl: String::new(),
        greek_text,
    });
    ctx.last_report_idx = Some(ctx.report.len() - 1);
}

/// Renders a `<said>`'s children, dropping `<label>` entirely and returning
/// the pieces its speaker's speech should carry, in order: the `TurnStart`
/// (when it isn't a `rend="merge"` continuation) first, then whatever came
/// before `<label>` (typically just the milestones that open this turn's own
/// section), then whatever follows it.
///
/// The section captured on `TurnStart` is deliberately read only after the
/// pre-label prefix is rendered: that is "the last section milestone between
/// `<said>` and `<label>`, if any; otherwise the last one seen before
/// `<said>`" (`ctx.current_stephanus` already holds the latter when we start,
/// and rendering the prefix updates it in place if the former applies).
fn render_said(attrs: &HashMap<String, String>, children: &[Node], ctx: &mut Ctx) -> Vec<Piece> {
    let said_index = ctx.said_index;
    ctx.said_index += 1;
    // A speech carried over from the book before is named again.
    let opens_book = std::mem::take(&mut ctx.opening_book);
    let is_merge = !opens_book && attrs.get("rend").map(String::as_str) == Some("merge");
    let speaker = attrs
        .get("who")
        .map(|w| w.trim_start_matches('#').to_string())
        .unwrap_or_else(|| panic!("<said> missing who attribute"));

    let label_pos = children
        .iter()
        .position(|c| matches!(c, Node::Element { name, .. } if name == "label"));
    let (prefix, rest) = match label_pos {
        Some(i) => (&children[..i], &children[i + 1..]),
        None => (children, &children[children.len()..]),
    };

    let prefix_pieces = render_block(prefix, ctx);
    let section = ctx.current_stephanus.clone();

    let mut out = Vec::new();
    if !is_merge {
        out.push(Piece::TurnStart {
            speaker,
            said_index,
            section,
        });
    }
    out.extend(prefix_pieces);
    out.extend(render_block(rest, ctx));
    out
}

fn holds_whole_speeches(children: &[Node]) -> bool {
    children
        .iter()
        .any(|c| matches!(c, Node::Element { name, .. } if name == "said"))
}

/// Burnet supplies whole speeches in places, and the source then wraps the
/// `<said>` in `<add>`. The bracket belongs on the words, not on the speaker,
/// so each speech gets its own around what follows its `<label>`.
fn bracket_inside_speeches(children: &[Node]) -> Vec<Node> {
    children
        .iter()
        .map(|child| match child {
            Node::Element {
                name,
                attrs,
                children,
            } if name == "said" => {
                let words = 1 + children
                    .iter()
                    .position(|c| matches!(c, Node::Element { name, .. } if name == "label"))
                    .expect("a supplied speech carries its <label>");
                let mut supplied = children[words..].to_vec();
                if let Some(Node::Text(first)) = supplied.first_mut() {
                    *first = first.trim_start().to_string();
                }
                let mut inner = children[..words].to_vec();
                inner.push(Node::Text(" ".to_string()));
                inner.push(Node::Element {
                    name: "add".to_string(),
                    attrs: HashMap::new(),
                    children: supplied,
                });
                Node::Element {
                    name: name.clone(),
                    attrs: attrs.clone(),
                    children: inner,
                }
            }
            Node::Text(s) if s.trim().is_empty() => child.clone(),
            other => panic!("unexpected content beside a supplied speech: {other:?}"),
        })
        .collect()
}

/// Block-level rendering for the direct content of `<body>` (and everything
/// beneath it). Returns the flattened sequence of [`Piece`]s for the whole
/// span passed in.
pub fn render_block(nodes: &[Node], ctx: &mut Ctx) -> Vec<Piece> {
    let mut out = Vec::new();
    for node in nodes {
        match node {
            Node::Text(s) => out.push(Piece::Prose(s.clone())),
            Node::Element {
                name,
                attrs,
                children,
            } => match name.as_str() {
                "div" => {
                    validate_div_shape(attrs);
                    if attrs.get("subtype").map(String::as_str) == Some("book") {
                        ctx.opening_book = true;
                    }
                    out.extend(render_block(children, ctx));
                }
                "head" => {}
                "sic" | "corr" => {
                    record_doubted(node, name, ctx);
                    out.extend(render_block(children, ctx));
                }
                "p" | "cit" | "term" | "emph" | "persName" | "placeName" | "name" | "rs" => {
                    out.extend(render_block(children, ctx))
                }
                "said" if ctx.narrated => {
                    // The outermost one is the narrator, reopened on each page.
                    let is_speech = ctx.said_depth > 0;
                    ctx.said_depth += 1;
                    let content = render_block(children, ctx);
                    ctx.said_depth -= 1;
                    if is_speech {
                        out.push(Piece::SpeechEdge { opens: true });
                        out.extend(content);
                        out.push(Piece::SpeechEdge { opens: false });
                    } else {
                        out.extend(content);
                    }
                }
                // Talk reported inside a speaker's narration, not a turn.
                "said" if attrs.get("direct").map(String::as_str) == Some("false") => {
                    out.extend(render_block(children, ctx));
                }
                "said" => out.extend(render_said(attrs, children, ctx)),
                "label" => unreachable!(
                    "render_said strips <label> before calling render_block on its siblings"
                ),
                "quote" => {
                    let content = render_block(children, ctx);
                    let is_verse = content.iter().any(|p| matches!(p, Piece::Line(_)));
                    record_quote_report(
                        node,
                        ctx,
                        if is_verse {
                            QuoteKind::Verse
                        } else {
                            QuoteKind::Prose
                        },
                    );
                    out.extend(content);
                }
                "q" => {
                    let content = render_block(children, ctx);
                    record_quote_report(node, ctx, QuoteKind::Q);
                    out.extend(content);
                }
                "bibl" => {
                    if let Some(idx) = ctx.last_report_idx {
                        ctx.report[idx].perseus_bibl =
                            collapse_ws(&plain_text(node)).trim().to_string();
                    }
                }
                "l" => out.push(Piece::Line(render_inline(children, ctx))),
                "add" if holds_whole_speeches(children) => {
                    out.extend(render_block(&bracket_inside_speeches(children), ctx));
                }
                "add" => out.push(Piece::Prose(format!("⟨{}⟩", render_inline(children, ctx)))),
                "del" => out.push(Piece::Prose(format!("[{}]", render_inline(children, ctx)))),
                "gap" => {
                    validate_gap(attrs);
                    out.push(Piece::Prose("…".to_string()));
                }
                "milestone" => match milestone_kind(attrs) {
                    MilestoneKind::Redundant => {}
                    MilestoneKind::Para => out.push(Piece::ParaBreak),
                    // One of the *Letters* ends and the next begins in the same
                    // section; the source marks it in both.
                    MilestoneKind::Section(n) if ctx.current_stephanus.as_ref() == Some(&n) => {}
                    MilestoneKind::Section(n) => {
                        ctx.current_stephanus = Some(n.clone());
                        out.push(Piece::Prose(marker_text(&n)));
                    }
                },
                other => unreachable!(
                    "xml::parse_body already restricts elements to ALLOWED_ELEMENTS; <{other}> \
                     has no render_block arm"
                ),
            },
        }
    }
    out
}

/// All `{{{ ... }}}` markers in a rendered piece stream, in document order.
pub fn find_markers(pieces: &[Piece]) -> Vec<String> {
    pieces
        .iter()
        .filter_map(|p| match p {
            Piece::Prose(s) => marker_value(s).map(str::to_string),
            _ => None,
        })
        .collect()
}

/// The words of the speech whose `TurnStart` sits at `turn`, markers removed.
pub fn turn_text(pieces: &[Piece], turn: usize) -> String {
    let words: String = pieces[turn + 1..]
        .iter()
        .take_while(|p| !matches!(p, Piece::TurnStart { .. }))
        .map(|p| match p {
            Piece::Prose(s) | Piece::Line(s) => marker_free(s),
            _ => " ".to_string(),
        })
        .collect();
    collapse_ws(&words).trim().to_string()
}

/// Every `TurnStart` in a piece stream, in document order.
pub fn find_turns(pieces: &[Piece]) -> Vec<(usize, &str, usize, Option<&str>)> {
    pieces
        .iter()
        .enumerate()
        .filter_map(|(i, p)| match p {
            Piece::TurnStart {
                speaker,
                said_index,
                section,
            } => Some((i, speaker.as_str(), *said_index, section.as_deref())),
            _ => None,
        })
        .collect()
}

fn finalize_paragraph(pieces: &[Piece]) -> String {
    let mut lines: Vec<String> = vec![String::new()];
    for piece in pieces {
        match piece {
            Piece::Prose(s) => lines.last_mut().unwrap().push_str(s),
            Piece::Line(s) => {
                lines.push(format!("| {s}"));
                lines.push(String::new());
            }
            Piece::ParaBreak => unreachable!("ParaBreak must be split out before finalizing"),
            Piece::SpeechEdge { .. } => {
                unreachable!("SpeechEdge must be resolved before finalizing")
            }
            Piece::TurnStart { .. } => {
                unreachable!("TurnStart must be split into its own speech before finalizing")
            }
        }
    }
    lines
        .iter()
        .map(|l| collapse_ws(l).trim().to_string())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// True if a rendered paragraph carries nothing but `{{{ ... }}}` tokens.
/// Such a paragraph must never stand alone: the parser strips markers off the
/// block text, leaving an empty block with no sentence for the marker to
/// resolve to, and the marker is silently dropped from the import.
fn is_marker_only(paragraph: &str) -> bool {
    let stripped = MARKER_RE.replace_all(paragraph, "");
    stripped.trim().is_empty()
}

/// Fold marker-only paragraphs into the paragraph that follows them (or, at
/// the end of a speech, the one before), so every marker rides on a block
/// that actually has sentences.
fn attach_orphan_markers(paragraphs: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut pending = String::new();
    for p in paragraphs {
        if is_marker_only(&p) {
            pending.push_str(p.trim());
            pending.push(' ');
        } else if pending.is_empty() {
            out.push(p);
        } else {
            out.push(format!("{pending}{p}"));
            pending.clear();
        }
    }
    if !pending.is_empty() {
        let tail = pending.trim_end().to_string();
        match out.last_mut() {
            Some(last) => {
                last.push(' ');
                last.push_str(&tail);
            }
            None => out.push(tail),
        }
    }
    out
}

/// Splits a speech's piece stream on [`Piece::ParaBreak`] and renders each
/// paragraph, dropping any that end up empty (a paragraph hint with no
/// actual content between it and its neighbours). Must not be handed a
/// stream containing [`Piece::TurnStart`] — split those out with
/// [`render_speeches`] first.
pub fn render_paragraphs(pieces: &[Piece]) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut current: Vec<Piece> = Vec::new();
    for p in pieces {
        if matches!(p, Piece::ParaBreak) {
            if !current.is_empty() {
                let text = finalize_paragraph(&current);
                if !text.is_empty() {
                    paragraphs.push(text);
                }
                current.clear();
            }
        } else {
            current.push(p.clone());
        }
    }
    if !current.is_empty() {
        let text = finalize_paragraph(&current);
        if !text.is_empty() {
            paragraphs.push(text);
        }
    }
    attach_orphan_markers(paragraphs)
}

/// Resolves the [`Piece::SpeechEdge`]s of a narrated dialogue. One speech
/// ending where the next begins, with no paragraph break between, is a change of
/// speaker inside a paragraph, which Burnet prints as a dash.
pub fn restore_exchange_dashes(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out = Vec::with_capacity(pieces.len());
    let mut speech_just_ended = false;
    for piece in pieces {
        match piece {
            Piece::SpeechEdge { opens: false } => speech_just_ended = true,
            Piece::SpeechEdge { opens: true } => {
                if speech_just_ended {
                    out.push(Piece::Prose("—".to_string()));
                }
                speech_just_ended = false;
            }
            Piece::Prose(ref s) if s.trim().is_empty() || marker_value(s).is_some() => {
                out.push(piece);
            }
            _ => {
                speech_just_ended = false;
                out.push(piece);
            }
        }
    }
    out
}

static EXCHANGE_DASH_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)([.;]\]?|^)[ \t]*((?:\{\{\{[^}]*\}\}\}[ \t]*)?)—[ \t]*(\S)").unwrap()
});
static LOOSE_DASH_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([^\s.;\]}])[ \t]*—[ \t]*(\p{Greek})").unwrap());
static LINE_START_SPACE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^[ \t]+").unwrap());
static FUSED_MARKER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(\}\}\})(\S)").unwrap());

/// A dash that changes the speaker is spaced on both sides so that each reply
/// is a sentence of its own; any other dash is closed up.
fn settle_dashes(paragraph: &str) -> String {
    let text = FUSED_MARKER_RE.replace_all(paragraph, "$1 $2");
    let text = LOOSE_DASH_RE.replace_all(&text, "$1—$2");
    let text = EXCHANGE_DASH_RE.replace_all(&text, "$1 $2— $3");
    LINE_START_SPACE_RE.replace_all(&text, "").to_string()
}

/// Renders one division of a narrated dialogue. Verse is an indented run, as in
/// plato1.
pub fn render_narration(pieces: &[Piece]) -> String {
    render_paragraphs(pieces)
        .iter()
        .map(|paragraph| {
            settle_dashes(paragraph)
                .lines()
                .map(|line| match line.strip_prefix("| ") {
                    Some(verse) => format!("+ {verse}"),
                    None => line.to_string(),
                })
                .collect::<Vec<_>>()
                .join("\n")
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Renders one division's span of pieces into `@ Speaker` blocks. What precedes
/// the first [`Piece::TurnStart`] continues a speech begun in the division
/// before, so it gets no speaker line.
pub fn render_speeches(pieces: &[Piece]) -> String {
    let mut speeches: Vec<(Option<&str>, Vec<Piece>)> = vec![(None, Vec::new())];
    for p in pieces {
        match p {
            Piece::TurnStart { speaker, .. } => {
                speeches.push((Some(speaker.as_str()), Vec::new()));
            }
            other => speeches.last_mut().unwrap().1.push(other.clone()),
        }
    }
    speeches
        .into_iter()
        .flat_map(|(speaker, content)| {
            speaker.map(|name| format!("@ {name}")).into_iter().chain(
                render_paragraphs(&content)
                    .into_iter()
                    .map(|p| settle_dashes(&p)),
            )
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::parse_body;

    fn nodes(xml: &str) -> Vec<Node> {
        parse_body(&format!("<body>{xml}</body>")).unwrap()
    }

    fn narrate(xml: &str) -> String {
        let mut ctx = Ctx {
            narrated: true,
            ..Ctx::default()
        };
        let pieces = render_block(&nodes(xml), &mut ctx);
        render_narration(&restore_exchange_dashes(pieces))
    }

    #[test]
    fn speech_milestone_leaves_no_trace() {
        assert_eq!(
            narrate(r#"<p><milestone unit="speech" n="2"/>τὸ μὲν μὴ ἀγανακτεῖν.</p>"#),
            "τὸ μὲν μὴ ἀγανακτεῖν."
        );
    }

    #[test]
    fn reported_talk_inside_a_staged_speech_is_no_turn() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(
                r##"<said who="#Σωκράτης"><label>ΣΩ.</label> ἢ οὔ;—<said who="#Πρωταγόρας" direct="false">ναί,</said> ἔφη.</said>"##,
            ),
            &mut ctx,
        );
        assert_eq!(render_speeches(&pieces), "@ Σωκράτης\n\nἢ οὔ; — ναί, ἔφη.");
    }

    #[test]
    fn names_and_unsigned_sections_are_read() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(r#"<milestone unit="section" n="58e"/>ὦ <persName key="x">Φαίδων</persName>"#),
            &mut ctx,
        );
        assert_eq!(render_paragraphs(&pieces), vec!["{{{ 58e }}}ὦ Φαίδων"]);
    }

    #[test]
    fn narrated_change_of_speaker_gets_a_spaced_dash() {
        assert_eq!(
            narrate("<said><p><said>πῶς;</said> <said>οὐδαμῶς.</said></p></said>"),
            "πῶς; — οὐδαμῶς."
        );
    }

    #[test]
    fn narrators_own_words_between_speeches_get_no_dash() {
        assert_eq!(
            narrate("<said><p><said>πῶς;</said> ἦν δ’ ἐγώ. <said>οὐδαμῶς.</said></p></said>"),
            "πῶς; ἦν δ’ ἐγώ. οὐδαμῶς."
        );
    }

    #[test]
    fn add_wraps_in_angle_brackets() {
        let mut ctx = Ctx::default();
        let pieces = render_block(&nodes("<add>τα</add>"), &mut ctx);
        assert_eq!(pieces, vec![Piece::Prose("⟨τα⟩".to_string())]);
    }

    #[test]
    fn del_wraps_in_square_brackets() {
        let mut ctx = Ctx::default();
        let pieces = render_block(&nodes("<del>ἂν</del>"), &mut ctx);
        assert_eq!(pieces, vec![Piece::Prose("[ἂν]".to_string())]);
    }

    #[test]
    fn lost_gap_becomes_unicode_ellipsis() {
        let mut ctx = Ctx::default();
        let pieces = render_block(&nodes(r#"<gap reason="lost"/>"#), &mut ctx);
        assert_eq!(pieces, vec![Piece::Prose("…".to_string())]);
    }

    #[test]
    #[should_panic(expected = "unexpected <gap> reason")]
    fn non_lost_gap_panics() {
        let mut ctx = Ctx::default();
        render_block(&nodes(r#"<gap reason="illegible"/>"#), &mut ctx);
    }

    #[test]
    fn section_milestone_becomes_marker_and_updates_stephanus() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(r#"<milestone unit="section" resp="Stephanus" n="447a"/>πολέμου"#),
            &mut ctx,
        );
        assert_eq!(
            pieces,
            vec![
                Piece::Prose("{{{ 447a }}}".to_string()),
                Piece::Prose("πολέμου".to_string())
            ]
        );
        assert_eq!(ctx.current_stephanus.as_deref(), Some("447a"));
    }

    #[test]
    fn page_milestone_is_dropped() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(r#"<milestone unit="page" resp="Stephanus" n="447"/>"#),
            &mut ctx,
        );
        assert!(pieces.is_empty());
    }

    #[test]
    fn para_milestone_becomes_para_break() {
        let mut ctx = Ctx::default();
        let pieces = render_block(&nodes(r#"a<milestone ed="P" unit="para"/>b"#), &mut ctx);
        assert_eq!(
            pieces,
            vec![
                Piece::Prose("a".to_string()),
                Piece::ParaBreak,
                Piece::Prose("b".to_string())
            ]
        );
        assert_eq!(
            render_paragraphs(&pieces),
            vec!["a".to_string(), "b".to_string()]
        );
    }

    #[test]
    fn verse_lines_become_pipe_prefixed_and_stay_in_one_paragraph() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(r#"<quote type="verse"> <l>νόμος ὁ πάντων</l> <l>βασιλεύς</l> </quote> tail"#),
            &mut ctx,
        );
        let paragraphs = render_paragraphs(&pieces);
        assert_eq!(paragraphs.len(), 1);
        assert_eq!(paragraphs[0], "| νόμος ὁ πάντων\n| βασιλεύς\ntail");
    }

    #[test]
    fn trailing_lost_gap_on_a_verse_line() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(
                r#"<quote type="verse"><l>τὸ κατθανεῖν δὲ ζῆν; <gap reason="lost"/></l></quote>"#,
            ),
            &mut ctx,
        );
        let paragraphs = render_paragraphs(&pieces);
        assert_eq!(paragraphs[0], "| τὸ κατθανεῖν δὲ ζῆν; …");
    }

    #[test]
    fn quote_and_bibl_produce_one_report_row() {
        let mut ctx = Ctx {
            current_stephanus: Some("484b".to_string()),
            ..Default::default()
        };
        let pieces = render_block(
            &nodes(r#"<cit><quote type="verse"><l>a</l></quote> <bibl>Pind. fr. 169</bibl></cit>"#),
            &mut ctx,
        );
        assert_eq!(ctx.report.len(), 1);
        assert_eq!(ctx.report[0].stephanus, "484b");
        assert_eq!(ctx.report[0].kind, QuoteKind::Verse);
        assert_eq!(ctx.report[0].perseus_bibl, "Pind. fr. 169");
        assert_eq!(ctx.report[0].greek_text, "a");
        assert!(
            !pieces
                .iter()
                .any(|p| matches!(p, Piece::Prose(s) if s.contains("Pind")))
        );
    }

    #[test]
    fn quote_without_bibl_has_empty_perseus_bibl() {
        let mut ctx = Ctx::default();
        render_block(
            &nodes(r#"<quote type="paraphrase">λαμπρός</quote>"#),
            &mut ctx,
        );
        assert_eq!(ctx.report.len(), 1);
        assert_eq!(ctx.report[0].kind, QuoteKind::Prose);
        assert_eq!(ctx.report[0].perseus_bibl, "");
    }

    #[test]
    fn q_element_reports_as_q() {
        let mut ctx = Ctx::default();
        render_block(&nodes(r#"<q>τίς ἡ ἀριθμητικὴ τέχνη;</q>"#), &mut ctx);
        assert_eq!(ctx.report.len(), 1);
        assert_eq!(ctx.report[0].kind, QuoteKind::Q);
    }

    #[test]
    #[should_panic(expected = "unexpected <div> shape")]
    fn unexpected_div_shape_panics() {
        let mut ctx = Ctx::default();
        render_block(&nodes(r#"<div type="mystery">x</div>"#), &mut ctx);
    }

    #[test]
    fn genuine_said_emits_turn_start_and_drops_label() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(r##"<said who="#Καλλίκλης"><label>ΚΑΛ.</label> πολέμου.</said>"##),
            &mut ctx,
        );
        assert_eq!(
            pieces,
            vec![
                Piece::TurnStart {
                    speaker: "Καλλίκλης".to_string(),
                    said_index: 0,
                    section: None,
                },
                Piece::Prose(" πολέμου.".to_string()),
            ]
        );
    }

    #[test]
    fn said_captures_section_opened_before_its_own_label() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(
                r##"<said who="#Σωκράτης"><milestone unit="section" resp="Stephanus" n="458a"/><label>ΣΩ.</label> ἐγὼ οὖν.</said>"##,
            ),
            &mut ctx,
        );
        let Piece::TurnStart { section, .. } = &pieces[0] else {
            panic!("expected TurnStart first");
        };
        assert_eq!(section.as_deref(), Some("458a"));
        // the section marker itself still renders, right after the speaker line.
        assert_eq!(pieces[1], Piece::Prose("{{{ 458a }}}".to_string()));
    }

    #[test]
    fn said_with_no_leading_milestone_inherits_the_section_already_in_force() {
        let mut ctx = Ctx {
            current_stephanus: Some("447a".to_string()),
            ..Default::default()
        };
        let pieces = render_block(
            &nodes(r##"<said who="#Σωκράτης"><label>ΣΩ.</label> ἀλλʼ ἦ.</said>"##),
            &mut ctx,
        );
        let Piece::TurnStart { section, .. } = &pieces[0] else {
            panic!("expected TurnStart first");
        };
        assert_eq!(section.as_deref(), Some("447a"));
    }

    #[test]
    fn merge_continuation_emits_no_second_turn_start() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(
                r##"<said who="#Γοργίας"><label>ΓΟΡ.</label> πρῶτον.</said><said who="#Γοργίας" rend="merge"><label>ΓΟΡ.</label> δεύτερον.</said>"##,
            ),
            &mut ctx,
        );
        let turn_starts = pieces
            .iter()
            .filter(|p| matches!(p, Piece::TurnStart { .. }))
            .count();
        assert_eq!(turn_starts, 1);
        assert_eq!(ctx.said_index, 2, "both <said> elements still counted");
    }

    #[test]
    fn a_book_opening_on_a_merge_names_the_speaker_again() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(
                r##"<div type="textpart" subtype="book" n="8"><said who="#Ἀθηναῖος"><label>ΑΘ.</label> πρῶτον.</said></div><div type="textpart" subtype="book" n="9"><said who="#Ἀθηναῖος" rend="merge"><label>ΑΘ.</label> δεύτερον.</said><said who="#Ἀθηναῖος" rend="merge"><label>ΑΘ.</label> τρίτον.</said></div>"##,
            ),
            &mut ctx,
        );
        assert_eq!(
            render_speeches(&pieces).matches("@ Ἀθηναῖος").count(),
            2,
            "once in each book"
        );
    }

    #[test]
    fn said_index_counts_every_said_including_merges() {
        let mut ctx = Ctx::default();
        render_block(
            &nodes(
                r##"<said who="#Σωκράτης"><label>ΣΩ.</label> a.</said><said who="#Πῶλος"><label>ΠΩΛ.</label> b.</said>"##,
            ),
            &mut ctx,
        );
        assert_eq!(ctx.said_index, 2);
    }

    #[test]
    fn render_speeches_produces_speaker_blocks_separated_by_blank_lines() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(
                r##"<said who="#Σωκράτης"><label>ΣΩ.</label> πρῶτον.</said><said who="#Πῶλος"><label>ΠΩΛ.</label> δεύτερον.</said>"##,
            ),
            &mut ctx,
        );
        assert_eq!(
            render_speeches(&pieces),
            "@ Σωκράτης\n\nπρῶτον.\n\n@ Πῶλος\n\nδεύτερον."
        );
    }

    #[test]
    fn render_speeches_keeps_multi_paragraph_turns_under_one_speaker_line() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(
                r##"<said who="#Σωκράτης"><label>ΣΩ.</label> a.<milestone ed="P" unit="para"/>b.</said>"##,
            ),
            &mut ctx,
        );
        assert_eq!(render_speeches(&pieces), "@ Σωκράτης\n\na.\n\nb.");
    }

    #[test]
    fn find_turns_reports_speaker_index_and_section() {
        let mut ctx = Ctx::default();
        let pieces = render_block(
            &nodes(
                r##"<said who="#Καλλίκλης"><milestone unit="section" resp="Stephanus" n="447a"/><label>ΚΑΛ.</label> a.</said>"##,
            ),
            &mut ctx,
        );
        let turns = find_turns(&pieces);
        assert_eq!(turns, vec![(0, "Καλλίκλης", 0, Some("447a"))]);
    }
}

#[cfg(test)]
mod doubted_reading_tests {
    use super::*;
    use crate::xml::parse_body;

    #[test]
    fn sic_and_corr_keep_their_text_and_are_reported() {
        let nodes = parse_body("<body>a <sic>b</sic> <emph>c</emph></body>").unwrap();
        let mut ctx = Ctx {
            current_stephanus: Some("98c".to_string()),
            ..Default::default()
        };
        let pieces = render_block(&nodes, &mut ctx);
        assert_eq!(render_paragraphs(&pieces), vec!["a b c"]);
        assert_eq!(
            ctx.doubted,
            vec![("98c".to_string(), "sic".to_string(), "b".to_string())]
        );
    }

    #[test]
    fn head_is_dropped() {
        let nodes = parse_body("<body><head>Μένων</head>a</body>").unwrap();
        let pieces = render_block(&nodes, &mut Ctx::default());
        assert_eq!(render_paragraphs(&pieces), vec!["a"]);
    }
}

#[cfg(test)]
mod orphan_marker_tests {
    use super::*;

    #[test]
    fn marker_only_paragraph_is_folded_into_the_next() {
        let out = attach_orphan_markers(vec!["{{{ 461b }}}".to_string(), "λέγε δή.".to_string()]);
        assert_eq!(out, vec!["{{{ 461b }}} λέγε δή."]);
    }

    #[test]
    fn trailing_orphan_attaches_to_the_previous_paragraph() {
        let out = attach_orphan_markers(vec!["ναί.".to_string(), "{{{ 461c }}}".to_string()]);
        assert_eq!(out, vec!["ναί. {{{ 461c }}}"]);
    }

    #[test]
    fn is_marker_only_distinguishes_text_from_bare_markers() {
        assert!(is_marker_only("{{{ 447a }}}"));
        assert!(!is_marker_only("{{{ 447a }}} πολέμου"));
        assert!(!is_marker_only("πολέμου"));
    }
}
