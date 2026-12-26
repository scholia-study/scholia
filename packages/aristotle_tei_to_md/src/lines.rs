//! Exact Bekker lines.
//!
//! The TEI marks every fifth line only, and its column openings can stand up to
//! a line away from the printed one. A second transcription, one row per printed
//! line, settles where each mark belongs and which line a sentence opens on; no
//! text is taken from it.

use std::collections::HashMap;

use unicode_normalization::UnicodeNormalization;

use crate::tei::{Block, Line, Span, TextLine};

/// Letters only, without accents or case, so that the two transcriptions
/// compare equal across punctuation and elision marks.
fn fold(c: char) -> impl Iterator<Item = char> {
    c.to_lowercase()
        .nfd()
        .filter(|c| c.is_alphabetic() && !is_apostrophe(*c))
        .map(|c| if c == 'ς' { 'σ' } else { c })
        .collect::<Vec<_>>()
        .into_iter()
}

fn is_apostrophe(c: char) -> bool {
    matches!(c, '\u{02BC}' | '\u{2019}' | '\u{1FBD}')
}

pub struct Witness {
    letters: Vec<char>,
    line_of: Vec<Line>,
    first: HashMap<Line, usize>,
}

const CONTEXT: usize = 14;
const REACH: usize = 60;
/// A mark this little after the start of its line only skips the end of a word
/// broken across the lines.
const LONGEST_BROKEN_WORD: usize = 12;

impl Witness {
    /// `column<TAB>line<TAB>text` rows; `#` comments and unnumbered title rows
    /// are skipped.
    pub fn parse(tsv: &str) -> Result<Self, String> {
        let mut w = Self {
            letters: Vec::new(),
            line_of: Vec::new(),
            first: HashMap::new(),
        };
        for row in tsv.lines().filter(|r| !r.starts_with('#')) {
            let mut cols = row.splitn(3, '\t');
            let (Some(column), Some(n), Some(text)) = (cols.next(), cols.next(), cols.next())
            else {
                return Err(format!("bad witness row {row:?}"));
            };
            if !n.starts_with(|c: char| c.is_ascii_digit()) {
                continue;
            }
            let line = Line::new(column, n)?;
            w.first.entry(line).or_insert(w.letters.len());
            w.letters.extend(text.chars().flat_map(fold));
            w.line_of.resize(w.letters.len(), line);
        }
        Ok(w)
    }

    /// The line on which `context` stands, searched for around the place
    /// `distance` letters after `mark`.
    fn locate(&self, mark: Line, distance: usize, context: &[char]) -> Option<Line> {
        let near = self.first.get(&mark)? + distance;
        (0..=REACH)
            .flat_map(|d| [near.checked_sub(d), Some(near + d)])
            .flatten()
            .find(|&at| self.letters.get(at..at + context.len()) == Some(context))
            .map(|at| self.line_of[at])
    }

    /// Where `line` starts in `letters`, searched for around `near`.
    fn start_of(&self, line: Line, letters: &[char], near: usize) -> Option<usize> {
        let first = *self.first.get(&line)?;
        let context = &self.letters[first..(first + CONTEXT).min(self.letters.len())];
        (0..=REACH)
            .flat_map(|d| [near.checked_sub(d), Some(near + d)])
            .flatten()
            .find(|&at| letters.get(at..at + context.len()) == Some(context))
    }
}

/// A mark the TEI prints somewhere else than at the start of its line.
#[derive(Debug, PartialEq)]
pub struct Moved {
    pub line: Line,
    /// Letters from the TEI's place to the printed one.
    pub by: isize,
}

/// The TEI sometimes runs a stop into the next word, which would hide a
/// sentence end.
fn space_after_stops(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_alphabetic() && out.ends_with([',', '.', '·', ';']) {
            out.push(' ');
        }
        out.push(c);
    }
    out
}

