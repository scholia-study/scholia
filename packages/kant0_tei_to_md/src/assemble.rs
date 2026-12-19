//! Prepared blocks → one markdown document per TOC node.

use std::fmt::Write;

use common::FlatTocEntry;

use crate::Result;
use crate::pages::Pages;
use crate::prepare::Prepared;
use crate::render::{
    self, ERRATUM_CLOSE, ERRATUM_OPEN, GAP_CLOSE, GAP_OPEN, NOTE_CLOSE, NOTE_OPEN, Options, marker,
    plain_html,
};
use crate::source::{Block, Erratum, GapRecord, Kind, Lane, PbRef, Piece, Source, Style};
use crate::tables::{Action, Headings, ListKind, Lists};

pub struct Context<'a> {
    pub pages: &'a Pages,
    pub headings: &'a Headings,
    pub lists: &'a Lists,
    pub toc: &'a [FlatTocEntry],
}

pub struct NodeFile {
    pub position: usize,
    pub label: &'static str,
    pub depth: u16,
    pub page: Option<String>,
    pub text: String,
}

pub struct ErratumRow {
    pub facs: String,
    pub page: String,
    pub sic: String,
    pub corr: String,
    pub context: String,
}

pub struct GapRow {
    pub facs: String,
    pub page: String,
    pub quantity: String,
    pub unit: String,
    pub body: bool,
    pub context: String,
}

pub struct Assembled {
    pub nodes: Vec<NodeFile>,
    pub errata: Vec<ErratumRow>,
    pub gaps: Vec<GapRow>,
    pub tables_rendered: usize,
    pub lanes_reordered: usize,
}

enum Out {
    Heading(String),
    Text(String),
    Figure(String),
    Sep,
}

struct NodeBuilder {
    toc_index: usize,
    out: Vec<Out>,
}

fn is_pb(b: &Block) -> bool {
    matches!(b.kind, Kind::Pb(_))
}

fn head_action(ctx: &Context, ord: usize) -> Result<Action> {
    ctx.headings
        .rows
        .get(&ord)
        .map(|r| r.action)
        .ok_or_else(|| format!("heading {ord} has no row in headings.tsv"))
}

fn reorder_lanes(blocks: Vec<Block>, ctx: &Context) -> Result<(Vec<Block>, usize)> {
    let Some(first) = blocks.iter().position(|b| b.lane.is_some()) else {
        return Ok((blocks, 0));
    };
    let last = blocks.iter().rposition(|b| b.lane.is_some()).unwrap();
    if blocks[first..=last].iter().any(|b| b.lane.is_none()) {
        return Err("the antinomy pages are not contiguous".into());
    }
    let mut region: Vec<Block> = blocks[first..=last].to_vec();
    let tail = blocks[last + 1..].to_vec();
    let mut head = blocks[..first].to_vec();

    let mut starts = Vec::new();
    for (i, b) in region.iter().enumerate() {
        if let Kind::Head { ord, .. } = &b.kind
            && b.lane == Some(Lane::Left)
            && head_action(ctx, *ord)? == Action::Node
        {
            let mut s = i;
            while s > 0 && is_pb(&region[s - 1]) {
                s -= 1;
            }
            starts.push(s);
        }
    }
    if starts.first() != Some(&0) {
        return Err("the antinomy region does not open with a node heading".into());
    }
    starts.push(region.len());
    let count = starts.len() - 1;
    let mut ordered = Vec::with_capacity(region.len());
    for w in starts.windows(2) {
        let segment: Vec<Block> = region.drain(..w[1] - w[0]).collect();
        let lane = |l: Lane| -> Vec<Block> {
            segment
                .iter()
                .filter(|b| b.lane == Some(l))
                .cloned()
                .collect()
        };
        let split = |blocks: Vec<Block>, wanted: Action| -> Result<(Vec<Block>, Vec<Block>)> {
            let mut at = None;
            for (i, b) in blocks.iter().enumerate() {
                if let Kind::Head { ord, .. } = &b.kind
                    && head_action(ctx, *ord)? == wanted
                {
                    at = Some(i);
                }
            }
            let Some(mut at) = at else {
                return Err(format!("no {} heading in an antinomy lane", wanted.name()));
            };
            while at > 0 && is_pb(&blocks[at - 1]) {
                at -= 1;
            }
            let rest = blocks[at..].to_vec();
            Ok((blocks[..at].to_vec(), rest))
        };
        let (left_a, left_b) = split(lane(Lane::Left), Action::SubLeft)?;
        let (right_a, right_b) = split(lane(Lane::Right), Action::SubRight)?;
        ordered.extend(left_a);
        ordered.extend(right_a);
        ordered.extend(left_b);
        ordered.extend(right_b);
    }
    head.extend(ordered);
    head.extend(tail);
    Ok((head, count))
}

