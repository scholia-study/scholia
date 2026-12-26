//! Perseus EpiDoc TEI → a flat list of blocks (paragraphs and the verse inside
//! them). Tag shapes the *Ethics* file does not use stop the run.

use std::collections::HashMap;
use std::sync::LazyLock;

use common::greek::normalize_greek;
use regex::Regex;

static TOKEN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<(/?)([A-Za-z]+)([^>]*?)(/?)>|[^<]+").unwrap());
static ATTR_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"([\w:]+)="([^"]*)""#).unwrap());

/// A Bekker page, column and line, e.g. `1094a18`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Line {
    pub page: u16,
    pub column: char,
    pub line: u8,
}

impl Line {
    pub fn new(column: &str, line: &str) -> Result<Self, String> {
        let bad = || format!("bad Bekker reference {column:?} line {line:?}");
        let letter = column.chars().last().ok_or_else(bad)?;
        if !matches!(letter, 'a' | 'b') {
            return Err(bad());
        }
        Ok(Self {
            page: column[..column.len() - 1].parse().map_err(|_| bad())?,
            column: letter,
            line: line.parse().map_err(|_| bad())?,
        })
    }
}

impl std::fmt::Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}{}", self.page, self.column, self.line)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Span {
    Text(String),
    Mark(Line),
}

/// One output line: a stretch of prose, or one line of verse.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct TextLine {
    pub verse: bool,
    pub spans: Vec<Span>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub book: usize,
    pub chapter: usize,
    pub lines: Vec<TextLine>,
}

/// A source Perseus identified for a quotation. Recorded for the footnotes we
/// write ourselves, never published.
#[derive(Debug, PartialEq)]
pub struct Note {
    pub at: Option<Line>,
    pub text: String,
}

#[derive(Default)]
struct Walker {
    book: usize,
    chapter: usize,
    column: Option<String>,
    last_mark: Option<Line>,
    /// A mark waits for the next word, so that it never trails the text before
    /// a verse line or the end of a paragraph.
    pending: Option<Line>,
    block: Option<Block>,
    blocks: Vec<Block>,
    notes: Vec<Note>,
}

impl Walker {
    fn open_block(&mut self) {
        self.close_block();
        self.block = Some(Block {
            book: self.book,
            chapter: self.chapter,
            lines: vec![TextLine::default()],
        });
    }

    fn close_block(&mut self) {
        if let Some(mut block) = self.block.take() {
            block.lines.retain(|l| !l.spans.is_empty());
            if !block.lines.is_empty() {
                self.blocks.push(block);
            }
        }
    }

    fn open_verse_line(&mut self) -> Result<(), String> {
        let block = self.block.as_mut().ok_or("verse outside a paragraph")?;
        block.lines.push(TextLine {
            verse: true,
            spans: Vec::new(),
        });
        Ok(())
    }

    fn text(&mut self, raw: &str) -> Result<(), String> {
        let text = raw.split_whitespace().collect::<Vec<_>>().join(" ");
        let Some(block) = self.block.as_mut() else {
            return if text.is_empty() {
                Ok(())
            } else {
                Err(format!("text outside a paragraph: {text:?}"))
            };
        };
        let spans = &mut block.lines.last_mut().expect("a block has a line").spans;
        let (lead, trail) = (
            raw.starts_with(char::is_whitespace),
            raw.ends_with(char::is_whitespace),
        );
        if text.is_empty() {
            if !raw.is_empty() {
                push_space(spans);
            }
            return Ok(());
        }
        if lead {
            push_space(spans);
        }
        if let Some(mark) = self.pending.take() {
            let mid_word = !lead
                && matches!(spans.last(), Some(Span::Text(t)) if t.ends_with(char::is_alphabetic));
            if mid_word {
                return Err(format!("line mark {mark} falls inside a word"));
            }
            spans.push(Span::Mark(mark));
        }
        push_text(spans, &normalize_greek(&text));
        if trail {
            push_space(spans);
        }
        Ok(())
    }