/// Put every mark before the first word that begins on its printed line.
fn settle_marks(blocks: &[Block], witness: &Witness) -> Result<(Vec<Block>, Vec<Moved>), String> {
    let position = Position::new(blocks);
    let mut moved = Vec::new();
    let mut settled = Vec::new();
    for &(line, tei_at) in &position.marks {
        let at = witness
            .start_of(line, &position.letters, tei_at)
            .ok_or_else(|| format!("the start of {line} is not in the line witness"))?;
        settled.push((line, at));
        if at.abs_diff(tei_at) > LONGEST_BROKEN_WORD || at > tei_at {
            moved.push(Moved {
                line,
                by: at as isize - tei_at as isize,
            });
        }
    }

    let mut waiting = settled.into_iter().peekable();
    let mut at = 0usize;
    let mut out = blocks.to_vec();
    for line in out.iter_mut().flat_map(|b| &mut b.lines) {
        let text: String = line
            .spans
            .iter()
            .filter_map(|s| match s {
                Span::Text(t) => Some(t.as_str()),
                Span::Mark(_) => None,
            })
            .collect();
        let text = space_after_stops(&text);
        let mut spans = Vec::new();
        let mut run = String::new();
        for word in text.split_inclusive(char::is_whitespace) {
            if word.chars().any(char::is_alphabetic) {
                while let Some((mark, _)) = waiting.next_if(|(_, start)| *start <= at) {
                    if !run.is_empty() {
                        spans.push(Span::Text(std::mem::take(&mut run)));
                    }
                    spans.push(Span::Mark(mark));
                }
            }
            run.push_str(word);
            at += word.chars().flat_map(fold).count();
        }
        if !run.is_empty() {
            spans.push(Span::Text(run));
        }
        line.spans = spans;
    }
    match waiting.next() {
        Some((line, _)) => Err(format!("no word begins on or after {line}")),
        None => Ok((out, moved)),
    }
}

/// Whether a new sentence opens after `before`, by the same rule as
/// `common::sentences::split_sentences_grc`.
fn ends_sentence(before: &str) -> bool {
    let trimmed = before.trim_end();
    trimmed.len() < before.len() && trimmed.ends_with(['.', ';'])
}

/// A stop inside a closing editorial bracket, which the splitter does not see.
fn ends_bracketed_sentence(before: &str) -> bool {
    let trimmed = before.trim_end();
    trimmed.len() < before.len()
        && trimmed
            .strip_suffix([']', '⟩'])
            .is_some_and(|t| t.ends_with(['.', ';']))
}

struct Position {
    letters: Vec<char>,
    /// Every TEI mark with the count of letters before it.
    marks: Vec<(Line, usize)>,
}

impl Position {
    fn new(blocks: &[Block]) -> Self {
        let mut p = Self {
            letters: Vec::new(),
            marks: Vec::new(),
        };
        for span in blocks.iter().flat_map(|b| &b.lines).flat_map(|l| &l.spans) {
            match span {
                Span::Mark(line) => p.marks.push((*line, p.letters.len())),
                Span::Text(t) => p.letters.extend(t.chars().flat_map(fold)),
            }
        }
        p
    }

    /// The marks on either side of the letter at `at`.
    fn around(&self, at: usize) -> Option<((Line, usize), Option<Line>)> {
        let next = self.marks.partition_point(|(_, n)| *n <= at);
        let previous = *self.marks.get(next.checked_sub(1)?)?;
        Some((previous, self.marks.get(next).map(|(l, _)| *l)))
    }
}

/// Render every block to markdown lines with settled marks, adding the exact line wherever a
/// sentence opens on a line that is not already the one in force.
pub fn render(
    blocks: &[Block],
    witness: &Witness,
) -> Result<(Vec<Vec<String>>, Vec<Moved>), String> {
    let (blocks, moved) = settle_marks(blocks, witness)?;
    let position = Position::new(&blocks);
    let mut in_force: Option<Line> = None;
    let mut at = 0usize;
    let mut out = Vec::new();

    for block in &blocks {
        let mut rendered = Vec::new();
        for line in &block.lines {
            let mut r = LineRenderer {
                position: &position,
                witness,
                in_force: &mut in_force,
                at: &mut at,
            };
            rendered.push(r.render(line)?);
        }
        out.push(rendered);
    }
    Ok((out, moved))
}

struct LineRenderer<'a> {
    position: &'a Position,
    witness: &'a Witness,
    in_force: &'a mut Option<Line>,
    at: &'a mut usize,
}