fn plain_key(pieces: &[Piece], len: usize) -> String {
    let mut s = String::new();
    for p in pieces {
        match p {
            Piece::Text(t) => s.push_str(t),
            Piece::Lb => s.push(' '),
            _ => {}
        }
    }
    let mut s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    s = s.chars().take(len).collect();
    s
}

pub fn head_key(pieces: &[Piece]) -> String {
    plain_key(pieces, 40)
}

pub fn list_key(items: &[Vec<Piece>]) -> String {
    items.first().map_or(String::new(), |i| plain_key(i, 30))
}

fn split_head(pieces: &[Piece]) -> Result<(Vec<Piece>, Vec<Piece>)> {
    for (i, p) in pieces.iter().enumerate() {
        let Piece::Text(t) = p else { continue };
        let (head_text, tail_text, tail_from) =
            if t.trim_end().ends_with('.') && matches!(pieces.get(i + 1), Some(Piece::Lb)) {
                (t.trim_end().to_string(), String::new(), i + 2)
            } else if let Some(at) = t.find(". ") {
                (t[..=at].to_string(), t[at + 2..].to_string(), i + 1)
            } else {
                continue;
            };
        let mut open: Vec<Style> = Vec::new();
        for p in &pieces[..i] {
            match p {
                Piece::Open(s) => open.push(*s),
                Piece::Close(_) => {
                    open.pop();
                }
                _ => {}
            }
        }
        let mut first = pieces[..i].to_vec();
        first.push(Piece::Text(head_text));
        first.extend(open.iter().map(|_| Piece::Close(Style::B)));
        let mut second: Vec<Piece> = open.iter().map(|s| Piece::Open(*s)).collect();
        if !tail_text.is_empty() {
            second.push(Piece::Text(tail_text));
        }
        second.extend(pieces[tail_from.min(pieces.len())..].iter().cloned());
        return Ok((first, second));
    }
    Err("a split heading has no sentence break".into())
}

fn split_lines(pieces: &[Piece]) -> Vec<Vec<Piece>> {
    let mut lines: Vec<Vec<Piece>> = vec![Vec::new()];
    let mut open: Vec<Style> = Vec::new();
    for p in pieces {
        match p {
            Piece::Lb => {
                for _ in &open {
                    lines.last_mut().unwrap().push(Piece::Close(Style::B));
                }
                lines.push(open.iter().map(|s| Piece::Open(*s)).collect());
            }
            Piece::Open(s) => {
                open.push(*s);
                lines.last_mut().unwrap().push(p.clone());
            }
            Piece::Close(_) => {
                open.pop();
                lines.last_mut().unwrap().push(p.clone());
            }
            _ => lines.last_mut().unwrap().push(p.clone()),
        }
    }
    for line in &mut lines {
        if let Some(Piece::Text(t)) = line.iter_mut().find(|p| !matches!(p, Piece::Open(_))) {
            *t = t.trim_start().to_string();
        }
        if let Some(Piece::Text(t)) = line
            .iter_mut()
            .rev()
            .find(|p| !matches!(p, Piece::Close(_)))
        {
            *t = t.trim_end().to_string();
        }
    }
    lines
        .into_iter()
        .filter(|l| {
            l.iter().any(|p| match p {
                Piece::Text(t) => !t.trim().is_empty(),
                Piece::Note(_) | Piece::Gap(_) | Piece::Erratum(_) => true,
                _ => false,
            })
        })
        .collect()
}