    fn milestone(&mut self, attrs: &HashMap<&str, &str>) -> Result<(), String> {
        if attrs.get("resp") != Some(&"Bekker") {
            return Err(format!("unexpected milestone {attrs:?}"));
        }
        let n = *attrs.get("n").ok_or("milestone without n")?;
        match attrs.get("unit") {
            Some(&"page") => self.column = Some(n.to_string()),
            Some(&"line") => {
                let column = self.column.as_deref().ok_or("line before any column")?;
                let mark = Line::new(column, n)?;
                if self.last_mark.is_some_and(|last| mark <= last) {
                    return Err(format!("line mark {mark} is out of order"));
                }
                self.last_mark = Some(mark);
                if let Some(skipped) = self.pending.replace(mark) {
                    return Err(format!("no text between {skipped} and {mark}"));
                }
            }
            other => return Err(format!("unexpected milestone unit {other:?}")),
        }
        Ok(())
    }
}

fn push_text(spans: &mut Vec<Span>, text: &str) {
    match spans.last_mut() {
        Some(Span::Text(t)) => t.push_str(text),
        _ => spans.push(Span::Text(text.to_string())),
    }
}

fn push_space(spans: &mut [Span]) {
    if let Some(Span::Text(t)) = spans.last_mut()
        && !t.ends_with(' ')
    {
        t.push(' ');
    }
}

fn expect_div(attrs: &HashMap<&str, &str>) -> Result<(), String> {
    match (attrs.get("type").copied(), attrs.get("subtype").copied()) {
        (Some("edition"), None) | (Some("textpart"), Some("book" | "section")) => Ok(()),
        other => Err(format!("unexpected div {other:?}")),
    }
}

