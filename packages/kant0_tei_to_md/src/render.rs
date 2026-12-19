//! Pieces → curated markdown. Footnote references, errata and gaps are left
//! as private-use placeholders; numbering and table rows are settled once a
//! node's blocks are known.

use crate::Result;
use crate::pages::Pages;
use crate::source::{PbRef, Piece, Style};

pub const NOTE_OPEN: char = '\u{E000}';
pub const NOTE_CLOSE: char = '\u{E001}';
pub const ERRATUM_OPEN: char = '\u{E002}';
pub const ERRATUM_CLOSE: char = '\u{E003}';
pub const GAP_OPEN: char = '\u{E004}';
pub const GAP_CLOSE: char = '\u{E005}';

#[derive(Clone, Copy)]
pub struct Options<'a> {
    pub heading: bool,
    pub pages: &'a Pages,
}

pub fn marker(label: &str) -> String {
    format!("{{{{{{ {label} }}}}}}")
}

fn marks(style: Style) -> &'static str {
    match style {
        Style::Aq => "_",
        Style::Fr | Style::G => "***",
        Style::B => "**",
        Style::I => "*",
    }
}

struct Frame {
    style: Style,
    rendered: bool,
    start: usize,
    content_start: usize,
}

struct Writer {
    out: String,
    stack: Vec<Frame>,
}

impl Writer {
    fn open(&mut self, style: Style, heading: bool) {
        let inside_sperrdruck = self
            .stack
            .iter()
            .any(|f| f.rendered && matches!(f.style, Style::Fr | Style::G));
        let rendered = !(heading && matches!(style, Style::Fr | Style::G | Style::B)
            || style == Style::B && inside_sperrdruck);
        let start = self.out.len();
        if rendered {
            self.out.push_str(marks(style));
        }
        self.stack.push(Frame {
            style,
            rendered,
            start,
            content_start: self.out.len(),
        });
    }

    fn close(&mut self) {
        let frame = self.stack.pop().expect("balanced emphasis");
        if !frame.rendered {
            return;
        }
        let content = self.out.split_off(frame.content_start);
        self.out.truncate(frame.start);
        let trimmed = content.trim();
        if trimmed.is_empty() {
            self.out.push_str(&content);
            return;
        }
        if frame.style == Style::B && content.contains('*') {
            self.out.push_str(&content);
            return;
        }
        let lead = &content[..content.len() - content.trim_start().len()];
        let trail = &content[content.trim_end().len()..];
        let mark = marks(frame.style);
        self.out.push_str(lead);
        self.out.push_str(mark);
        self.out.push_str(trimmed);
        self.out.push_str(mark);
        self.out.push_str(trail);
    }

    fn page_break(&mut self, label: &str, heading: bool) {
        let mut reopen = Vec::new();
        while let Some(top) = self.stack.last() {
            reopen.push((top.style, top.rendered));
            self.close();
        }
        self.out.push(' ');
        self.out.push_str(&marker(label));
        self.out.push(' ');
        for (style, _) in reopen.into_iter().rev() {
            self.open(style, heading);
        }
    }
}

pub fn label_of(pages: &Pages, pb: &PbRef) -> Result<Option<String>> {
    pages.label_for(pb)
}

pub fn render(pieces: &[Piece], options: Options) -> Result<String> {
    let mut w = Writer {
        out: String::new(),
        stack: Vec::new(),
    };
    for piece in pieces {
        match piece {
            Piece::Text(t) => w.out.push_str(t),
            Piece::Lb => w.out.push(' '),
            Piece::Pb(pb) => {
                if let Some(label) = label_of(options.pages, pb)? {
                    w.page_break(&label, options.heading);
                }
            }
            Piece::Open(s) => w.open(*s, options.heading),
            Piece::Close(_) => w.close(),
            Piece::Note(id) => {
                w.out.push(NOTE_OPEN);
                w.out.push_str(id);
                w.out.push(NOTE_CLOSE);
            }
            Piece::Erratum(i) => {
                w.out.push(ERRATUM_OPEN);
                w.out.push_str(&i.to_string());
                w.out.push(ERRATUM_CLOSE);
            }
            Piece::Gap(i) => {
                w.out.push(GAP_OPEN);
                w.out.push_str(&i.to_string());
                w.out.push(GAP_CLOSE);
            }
        }
    }
    if !w.stack.is_empty() {
        return Err("unbalanced emphasis".into());
    }
    let mut text = w.out;
    while text.contains("  ") {
        text = text.replace("  ", " ");
    }
    let text = text.trim().to_string();
    Ok(text)
}

pub fn plain_html(pieces: &[Piece]) -> Result<String> {
    let mut out = String::new();
    let mut stack: Vec<Option<&'static str>> = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Text(t) => out.push_str(t),
            Piece::Lb => out.push(' '),
            Piece::Open(s) => {
                let tag = match s {
                    Style::Aq | Style::I => Some("i"),
                    Style::Fr | Style::G => Some("b"),
                    Style::B => None,
                };
                if let Some(tag) = tag {
                    out.push_str(&format!("<{tag}>"));
                }
                stack.push(tag);
            }
            Piece::Close(_) => {
                if let Some(Some(tag)) = stack.pop() {
                    out.push_str(&format!("</{tag}>"));
                }
            }
            Piece::Pb(_) => return Err("page break inside a table cell".into()),
            Piece::Note(_) | Piece::Erratum(_) | Piece::Gap(_) => {
                return Err("note, erratum or gap inside a table cell".into());
            }
        }
    }
    let mut text = out;
    while text.contains("  ") {
        text = text.replace("  ", " ");
    }
    let text = text.trim().to_string();
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render_with(heading: bool) -> String {
        let pages = Pages::default();
        let pieces = vec![
            Piece::Open(Style::Fr),
            Piece::Text("Der ".into()),
            Piece::Close(Style::Fr),
            Piece::Open(Style::Aq),
            Piece::Text("a priori".into()),
            Piece::Close(Style::Aq),
        ];
        render(
            &pieces,
            Options {
                heading,
                pages: &pages,
            },
        )
        .unwrap()
    }

    #[test]
    fn headings_drop_sperrdruck_and_keep_latin() {
        assert_eq!(render_with(true), "Der _a priori_");
    }

    #[test]
    fn body_text_keeps_sperrdruck() {
        assert_eq!(render_with(false), "***Der*** _a priori_");
    }
}