fn is_number_line(line: &[Piece]) -> Option<String> {
    let text = plain_key(line, 8);
    let digits = text.trim_end_matches('.');
    (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())).then_some(text)
}

fn strip_notes(pieces: Vec<Piece>, notes: &mut Vec<String>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::with_capacity(pieces.len());
    let mut after_note = false;
    for piece in pieces {
        match piece {
            Piece::Note(id) => {
                notes.push(id);
                after_note = true;
            }
            Piece::Text(t) if after_note => {
                if t.starts_with(['.', ',', ';', ':'])
                    && let Some(Piece::Text(prev)) = out.last_mut()
                {
                    prev.truncate(prev.trim_end().len());
                }
                out.push(Piece::Text(t));
                after_note = false;
            }
            other => {
                after_note = false;
                out.push(other);
            }
        }
    }
    out
}

const POSITIONS: [(u8, u8); 4] = [(2, 1), (1, 2), (3, 2), (2, 3)];

fn figure_open(caption: &str) -> String {
    let mut s = String::from(
        "<figure style=\"display: grid; grid-template-columns: 1fr 1fr 1fr; grid-template-rows: auto auto auto; gap: 60px 20px; max-width: 800px; margin: 50px auto; text-align: center; padding: 40px;\">\n",
    );
    let _ = writeln!(s, "    <figcaption>{caption}</figcaption>");
    s
}

fn figure_cell(index: usize, number: &str, title: &[String], items: &[String]) -> String {
    let (col, row) = POSITIONS[index];
    let middle = if row == 2 { " align-self: center;" } else { "" };
    let mut s = format!(
        "    <div style=\"display: flex; flex-direction: column; align-items: center; line-height: 1.3; grid-column: {col}; grid-row: {row};{middle}\">\n"
    );
    let bold = "<span style=\"font-weight: bold; margin-bottom: 4px;\">";
    let _ = writeln!(s, "        {bold}{number}</span>");
    for t in title {
        let _ = writeln!(s, "        {bold}{t}</span>");
    }
    if !items.is_empty() {
        s.push_str("        <div style=\"display: flex; flex-direction: column;\">\n");
        for i in items {
            let _ = writeln!(s, "            <span>{i}</span>");
        }
        s.push_str("        </div>\n");
    }
    s.push_str("    </div>\n");
    s
}

struct Assembler<'a> {
    ctx: &'a Context<'a>,
    prepared: &'a Prepared,
    nodes: Vec<NodeBuilder>,
    pending: Vec<String>,
    current: Option<String>,
    next_toc: usize,
    tables: usize,
}

