//! Applies hyphen decisions to piece streams and folds footnotes that run
//! across pages into one text. Page breaks that fall inside a joined word go
//! after the word.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::Result;
use crate::hyphen::{Case, Decision, Oracle, Outcome, Rulings, Via, decide, reading};
use crate::source::{NotePart, Piece};

pub struct Resolver<'a> {
    oracle: &'a Oracle,
    rulings: &'a Rulings,
    notes: &'a HashMap<String, NotePart>,
    facs: String,
    pub proposals: BTreeMap<(String, String, String), (Decision, String)>,
    pub resolved_notes: HashMap<String, Vec<Piece>>,
    pub joins_by_oracle: usize,
    pub decisions_by_ruling: usize,
    pub unsettled: usize,
    pub kept: usize,
    pub spaced: usize,
}

fn is_word_char(c: char) -> bool {
    c.is_alphabetic() || matches!(c, '\u{0364}' | '[' | ']')
}

fn leading_fragment(text: &str) -> &str {
    let end = text
        .char_indices()
        .find(|(_, c)| !is_word_char(*c))
        .map_or(text.len(), |(i, _)| i);
    &text[..end]
}

fn trailing_word(text: &str) -> &str {
    let start = text
        .char_indices()
        .rev()
        .find(|(_, c)| !(is_word_char(*c) || *c == '-'))
        .map_or(0, |(i, c)| i + c.len_utf8());
    &text[start..]
}

/// The TEI closes an emphasis at the foot of a page and reopens it on the next
/// even inside a word (`Phæno-` | `mena`). The word gets one span, and the page
/// break follows it and its punctuation.
fn rejoin_split_emphasis(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::with_capacity(pieces.len());
    let mut i = 0;
    while i < pieces.len() {
        let hyphenated = matches!(
            out.last(),
            Some(Piece::Text(t)) if t.len() > 1 && t.ends_with('-')
        );
        if hyphenated && let Piece::Close(style) = pieces[i] {
            let gap = pieces[i + 1..]
                .iter()
                .take_while(|p| match p {
                    Piece::Lb | Piece::Pb(_) => true,
                    Piece::Text(t) => t.trim().is_empty(),
                    _ => false,
                })
                .count();
            let (between, rest) = pieces[i + 1..].split_at(gap);
            let breaks: Vec<Piece> = between
                .iter()
                .filter(|p| matches!(p, Piece::Pb(_)))
                .cloned()
                .collect();
            if !breaks.is_empty()
                && let [
                    Piece::Open(reopened),
                    Piece::Text(right),
                    Piece::Close(_),
                    Piece::Text(after),
                    ..,
                ] = rest
                && *reopened == style
            {
                let tail = after.trim_start_matches(['.', ',', ';', ':']);
                let punctuation = &after[..after.len() - tail.len()];
                out.extend([
                    Piece::Lb,
                    Piece::Text(right.clone()),
                    Piece::Close(style),
                    Piece::Text(punctuation.to_string()),
                ]);
                out.extend(breaks);
                out.push(Piece::Text(tail.to_string()));
                i += 1 + gap + 4;
                continue;
            }
        }
        out.push(pieces[i].clone());
        i += 1;
    }
    out
}

impl<'a> Resolver<'a> {
    pub fn new(
        oracle: &'a Oracle,
        rulings: &'a Rulings,
        notes: &'a HashMap<String, NotePart>,
    ) -> Self {
        Resolver {
            oracle,
            rulings,
            notes,
            facs: String::new(),
            proposals: BTreeMap::new(),
            resolved_notes: HashMap::new(),
            joins_by_oracle: 0,
            decisions_by_ruling: 0,
            unsettled: 0,
            kept: 0,
            spaced: 0,
        }
    }

    pub fn set_page(&mut self, facs: &str) {
        self.facs = facs.to_string();
    }

    fn chain(&self, id: &str) -> Result<(Vec<Piece>, Vec<String>)> {
        let mut pieces = Vec::new();
        let mut parts = vec![id.to_string()];
        let mut current = id.to_string();
        loop {
            let part = self
                .notes
                .get(&current)
                .ok_or_else(|| format!("unknown note {current}"))?;
            pieces.extend(part.pieces.iter().cloned());
            let Some(next) = &part.next else { break };
            let continuation = self
                .notes
                .get(next)
                .ok_or_else(|| format!("note {current} continues in unknown {next}"))?;
            if continuation.prev.as_deref() != Some(current.as_str()) {
                return Err(format!("note {next} does not point back to {current}"));
            }
            pieces.push(Piece::Lb);
            parts.push(next.clone());
            current = next.clone();
        }
        Ok((pieces, parts))
    }

