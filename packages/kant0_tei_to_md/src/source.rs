//! DTA base-format TEI → block stream. Only the element vocabulary
//! inventoried in the 1781 TEI is accepted; anything else is an error rather
//! than a guess. Running heads, catchwords and signatures (`<fw>`) are not
//! content and are dropped; the printed table of contents is excluded.

use std::collections::HashMap;

use roxmltree::{Document, Node};

use crate::Result;

const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Aq,
    Fr,
    G,
    B,
    I,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PbRef {
    pub facs: String,
    pub n: Option<String>,
    pub bracketed: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Piece {
    Text(String),
    Lb,
    Pb(PbRef),
    Open(Style),
    Close(Style),
    Note(String),
    Erratum(usize),
    Gap(usize),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lane {
    Left,
    Right,
}

#[derive(Debug, Clone)]
pub enum Kind {
    Pb(PbRef),
    Head {
        ord: usize,
        pieces: Vec<Piece>,
        id: Option<String>,
        prev: Option<String>,
    },
    SubHead(Vec<Piece>),
    Anchor(&'static str),
    Para {
        pieces: Vec<Piece>,
        id: Option<String>,
        prev: Option<String>,
        centered: bool,
    },
    List {
        ord: usize,
        items: Vec<Vec<Piece>>,
    },
    Sep,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub kind: Kind,
    pub lane: Option<Lane>,
}

#[derive(Debug)]
pub struct NotePart {
    pub pieces: Vec<Piece>,
    pub next: Option<String>,
    pub prev: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Erratum {
    pub facs: String,
    pub sic: String,
    pub corr: String,
}

#[derive(Debug, Clone)]
pub struct GapRecord {
    pub facs: String,
    pub quantity: String,
    pub unit: String,
    pub in_running_matter: bool,
    pub context: String,
}

#[derive(Debug, Default)]
pub struct Stats {
    pub running_heads: usize,
    pub catchwords: usize,
    pub signatures: usize,
    pub ornaments: usize,
    pub separators: usize,
    pub rules_dropped: usize,
    pub column_breaks: usize,
    pub contents_pages: Vec<String>,
}

#[derive(Debug)]
pub struct Source {
    pub blocks: Vec<Block>,
    pub notes: HashMap<String, NotePart>,
    pub errata: Vec<Erratum>,
    pub gaps: Vec<GapRecord>,
    pub stats: Stats,
}

struct Walker {
    source: Source,
    lane: Option<Lane>,
    facs: String,
    heads: usize,
    lists: usize,
    anonymous_notes: usize,
}

pub fn parse(xml: &str) -> Result<Source> {
    let doc = Document::parse(xml).map_err(|e| format!("XML: {e}"))?;
    let text = doc
        .descendants()
        .find(|n| n.has_tag_name("text"))
        .ok_or("no <text>")?;
    let mut walker = Walker {
        source: Source {
            blocks: Vec::new(),
            notes: HashMap::new(),
            errata: Vec::new(),
            gaps: Vec::new(),
            stats: Stats::default(),
        },
        lane: None,
        facs: String::new(),
        heads: 0,
        lists: 0,
        anonymous_notes: 0,
    };
    for part in text.children().filter(Node::is_element) {
        match part.tag_name().name() {
            "front" | "body" => walker.blocks(part)?,
            other => return Err(format!("unexpected <{other}> in <text>")),
        }
    }
    Ok(walker.source)
}

fn xml_id(node: Node) -> Option<String> {
    node.attribute((XML_NS, "id")).map(str::to_string)
}

fn link(node: Node, name: &str) -> Option<String> {
    node.attribute(name)
        .map(|v| v.trim_start_matches('#').to_string())
}

pub fn pb_ref(node: Node) -> Result<PbRef> {
    let facs = node
        .attribute("facs")
        .ok_or("<pb> without facs")?
        .trim_start_matches('#')
        .to_string();
    let n = node.attribute("n");
    let bracketed = n.is_some_and(|n| n.starts_with('['));
    let n = n.map(|n| n.trim_matches(|c| c == '[' || c == ']').to_string());
    Ok(PbRef { facs, n, bracketed })
}

fn style_of(rendition: Option<&str>) -> Result<Option<Style>> {
    Ok(match rendition {
        Some("#aq") => Some(Style::Aq),
        Some("#fr") => Some(Style::Fr),
        Some("#g") => Some(Style::G),
        Some("#b") => Some(Style::B),
        Some("#i") => Some(Style::I),
        Some("#in" | "#sup" | "#c" | "#et") => None,
        other => return Err(format!("unknown <hi rendition={other:?}>")),
    })
}

impl Walker {
    fn push(&mut self, kind: Kind) {
        let lane = self.lane;
        self.source.blocks.push(Block { kind, lane });
    }

    fn blocks(&mut self, parent: Node) -> Result<()> {
        let children: Vec<Node> = parent.children().collect();
        for (i, child) in children.iter().enumerate() {
            if child.is_text() {
                let t = child.text().unwrap_or("");
                if !t.trim().is_empty() {
                    return Err(format!("stray block-level text {t:?}"));
                }
                continue;
            }
            if !child.is_element() {
                continue;
            }
            self.block(*child, &children[i + 1..])?;
        }
        Ok(())
    }

    fn block(&mut self, child: Node, following: &[Node]) -> Result<()> {
        match child.tag_name().name() {
            "div" => match child.attribute("type") {
                Some("contents") => {
                    for pb in child.descendants().filter(|n| n.has_tag_name("pb")) {
                        self.source.stats.contents_pages.push(pb_ref(pb)?.facs);
                    }
                }
                Some("dedication") => {
                    self.push(Kind::Anchor("dedication"));
                    self.blocks(child)?;
                }
                Some(other) => return Err(format!("unknown <div type={other:?}>")),
                None => self.blocks(child)?,
            },
            "titlePage" => self.title_page(child)?,
            "opener" => {
                for salute in child.children().filter(|n| n.has_tag_name("salute")) {
                    let mut pieces = Vec::new();
                    self.inline(salute, &mut pieces, false)?;
                    self.push(Kind::SubHead(pieces));
                }
            }
            "closer" => self.closer(child)?,
            "head" => {
                let mut pieces = Vec::new();
                self.inline(child, &mut pieces, false)?;
                if pieces
                    .iter()
                    .any(|p| matches!(p, Piece::Pb(_) | Piece::Note(_)))
                {
                    return Err("pb or note inside <head>".into());
                }
                let ord = self.heads;
                self.heads += 1;
                self.push(Kind::Head {
                    ord,
                    pieces,
                    id: xml_id(child),
                    prev: link(child, "prev"),
                });
            }
            "p" => self.paragraph(child)?,
            "list" => {
                self.list(child)?;
            }
            "pb" => {
                let pb = pb_ref(child)?;
                self.facs = pb.facs.clone();
                self.lane = match pb.n.as_deref().and_then(|n| n.parse::<u32>().ok()) {
                    Some(n) if pb.bracketed && (426..=461).contains(&n) => {
                        Some(if n % 2 == 0 { Lane::Left } else { Lane::Right })
                    }
                    _ => None,
                };
                self.push(Kind::Pb(pb));
            }
            "fw" => self.running_matter(child)?,
            "lb" | "cb" => {}
            "figure" => self.ornament(child)?,
            "milestone" => {
                let next = following.iter().find(|n| n.is_element());
                if next.is_some_and(|n| n.has_tag_name("p")) {
                    self.source.stats.separators += 1;
                    self.push(Kind::Sep);
                } else {
                    self.source.stats.rules_dropped += 1;
                }
            }
            other => return Err(format!("unexpected block-level <{other}>")),
        }
        Ok(())
    }

    fn ornament(&mut self, node: Node) -> Result<()> {
        if node
            .children()
            .any(|c| c.is_element() || c.is_text() && !c.text().unwrap_or("").trim().is_empty())
        {
            return Err("non-empty <figure>".into());
        }
        self.source.stats.ornaments += 1;
        Ok(())
    }

    fn running_matter(&mut self, fw: Node) -> Result<()> {
        match fw.attribute("type") {
            Some("header") => self.source.stats.running_heads += 1,
            Some("catch") => self.source.stats.catchwords += 1,
            Some("sig") => self.source.stats.signatures += 1,
            other => return Err(format!("unknown <fw type={other:?}>")),
        }
        for gap in fw.descendants().filter(|n| n.has_tag_name("gap")) {
            let context: String = fw
                .descendants()
                .filter(|n| n.is_text())
                .map(|n| n.text().unwrap_or(""))
                .collect();
            self.source.gaps.push(GapRecord {
                facs: self.facs.clone(),
                quantity: gap.attribute("quantity").unwrap_or("").to_string(),
                unit: gap.attribute("unit").unwrap_or("").to_string(),
                in_running_matter: true,
                context: format!(
                    "<fw type={}> {}",
                    fw.attribute("type").unwrap_or(""),
                    context.trim()
                ),
            });
        }
        Ok(())
    }

    fn title_page(&mut self, page: Node) -> Result<()> {
        self.push(Kind::Anchor("title"));
        for part in page.children().filter(Node::is_element) {
            match part.tag_name().name() {
                "docTitle" => {
                    let mut pieces = Vec::new();
                    self.inline(part, &mut pieces, false)?;
                    self.push(Kind::SubHead(pieces));
                }
                "byline" | "docImprint" => {
                    let mut pieces = Vec::new();
                    self.inline(part, &mut pieces, false)?;
                    self.push(Kind::Para {
                        pieces,
                        id: None,
                        prev: None,
                        centered: true,
                    });
                }
                "milestone" => self.source.stats.rules_dropped += 1,
                "figure" => self.ornament(part)?,
                "lb" => {}
                other => return Err(format!("unexpected <{other}> in <titlePage>")),
            }
        }
        Ok(())
    }

    fn closer(&mut self, closer: Node) -> Result<()> {
        for part in closer.children().filter(Node::is_element) {
            match part.tag_name().name() {
                "salute" | "dateline" => {
                    let mut pieces = Vec::new();
                    self.inline(part, &mut pieces, false)?;
                    self.push(Kind::Para {
                        pieces,
                        id: None,
                        prev: None,
                        centered: false,
                    });
                }
                "cb" => self.source.stats.column_breaks += 1,
                "lb" => {}
                other => return Err(format!("unexpected <{other}> in <closer>")),
            }
        }
        Ok(())
    }

    fn paragraph(&mut self, p: Node) -> Result<()> {
        let centered = p.attribute("rendition") == Some("#c")
            || p.children()
                .any(|c| c.is_element() && c.attribute("rendition") == Some("#c"));
        if let Some(r) = p.attribute("rendition")
            && r != "#c"
        {
            return Err(format!("unknown <p rendition={r:?}>"));
        }
        let id = xml_id(p);
        let prev = link(p, "prev");
        let mut pieces = Vec::new();
        let mut first = true;
        for child in p.children() {
            if child.is_element() && child.has_tag_name("list") {
                self.flush_paragraph(
                    &mut pieces,
                    first.then(|| id.clone()).flatten(),
                    first.then(|| prev.clone()).flatten(),
                    centered,
                );
                first = false;
                self.list(child)?;
            } else {
                self.inline_child(child, &mut pieces, false)?;
            }
        }
        self.flush_paragraph(
            &mut pieces,
            first.then_some(id).flatten(),
            first.then_some(prev).flatten(),
            centered,
        );
        Ok(())
    }

    fn flush_paragraph(
        &mut self,
        pieces: &mut Vec<Piece>,
        id: Option<String>,
        prev: Option<String>,
        centered: bool,
    ) {
        let taken = std::mem::take(pieces);
        let visible = taken.iter().any(|p| match p {
            Piece::Text(t) => !t.trim().is_empty(),
            Piece::Lb => false,
            _ => true,
        });
        if visible {
            self.push(Kind::Para {
                pieces: taken,
                id,
                prev,
                centered,
            });
        }
    }

    fn list(&mut self, list: Node) -> Result<()> {
        let items = self.list_items(list)?;
        let ord = self.lists;
        self.lists += 1;
        self.push(Kind::List { ord, items });
        Ok(())
    }

    fn list_items(&mut self, list: Node) -> Result<Vec<Vec<Piece>>> {
        let mut items = Vec::new();
        for child in list.children() {
            if child.is_text() {
                if !child.text().unwrap_or("").trim().is_empty() {
                    return Err("stray text in <list>".into());
                }
            } else if child.is_element() {
                match child.tag_name().name() {
                    "item" => {
                        let mut pieces = Vec::new();
                        self.inline(child, &mut pieces, false)?;
                        items.push(pieces);
                    }
                    "lb" => {}
                    other => return Err(format!("unexpected <{other}> in <list>")),
                }
            }
        }
        Ok(items)
    }

    fn inline(&mut self, parent: Node, out: &mut Vec<Piece>, in_note: bool) -> Result<()> {
        for child in parent.children() {
            self.inline_child(child, out, in_note)?;
        }
        Ok(())
    }

    fn inline_child(&mut self, child: Node, out: &mut Vec<Piece>, in_note: bool) -> Result<()> {
        if child.is_text() {
            push_text(out, child.text().unwrap_or(""));
            return Ok(());
        }
        if !child.is_element() {
            return Ok(());
        }
        match child.tag_name().name() {
            "lb" => out.push(Piece::Lb),
            "pb" => {
                if in_note {
                    return Err("pb inside <note>".into());
                }
                let pb = pb_ref(child)?;
                if self.lane.is_some() {
                    return Err(format!(
                        "pb inside a paragraph of the antinomy lanes ({})",
                        pb.facs
                    ));
                }
                self.facs = pb.facs.clone();
                out.push(Piece::Pb(pb));
            }
            "fw" => self.running_matter(child)?,
            "hi" => {
                let style = style_of(child.attribute("rendition"))?;
                if let Some(s) = style {
                    out.push(Piece::Open(s));
                }
                self.inline(child, out, in_note)?;
                if let Some(s) = style {
                    out.push(Piece::Close(s));
                }
            }
            "supplied" => {
                push_text(out, "[");
                self.inline(child, out, in_note)?;
                push_text(out, "]");
            }
            "gap" => {
                let record = GapRecord {
                    facs: self.facs.clone(),
                    quantity: child.attribute("quantity").unwrap_or("").to_string(),
                    unit: child.attribute("unit").unwrap_or("").to_string(),
                    in_running_matter: false,
                    context: String::new(),
                };
                self.source.gaps.push(record);
                out.push(Piece::Gap(self.source.gaps.len() - 1));
            }
            "titlePart" | "docAuthor" | "pubPlace" | "publisher" | "docDate" => {
                self.inline(child, out, in_note)?
            }
            "choice" => self.choice(child, out, in_note)?,
            "note" => self.note(child, out, in_note)?,
            other => return Err(format!("unexpected inline <{other}>")),
        }
        Ok(())
    }

    fn choice(&mut self, choice: Node, out: &mut Vec<Piece>, in_note: bool) -> Result<()> {
        let mut sic = None;
        let mut corr = None;
        for child in choice.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "sic" => sic = Some(child),
                "corr" => corr = Some(child),
                other => return Err(format!("unexpected <{other}> in <choice>")),
            }
        }
        let (Some(sic), Some(corr)) = (sic, corr) else {
            return Err("<choice> without both <sic> and <corr>".into());
        };
        let facs = self.facs.clone();
        let record = Erratum {
            facs,
            sic: plain_text(sic),
            corr: plain_text(corr),
        };
        self.source.errata.push(record);
        let index = self.source.errata.len() - 1;
        self.inline(sic, out, in_note)?;
        out.push(Piece::Erratum(index));
        Ok(())
    }

    fn note(&mut self, note: Node, out: &mut Vec<Piece>, in_note: bool) -> Result<()> {
        if in_note {
            return Err("nested <note>".into());
        }
        if note.attribute("place") != Some("foot") {
            return Err("<note> that is not place=foot".into());
        }
        let id = xml_id(note).unwrap_or_else(|| {
            self.anonymous_notes += 1;
            format!("auto-{}", self.anonymous_notes)
        });
        let mut pieces = Vec::new();
        self.inline(note, &mut pieces, true)?;
        let part = NotePart {
            pieces,
            next: link(note, "next"),
            prev: link(note, "prev"),
        };
        if self.source.notes.insert(id.clone(), part).is_some() {
            return Err(format!("duplicate note id {id}"));
        }
        out.push(Piece::Note(id));
        Ok(())
    }
}

fn push_text(out: &mut Vec<Piece>, raw: &str) {
    let mut text = String::new();
    let mut space = false;
    for c in raw.chars() {
        if c.is_whitespace() {
            space = true;
        } else {
            if space {
                text.push(' ');
                space = false;
            }
            text.push(c);
        }
    }
    if space {
        text.push(' ');
    }
    if text.is_empty() {
        return;
    }
    match out.last_mut() {
        Some(Piece::Text(prev)) => {
            prev.push_str(&text);
            while prev.contains("  ") {
                *prev = prev.replace("  ", " ");
            }
        }
        _ => out.push(Piece::Text(text)),
    }
}

fn plain_text(node: Node) -> String {
    let raw: String = node
        .descendants()
        .filter(|n| n.is_text())
        .map(|n| n.text().unwrap_or(""))
        .collect();
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn flatten_plain(pieces: &[Piece]) -> String {
    let mut s = String::new();
    for p in pieces {
        match p {
            Piece::Text(t) => s.push_str(t),
            Piece::Lb => {
                if s.ends_with('-') {
                    s.pop();
                } else {
                    s.push(' ');
                }
            }
            _ => {}
        }
    }
    s.trim().to_string()
}