impl Assembler<'_> {
    fn options(&self, heading: bool) -> Options<'_> {
        Options {
            heading,
            pages: self.ctx.pages,
        }
    }

    fn markers(&mut self) -> String {
        let text = self
            .pending
            .drain(..)
            .map(|l| marker(&l))
            .collect::<Vec<_>>()
            .join(" ");
        if text.is_empty() {
            text
        } else {
            format!("{text} ")
        }
    }

    fn note_page_break(&mut self, pb: &PbRef) -> Result<()> {
        if let Some(label) = self.ctx.pages.label_for(pb)? {
            self.current = Some(label.clone());
            self.pending.push(label);
        }
        Ok(())
    }

    fn track_inline(&mut self, pieces: &[Piece]) -> Result<()> {
        for p in pieces {
            if let Piece::Pb(pb) = p
                && let Some(label) = self.ctx.pages.label_for(pb)?
            {
                self.current = Some(label);
            }
        }
        Ok(())
    }

    fn start_node(&mut self, check_page: bool) -> Result<()> {
        let index = self.next_toc;
        let entry = self
            .ctx
            .toc
            .get(index)
            .ok_or("more node headings than TOC entries")?;
        if check_page && entry.1 != self.current {
            return Err(format!(
                "node {} ({}) opens on {:?}, the TOC says {:?}",
                index + 1,
                entry.3,
                self.current,
                entry.1
            ));
        }
        self.next_toc += 1;
        self.nodes.push(NodeBuilder {
            toc_index: index,
            out: Vec::new(),
        });
        Ok(())
    }

    fn push(&mut self, out: Out) -> Result<()> {
        self.nodes
            .last_mut()
            .ok_or("content before the first node")?
            .out
            .push(out);
        Ok(())
    }

    fn heading(&mut self, pieces: &[Piece], with_markers: bool) -> Result<()> {
        let text = render::render(pieces, self.options(true))?;
        let markers = if with_markers {
            self.markers()
        } else {
            String::new()
        };
        self.push(Out::Heading(format!("## {markers}{text}")))
    }

    fn run(&mut self, blocks: &[Block]) -> Result<()> {
        let mut i = 0;
        while i < blocks.len() {
            i += self
                .block(blocks, i)
                .map_err(|e| format!("{e} (after page {:?}, block {i})", self.current))?;
        }
        if !self.pending.is_empty() {
            return Err(format!(
                "page markers left over at the end: {:?}",
                self.pending
            ));
        }
        Ok(())
    }

    fn block(&mut self, blocks: &[Block], i: usize) -> Result<usize> {
        match &blocks[i].kind {
            Kind::Pb(pb) => self.note_page_break(pb)?,
            Kind::Anchor(_) => self.start_node(false)?,
            Kind::SubHead(pieces) => self.heading(pieces, true)?,
            Kind::Head { ord, pieces, .. } => self.head(*ord, pieces)?,
            Kind::Sep => self.push(Out::Sep)?,
            Kind::Para { pieces, .. } => {
                if let Some(used) = self.pairs_table(blocks, i)? {
                    return Ok(used);
                }
                self.track_inline_first(pieces)?;
                let markers = self.markers();
                let text = render::render(pieces, self.options(false))?;
                self.push(Out::Text(format!("{markers}{text}")))?;
            }
            Kind::List { ord, items } => self.list(*ord, items)?,
        }
        Ok(1)
    }

    fn track_inline_first(&mut self, pieces: &[Piece]) -> Result<()> {
        self.track_inline(pieces)
    }

    fn head(&mut self, ord: usize, pieces: &[Piece]) -> Result<()> {
        let row = self
            .ctx
            .headings
            .rows
            .get(&ord)
            .ok_or_else(|| format!("heading {ord} has no row in headings.tsv"))?;
        let key = head_key(pieces);
        if row.key != key {
            return Err(format!(
                "heading {ord} reads {key:?} but headings.tsv has {:?}",
                row.key
            ));
        }
        let page = self.current.clone().unwrap_or_default();
        if row.page != page {
            return Err(format!(
                "heading {ord} is on {page:?} but headings.tsv has {:?}",
                row.page
            ));
        }
        match row.action {
            Action::Node => {
                self.start_node(true)?;
                self.heading(pieces, true)?;
            }
            Action::Sub | Action::SubLeft | Action::SubRight => self.heading(pieces, true)?,
            Action::SplitNodes => {
                let (a, b) = split_head(pieces)?;
                self.start_node(true)?;
                self.heading(&a, true)?;
                self.start_node(true)?;
                self.heading(&b, false)?;
            }
            Action::Cont => return Err(format!("heading {ord} is marked cont but has no prev")),
        }
        Ok(())
    }

    fn list(&mut self, ord: usize, items: &[Vec<Piece>]) -> Result<()> {
        let row = self
            .ctx
            .lists
            .rows
            .get(&ord)
            .ok_or_else(|| format!("list {ord} has no row in lists.tsv"))?;
        if row.first_words != list_key(items) {
            return Err(format!(
                "list {ord} reads {:?} but lists.tsv has {:?}",
                list_key(items),
                row.first_words
            ));
        }
        match row.kind {
            ListKind::Enum => {
                let mut lines = Vec::new();
                for (n, item) in items.iter().enumerate() {
                    self.track_inline(item)?;
                    let markers = if n == 0 {
                        self.markers()
                    } else {
                        String::new()
                    };
                    let text = render::render(item, self.options(false))?;
                    lines.push(format!("+ {markers}{text}"));
                }
                let joined = lines.join("\n");
                let glue = self
                    .nodes
                    .last_mut()
                    .and_then(|n| n.out.last_mut())
                    .and_then(|o| if let Out::Text(t) = o { Some(t) } else { None });
                match glue {
                    Some(t) => {
                        t.push('\n');
                        t.push_str(&joined);
                    }
                    None => self.push(Out::Text(joined))?,
                }
            }
            ListKind::Items => self.items_table(ord, items)?,
            _ => return Err(format!("list {ord} is a table cell outside a table")),
        }
        Ok(())
    }

    fn relocate(&mut self, notes: &[String]) -> Result<()> {
        if notes.is_empty() {
            return Ok(());
        }
        let target = self.nodes.last_mut().and_then(|n| {
            n.out
                .iter_mut()
                .rev()
                .find_map(|o| if let Out::Text(t) = o { Some(t) } else { None })
        });
        let Some(t) = target else {
            return Err("a table footnote has no paragraph to move to".into());
        };
        for id in notes {
            t.push(NOTE_OPEN);
            t.push_str(id);
            t.push(NOTE_CLOSE);
        }
        Ok(())
    }

    fn items_table(&mut self, ord: usize, items: &[Vec<Piece>]) -> Result<()> {
        let title_lines = self
            .ctx
            .lists
            .rows
            .get(&ord)
            .map(|r| r.title_lines.clone())
            .unwrap_or_default();
        if !title_lines.is_empty() && title_lines.len() != items.len() {
            return Err(format!(
                "list {ord}: title_lines must have one entry per cell"
            ));
        }
        if items.len() != POSITIONS.len() {
            return Err(format!("an items table has {} cells, not 4", items.len()));
        }
        let mut notes = Vec::new();
        let mut cells = String::new();
        let mut caption = String::new();
        for (n, item) in items.iter().enumerate() {
            let item = strip_notes(item.clone(), &mut notes);
            let lines = split_lines(&item);
            let number_at = lines
                .iter()
                .position(|l| is_number_line(l).is_some())
                .ok_or("a table cell has no number line")?;
            if number_at > 0 {
                if n != 0 {
                    return Err("a table cell other than the first has a lead-in".into());
                }
                let lead: Vec<String> = lines[..number_at]
                    .iter()
                    .map(|l| plain_html(l))
                    .collect::<Result<_>>()?;
                caption = lead.join(" ").replace("</b> <b>", " ");
            }
            let number = is_number_line(&lines[number_at]).unwrap();
            let rest: Vec<String> = lines[number_at + 1..]
                .iter()
                .map(|l| plain_html(l))
                .collect::<Result<_>>()?;
            let take = title_lines.get(n).copied().unwrap_or(1);
            if take == 0 || take > rest.len() {
                return Err(format!(
                    "list {ord}: cell {n} has fewer lines than its title"
                ));
            }
            let (title, body) = rest.split_at(take);
            cells.push_str(&figure_cell(n, &number, &[title.join(" ")], body));
        }
        self.emit_figure(&caption, &cells)?;
        self.relocate(&notes)
    }

    fn emit_figure(&mut self, caption: &str, cells: &str) -> Result<()> {
        let markers = self.markers();
        let caption = format!("{markers}{caption}").trim().to_string();
        let html = format!("{}{cells}</figure>", figure_open(&caption));
        self.tables += 1;
        self.push(Out::Figure(html))
    }

    fn pairs_table(&mut self, blocks: &[Block], i: usize) -> Result<Option<usize>> {
        let kind_at = |at: usize| -> Option<ListKind> {
            match &blocks.get(at)?.kind {
                Kind::List { ord, .. } => self.ctx.lists.rows.get(ord).map(|r| r.kind),
                _ => None,
            }
        };
        let (caption_at, start) = match (kind_at(i + 1), kind_at(i + 2)) {
            (Some(ListKind::Pairs), _) => (None, i),
            (_, Some(ListKind::PairsCaption)) => (Some(i), i + 1),
            _ => return Ok(None),
        };
        let mut caption = String::new();
        if let Some(c) = caption_at
            && let Kind::Para { pieces, .. } = &blocks[c].kind
        {
            caption = plain_html(pieces)?;
        }
        let mut cells = String::new();
        let mut notes = Vec::new();
        for n in 0..POSITIONS.len() {
            let (Kind::Para { pieces, .. }, Some(Kind::List { items, .. })) = (
                &blocks.get(start + 2 * n).ok_or("a table ends early")?.kind,
                blocks.get(start + 2 * n + 1).map(|b| &b.kind),
            ) else {
                return Err("a pairs table is not paragraph, list, paragraph, list".into());
            };
            let expected = if n == 0 {
                None
            } else {
                Some(ListKind::PairsCont)
            };
            if let Some(expected) = expected
                && kind_at(start + 2 * n + 1) != Some(expected)
            {
                return Err("a pairs table cell list has the wrong kind".into());
            }
            let lines = split_lines(pieces);
            let (first, rest) = lines.split_first().ok_or("an empty table title")?;
            let number = is_number_line(first).ok_or("a table title has no number")?;
            let title = rest
                .iter()
                .map(|l| plain_html(l))
                .collect::<Result<Vec<_>>>()?
                .join(" ");
            let mut spans = Vec::new();
            for item in items {
                let item = strip_notes(item.clone(), &mut notes);
                spans.push(plain_html(&item)?);
            }
            cells.push_str(&figure_cell(n, &number, &[title], &spans));
        }
        self.emit_figure(&caption, &cells)?;
        self.relocate(&notes)?;
        Ok(Some(start + 2 * POSITIONS.len() - i))
    }
}