    pub fn resolve(&mut self, pieces: Vec<Piece>) -> Result<Vec<Piece>> {
        let mut pieces = rejoin_split_emphasis(pieces);
        let mut out: Vec<Piece> = Vec::with_capacity(pieces.len());
        let mut i = 0;
        while i < pieces.len() {
            match pieces[i].clone() {
                Piece::Pb(pb) => {
                    self.facs = pb.facs.clone();
                    out.push(Piece::Pb(pb));
                    i += 1;
                }
                Piece::Note(id) => {
                    if self.notes[&id].prev.is_none() {
                        let (chain, _) = self.chain(&id)?;
                        let facs = self.facs.clone();
                        let resolved = self.resolve(chain)?;
                        self.facs = facs;
                        self.resolved_notes.insert(id.clone(), resolved);
                        out.push(Piece::Note(id));
                    }
                    i += 1;
                }
                Piece::Text(text)
                    if text.trim_end().ends_with('-')
                        && matches!(pieces.get(i + 1), Some(Piece::Lb)) =>
                {
                    let mut k = i + 1;
                    let mut between = Vec::new();
                    while let Some(p) = pieces.get(k) {
                        match p {
                            Piece::Lb => {}
                            Piece::Text(t) if t.trim().is_empty() => {}
                            Piece::Note(id) if self.notes[id].prev.is_some() => {}
                            Piece::Pb(_) => between.push(p.clone()),
                            _ => break,
                        }
                        k += 1;
                    }
                    let open_at = matches!(pieces.get(k), Some(Piece::Open(_))).then_some(k);
                    if open_at.is_some() {
                        k += 1;
                    }
                    let Some(Piece::Text(right_text)) = pieces.get(k).cloned() else {
                        return Err(format!(
                            "line-end hyphen on {} after {:?} is followed by {:?}, not a word",
                            self.facs,
                            text.chars().rev().take(12).collect::<String>(),
                            pieces.get(k)
                        ));
                    };
                    let trimmed_right = right_text.trim_start();
                    let right = leading_fragment(trimmed_right).to_string();
                    let kept_left = text.trim_end();
                    let mut left = trailing_word(kept_left).to_string();
                    if kept_left == "-"
                        && let [.., Piece::Text(before), Piece::Close(_)] = out.as_slice()
                    {
                        left = format!("{}-", trailing_word(before.trim_end()));
                    }
                    if right.is_empty() || left.len() < 2 {
                        return Err(format!(
                            "line-end hyphen on {} between {left:?} and {:?} is not a word break",
                            self.facs,
                            trimmed_right.chars().take(12).collect::<String>()
                        ));
                    }
                    let case = Case {
                        facs: self.facs.clone(),
                        left: left.clone(),
                        right: right.clone(),
                    };
                    let (decision, via) = match decide(self.oracle, self.rulings, &case) {
                        Outcome::Settled(d, Via::Ruling) => {
                            self.decisions_by_ruling += 1;
                            (d, "ruling")
                        }
                        Outcome::Settled(d, Via::Oracle) => {
                            self.joins_by_oracle += 1;
                            (d, "oracle")
                        }
                        Outcome::Unsettled(d) => {
                            self.unsettled += 1;
                            self.proposals.insert(
                                (case.facs.clone(), left.clone(), right.clone()),
                                (d, reading(d, &left, &right)),
                            );
                            (d, "unsettled")
                        }
                    };
                    let _ = via;
                    let stem_len = kept_left.len() - 1;
                    let rest = &trimmed_right[right.len()..];
                    if let Some(open) = open_at {
                        let merge = decision == Decision::Join
                            && kept_left == "-"
                            && matches!(out.last(), Some(Piece::Close(_)));
                        if decision == Decision::Join && !merge {
                            return Err(format!(
                                "hyphen join into an emphasis on {} is not an emphasis-spanning word",
                                self.facs
                            ));
                        }
                        if merge {
                            out.pop();
                            out.push(Piece::Text(right));
                            for b in between {
                                out.push(b);
                            }
                            pieces[k] = Piece::Text(rest.to_string());
                            i = k;
                            let _ = open;
                            continue;
                        }
                        self.kept += 1;
                        out.push(Piece::Text(kept_left.to_string()));
                        for b in between {
                            out.push(b);
                        }
                        i = open;
                        continue;
                    }
                    match decision {
                        Decision::Join => {
                            out.push(Piece::Text(format!("{}{right}", &kept_left[..stem_len])));
                        }
                        Decision::Keep => {
                            self.kept += 1;
                            out.push(Piece::Text(format!("{kept_left}{right}")));
                        }
                        Decision::Space => {
                            self.spaced += 1;
                            out.push(Piece::Text(kept_left.to_string()));
                            out.push(Piece::Lb);
                            for b in between {
                                if let Piece::Pb(pb) = &b {
                                    self.facs = pb.facs.clone();
                                }
                                out.push(b);
                            }
                            pieces[k] = Piece::Text(trimmed_right.to_string());
                            i = k;
                            continue;
                        }
                    }
                    for b in between {
                        if let Piece::Pb(pb) = &b {
                            self.facs = pb.facs.clone();
                        }
                        out.push(b);
                    }
                    pieces[k] = Piece::Text(rest.to_string());
                    i = k;
                }
                other => {
                    out.push(other);
                    i += 1;
                }
            }
        }
        Ok(out)
    }

    pub fn consumed_note_ids(&self) -> Result<HashSet<String>> {
        let mut ids = HashSet::new();
        for id in self.resolved_notes.keys() {
            let (_, parts) = self.chain(id)?;
            ids.extend(parts);
        }
        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{PbRef, Style};

    #[test]
    fn a_word_split_by_a_page_break_gets_one_emphasis_span() {
        let pb = Piece::Pb(PbRef {
            facs: "f0279".into(),
            n: Some("249".into()),
            bracketed: false,
        });
        let text = |s: &str| Piece::Text(s.into());
        let rejoined = rejoin_split_emphasis(vec![
            Piece::Open(Style::I),
            text("Phæno-"),
            Piece::Close(Style::I),
            Piece::Lb,
            pb.clone(),
            Piece::Open(Style::I),
            text("mena"),
            Piece::Close(Style::I),
            text(". Wenn"),
        ]);
        assert_eq!(
            rejoined,
            [
                Piece::Open(Style::I),
                text("Phæno-"),
                Piece::Lb,
                text("mena"),
                Piece::Close(Style::I),
                text("."),
                pb,
                text(" Wenn"),
            ]
        );
    }
}