/// Blocks and notes of Books I to `through_book`.
pub fn parse(xml: &str, through_book: usize) -> Result<(Vec<Block>, Vec<Note>), String> {
    let start = xml.find("<body").ok_or("no <body>")?;
    let end = xml.find("</body>").ok_or("no </body>")?;
    let body = &xml[start..end];
    let body = &body[body.find('>').ok_or("unterminated <body>")? + 1..];

    let mut w = Walker::default();
    let mut open: Vec<String> = Vec::new();
    let mut note: Option<String> = None;

    for caps in TOKEN_RE.captures_iter(body) {
        let Some(name) = caps.get(2).map(|m| m.as_str()) else {
            match note.as_mut() {
                Some(n) => n.push_str(&caps[0]),
                None => w.text(&caps[0])?,
            }
            continue;
        };
        let closing = &caps[1] == "/";
        let empty = &caps[4] == "/";
        let attrs: HashMap<&str, &str> = ATTR_RE
            .captures_iter(caps.get(3).map_or("", |m| m.as_str()))
            .map(|c| (c.get(1).unwrap().as_str(), c.get(2).unwrap().as_str()))
            .collect();

        if closing {
            let expected = open.pop().ok_or_else(|| format!("stray </{name}>"))?;
            if expected != name {
                return Err(format!("</{name}> closes <{expected}>"));
            }
        } else if !empty {
            open.push(name.to_string());
        }

        match (name, closing) {
            ("div", false) => {
                expect_div(&attrs)?;
                let n = attrs.get("n").and_then(|n| n.parse().ok());
                match attrs.get("subtype") {
                    Some(&"book") => {
                        w.book = n.ok_or("book without a number")?;
                        w.chapter = 0;
                        if w.book > through_book {
                            break;
                        }
                    }
                    Some(&"section") => w.chapter = n.ok_or("chapter without a number")?,
                    _ => {}
                }
            }
            ("p", false) => w.open_block(),
            ("p", true) => w.close_block(),
            ("l", false) => w.open_verse_line()?,
            // Prose after verse opens a new block: left in the same one it
            // would be stored as part of the last verse line.
            ("lg", true) => w.open_block(),
            ("milestone", false) => w.milestone(&attrs)?,
            ("add", false) => w.text("⟨")?,
            ("add", true) => w.text("⟩")?,
            ("del", false) => w.text("[")?,
            ("del", true) => w.text("]")?,
            ("note", false) => note = Some(String::new()),
            ("note", true) => {
                let text = note.take().ok_or("stray </note>")?;
                w.notes.push(Note {
                    at: w.last_mark,
                    text: text.split_whitespace().collect::<Vec<_>>().join(" "),
                });
            }
            ("div" | "l" | "quote", true) | ("lg" | "quote", false) => {}
            ("bibl", _) if note.is_some() => {}
            ("gap", false) if attrs.get("reason") == Some(&"ellipsis") => w.text("…")?,
            // A lacuna, which Bywater prints as two asterisks.
            ("gap", false) if attrs.get("rend").is_some_and(|r| r.trim() == "* *") => {
                w.text("…")?
            }
            _ => return Err(format!("unhandled {}", &caps[0])),
        }
    }
    if let Some(mark) = w.pending {
        return Err(format!("no text after {mark}"));
    }
    Ok((w.blocks, w.notes))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wrap(inner: &str) -> String {
        format!(
            r#"<body><div type="edition"><div type="textpart" subtype="book" n="1"><div type="textpart" subtype="section" n="1">{inner}</div></div></div></body>"#
        )
    }

    const OPENING: &str = r#"<milestone unit="page" resp="Bekker" n="1094a"/><milestone unit="line" resp="Bekker" n="1"/>"#;

    fn mark(line: &str) -> Span {
        Span::Mark(Line::new("1094a", line).unwrap())
    }

    #[test]
    fn a_mark_waits_for_the_verse_line_it_precedes() {
        let xml = wrap(&format!(
            r#"<p>{OPENING}ἔφη· <milestone unit="line" resp="Bekker" n="5"/><quote><lg><l>οὗτος μὲν</l></lg></quote> ἅπαντα</p>"#
        ));
        let (blocks, _) = parse(&xml, 1).unwrap();
        assert_eq!(blocks.len(), 2, "prose after verse is its own block");
        assert_eq!(
            blocks[0].lines[0].spans,
            [mark("1"), Span::Text("ἔφη· ".into())]
        );
        assert!(blocks[0].lines[1].verse);
        assert_eq!(
            blocks[0].lines[1].spans,
            [mark("5"), Span::Text("οὗτος μὲν".into())]
        );
        assert!(!blocks[1].lines[0].verse);
    }

    #[test]
    fn brackets_and_notes() {
        let xml = wrap(&format!(
            r#"<p>{OPENING}τῶν <add>καὶ</add> καθʼ <del>ὁ</del>, <note resp="Perseus"> <bibl n="x">Hom. Il. 1</bibl> </note>οὕτω</p>"#
        ));
        let (blocks, notes) = parse(&xml, 1).unwrap();
        assert_eq!(
            blocks[0].lines[0].spans[1],
            Span::Text("τῶν ⟨καὶ⟩ καθ’ [ὁ], οὕτω".into())
        );
        assert_eq!(notes[0].text, "Hom. Il. 1");
    }

    #[test]
    fn unknown_shapes_stop_the_run() {
        for inner in [
            "<foreign>x</foreign>",
            r#"<gap reason="illegible"/>"#,
            r#"<milestone unit="section" resp="Stephanus" n="1"/>"#,
        ] {
            let xml = wrap(&format!("<p>{OPENING}α {inner}</p>"));
            assert!(parse(&xml, 1).is_err(), "{inner}");
        }
    }

    #[test]
    fn a_repeated_line_mark_is_refused() {
        let xml = wrap(&format!("<p>{OPENING}α {OPENING}β</p>"));
        assert!(parse(&xml, 1).unwrap_err().contains("out of order"));
    }
}