fn number_notes(
    text: &str,
    stars: &mut usize,
    ids: &mut Vec<String>,
    pages: &mut Vec<String>,
    page: &mut String,
) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(NOTE_OPEN) {
        out.push_str(&rest[..at]);
        update_page(&rest[..at], page);
        let after = &rest[at + NOTE_OPEN.len_utf8()..];
        let end = after.find(NOTE_CLOSE).expect("closed placeholder");
        ids.push(after[..end].to_string());
        pages.push(page.clone());
        *stars += 1;
        let _ = write!(out, "[^{}]", "*".repeat(*stars));
        rest = &after[end + NOTE_CLOSE.len_utf8()..];
    }
    out.push_str(rest);
    update_page(rest, page);
    out
}

fn update_page(text: &str, page: &mut String) {
    let mut rest = text;
    while let Some(at) = rest.find("{{{ ") {
        let after = &rest[at + 4..];
        if let Some(end) = after.find(" }}}") {
            *page = after[..end].to_string();
            rest = &after[end + 4..];
        } else {
            break;
        }
    }
}

fn context_of(before: &str) -> String {
    let cleaned: String = before
        .chars()
        .filter(|c| {
            !matches!(
                *c,
                NOTE_OPEN | NOTE_CLOSE | ERRATUM_OPEN | ERRATUM_CLOSE | GAP_OPEN | GAP_CLOSE
            )
        })
        .collect();
    let chars: Vec<char> = cleaned.trim_end().chars().collect();
    let from = chars.len().saturating_sub(40);
    chars[from..]
        .iter()
        .collect::<String>()
        .trim_start()
        .to_string()
}