impl LineRenderer<'_> {
    fn render(&mut self, line: &TextLine) -> Result<String, String> {
        let mut out = String::from(if line.verse { "+ " } else { "" });
        let mut plain = String::new();
        let mut opening = true;
        for span in &line.spans {
            match span {
                Span::Mark(mark) => {
                    *self.in_force = Some(*mark);
                    out.push_str(&marker(*mark));
                }
                Span::Text(text) => {
                    for c in text.chars() {
                        if !c.is_whitespace() {
                            if ends_bracketed_sentence(&plain) {
                                out.push_str("|||");
                                opening = true;
                            }
                            if opening || ends_sentence(&plain) {
                                if let Some(exact) = self.exact_line()? {
                                    out.push_str(&marker(exact));
                                }
                                opening = false;
                            }
                        }
                        out.push(c);
                        plain.push(c);
                        *self.at += fold(c).count();
                    }
                }
            }
        }
        Ok(out.trim_end().to_string())
    }

    /// The line the next letter stands on, unless it is the one in force.
    fn exact_line(&mut self) -> Result<Option<Line>, String> {
        let letters = &self.position.letters;
        let context = &letters[*self.at..(*self.at + CONTEXT).min(letters.len())];
        let opening: String = context.iter().collect();
        let ((mark, mark_at), next) = self
            .position
            .around(*self.at)
            .ok_or_else(|| format!("{opening} stands before the first line mark"))?;
        let exact = self
            .witness
            .locate(mark, *self.at - mark_at, context)
            .ok_or_else(|| format!("{opening} after {mark} is not in the line witness"))?;
        if next.is_some_and(|next| exact >= next) {
            return Err(format!(
                "{opening}: witness has {exact}, past the next mark"
            ));
        }
        if self.in_force.is_some_and(|current| exact <= current) {
            return Ok(None);
        }
        *self.in_force = Some(exact);
        Ok(Some(exact))
    }
}

fn marker(line: Line) -> String {
    format!("{{{{{{ {line} }}}}}} ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const WITNESS: &str = "# note\n\
        1094a\tt\tΑ\n\
        1094a\t1\tπᾶσα τέχνη καὶ πᾶσα\n\
        1094a\t2\tμέθοδος. ὁμοίως δὲ πρᾶξίς\n\
        1094a\t3\tτε; διὸ καλῶς ἀπεφήναντο\n";

    fn block(spans: Vec<Span>) -> Block {
        Block {
            book: 1,
            chapter: 1,
            lines: vec![TextLine {
                verse: false,
                spans,
            }],
        }
    }

    fn at(line: &str) -> Span {
        Span::Mark(Line::new("1094a", line).unwrap())
    }

    fn run(spans: Vec<Span>) -> (String, Vec<Moved>) {
        let witness = Witness::parse(WITNESS).unwrap();
        let (out, moved) = render(&[block(spans)], &witness).unwrap();
        (out[0].join("\n"), moved)
    }

    #[test]
    fn sentences_get_the_exact_line() {
        let (md, moved) = run(vec![
            at("1"),
            Span::Text(
                "πᾶσα τέχνη καὶ πᾶσα μέθοδος. ὁμοίως δὲ πρᾶξίς τε; διὸ καλῶς ἀπεφήναντο".into(),
            ),
        ]);
        assert_eq!(
            md,
            "{{{ 1094a1 }}} πᾶσα τέχνη καὶ πᾶσα μέθοδος. {{{ 1094a2 }}} ὁμοίως δὲ πρᾶξίς τε; \
             {{{ 1094a3 }}} διὸ καλῶς ἀπεφήναντο"
        );
        assert!(moved.is_empty());
    }

    #[test]
    fn a_mark_moves_to_the_first_word_of_its_printed_line() {
        let (md, moved) = run(vec![
            at("1"),
            Span::Text("πᾶσα τέχνη καὶ πᾶσα μέθοδος. ὁμοίως δὲ ".into()),
            at("3"),
            Span::Text("πρᾶξίς τε; διὸ καλῶς ἀπεφήναντο".into()),
        ]);
        assert_eq!(
            md,
            "{{{ 1094a1 }}} πᾶσα τέχνη καὶ πᾶσα μέθοδος. {{{ 1094a2 }}} ὁμοίως δὲ πρᾶξίς \
             {{{ 1094a3 }}} τε; διὸ καλῶς ἀπεφήναντο"
        );
        assert_eq!(moved.len(), 1);
        assert_eq!(moved[0].by, 6);
    }

    #[test]
    fn a_stop_run_into_the_next_word_is_spaced() {
        assert_eq!(
            space_after_stops("πορίζειν.ἅμα δὲ, καὶ"),
            "πορίζειν. ἅμα δὲ, καὶ"
        );
    }

    #[test]
    fn a_stop_inside_a_bracket_forces_a_split() {
        let (md, _) = run(vec![
            at("1"),
            Span::Text("[πᾶσα τέχνη καὶ πᾶσα μέθοδος.] ὁμοίως δὲ πρᾶξίς τε".into()),
        ]);
        assert!(md.contains("μέθοδος.] |||{{{ 1094a2 }}} ὁμοίως"), "{md}");
    }
}