struct Records<'a> {
    errata: &'a [Erratum],
    gaps: &'a [GapRecord],
    erratum_rows: Vec<Option<ErratumRow>>,
    gap_rows: Vec<Option<GapRow>>,
}

impl Records<'_> {
    fn resolve(&mut self, text: &str, page: &mut String) -> Result<String> {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        loop {
            let e = rest.find(ERRATUM_OPEN);
            let g = rest.find(GAP_OPEN);
            let (at, is_erratum) = match (e, g) {
                (Some(e), Some(g)) if e < g => (e, true),
                (Some(_), Some(g)) => (g, false),
                (Some(e), None) => (e, true),
                (None, Some(g)) => (g, false),
                (None, None) => break,
            };
            out.push_str(&rest[..at]);
            update_page(&rest[..at], page);
            let (open_len, close) = if is_erratum {
                (ERRATUM_OPEN.len_utf8(), ERRATUM_CLOSE)
            } else {
                (GAP_OPEN.len_utf8(), GAP_CLOSE)
            };
            let after = &rest[at + open_len..];
            let end = after.find(close).ok_or("unterminated placeholder")?;
            let index: usize = after[..end].parse().map_err(|_| "bad placeholder index")?;
            let context = context_of(&out);
            if is_erratum {
                let e = &self.errata[index];
                self.erratum_rows[index] = Some(ErratumRow {
                    facs: e.facs.clone(),
                    page: page.clone(),
                    sic: e.sic.clone(),
                    corr: e.corr.clone(),
                    context,
                });
            } else {
                let g = &self.gaps[index];
                self.gap_rows[index] = Some(GapRow {
                    facs: g.facs.clone(),
                    page: page.clone(),
                    quantity: g.quantity.clone(),
                    unit: g.unit.clone(),
                    body: true,
                    context,
                });
                out.push('…');
            }
            rest = &after[end + close.len_utf8()..];
        }
        out.push_str(rest);
        update_page(rest, page);
        Ok(out)
    }
}

pub fn assemble(source: &Source, prepared: &Prepared, ctx: &Context) -> Result<Assembled> {
    let (ordered, lanes) = reorder_lanes(prepared.blocks.clone(), ctx)?;
    let mut asm = Assembler {
        ctx,
        prepared,
        nodes: Vec::new(),
        pending: Vec::new(),
        current: None,
        next_toc: 0,
        tables: 0,
    };
    asm.run(&ordered)?;
    if asm.next_toc != ctx.toc.len() {
        return Err(format!(
            "{} nodes were opened but the TOC has {}",
            asm.next_toc,
            ctx.toc.len()
        ));
    }
    let _ = asm.prepared;

    let mut records = Records {
        errata: &source.errata,
        gaps: &source.gaps,
        erratum_rows: source.errata.iter().map(|_| None).collect(),
        gap_rows: source.gaps.iter().map(|_| None).collect(),
    };
    let mut note_tracker = String::new();
    let mut page = String::new();
    let mut files = Vec::new();
    for node in &asm.nodes {
        let entry = &ctx.toc[node.toc_index];
        let mut stars = 0;
        let mut ids = Vec::new();
        let mut note_pages = Vec::new();
        let mut blocks = Vec::new();
        for o in &node.out {
            let raw = match o {
                Out::Heading(t) | Out::Text(t) | Out::Figure(t) => t.clone(),
                Out::Sep => "***".to_string(),
            };
            let numbered = number_notes(
                &raw,
                &mut stars,
                &mut ids,
                &mut note_pages,
                &mut note_tracker,
            );
            let resolved = records.resolve(&numbered, &mut page)?;
            blocks.push(resolved);
        }
        let mut defs = Vec::new();
        for (k, id) in ids.iter().enumerate() {
            let pieces = prepared
                .resolved_notes
                .get(id)
                .ok_or_else(|| format!("note {id} was never resolved"))?;
            let text = render::render(
                pieces,
                Options {
                    heading: false,
                    pages: ctx.pages,
                },
            )?;
            let mut note_page = note_pages[k].clone();
            let text = records.resolve(&text, &mut note_page)?;
            defs.push(format!("[^{}]: {text}", "*".repeat(k + 1)));
        }
        let mut text = format!(
            "---\nposition: {}\nlabel: {}\ndepth: {}\n",
            node.toc_index + 1,
            yaml_string(entry.3),
            entry.2
        );
        if let Some(p) = &entry.1 {
            let _ = writeln!(text, "aa_page: {}", yaml_string(p));
        }
        text.push_str("---\n\n");
        text.push_str(&blocks.join("\n\n"));
        text.push('\n');
        if !defs.is_empty() {
            text.push('\n');
            text.push_str(&defs.join("\n"));
            text.push('\n');
        }
        files.push(NodeFile {
            position: node.toc_index + 1,
            label: entry.3,
            depth: entry.2,
            page: entry.1.clone(),
            text: add_missing_stops(&escape_abbreviations(&text)),
        });
    }

    let mut errata = Vec::new();
    for (i, row) in records.erratum_rows.into_iter().enumerate() {
        errata.push(row.ok_or_else(|| format!("erratum {i} never reached the output"))?);
    }
    let mut gaps: Vec<GapRow> = records.gap_rows.into_iter().flatten().collect();
    for g in &source.gaps {
        if g.in_running_matter {
            gaps.push(GapRow {
                facs: g.facs.clone(),
                page: String::new(),
                quantity: g.quantity.clone(),
                unit: g.unit.clone(),
                body: false,
                context: g.context.clone(),
            });
        }
    }
    let tables = asm.tables;
    Ok(Assembled {
        nodes: files,
        errata,
        gaps,
        tables_rendered: tables,
        lanes_reordered: lanes,
    })
}

/// Abbreviations the shared splitter would take for a sentence end. Escaped
/// where they stand: "transſcendent." also ends real sentences.
const ABBREVIATIONS: [(&str, &str); 10] = [
    ("Koͤnigl. Staatsminiſter", "Koͤnigl\\. Staatsminiſter"),
    (
        "ihm eine transſcendent. Deduction",
        "ihm eine transſcendent\\. Deduction",
    ),
    ("Transſcendent. Deduction", "Transſcendent\\. Deduction"),
    ("Transſcendent. Doctrin", "Transſcendent\\. Doctrin"),
    ("empir. Grundſaͤtze", "empir\\. Grundſaͤtze"),
    ("z. V. den", "z\\. V. den"),
    ("Transſc. Deduction der", "Transſc\\. Deduction der"),
    ("Ovid. Metam", "Ovid\\. Metam"),
    ("S. 379. Zeile", "S. 379\\. Zeile"),
    ("ꝛc. Jahrhundert", "ꝛc\\. Jahrhundert"),
];

fn escape_abbreviations(text: &str) -> String {
    ABBREVIATIONS
        .iter()
        .fold(text.to_string(), |t, (from, to)| t.replace(from, to))
}

/// Full stops the 1781 print dropped, supplied in both German layers so that
/// their sentences pair one to one. The splitter doesn't see a stop the
/// transcription supplies in brackets, so that one gets a forced split.
const MISSING_STOPS: [(&str, &str); 7] = [
    ("moͤglich Der reine", "moͤglich. Der reine"),
    ("Deduction*** Wir", "Deduction***. Wir"),
    ("leer iſt Laſſe", "leer iſt. Laſſe"),
    ("moͤglich machen, Andere", "moͤglich machen. Andere"),
    ("verſetzen Ehe", "verſetzen. Ehe"),
    ("ſtellt Hier", "ſtellt. Hier"),
    ("Vernunft[.] Uebrigens", "Vernunft[.]||| Uebrigens"),
];

fn add_missing_stops(text: &str) -> String {
    MISSING_STOPS
        .iter()
        .fold(text.to_string(), |t, (from, to)| t.replace(from, to))
}

fn yaml_string(s: &str) -> String {
    if s.chars().all(|c| c.is_ascii_digit()) {
        s.to_string()
    } else {
        format!("\"{}\"", s.replace('"', "\\\""))
    }
}
