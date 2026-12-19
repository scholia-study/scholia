//! Document-order preparation: continuation paragraphs and headings are
//! merged into their first part, then line-end hyphens and cross-page
//! footnotes are resolved.

use std::collections::{BTreeMap, HashMap};

use crate::Result;
use crate::hyphen::{Decision, Oracle, Rulings};
use crate::resolve::Resolver;
use crate::source::{Block, Kind, PbRef, Piece, Source};

pub struct Prepared {
    pub blocks: Vec<Block>,
    pub continued_heads: Vec<usize>,
    pub resolved_notes: HashMap<String, Vec<Piece>>,
    pub proposals: BTreeMap<(String, String, String), (Decision, String)>,
    pub counts: HyphenCounts,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct HyphenCounts {
    pub by_oracle: usize,
    pub by_ruling: usize,
    pub unsettled: usize,
    pub kept: usize,
    pub spaced: usize,
}

fn visible(pieces: &[Piece]) -> bool {
    pieces.iter().any(|p| match p {
        Piece::Text(t) => !t.trim().is_empty(),
        Piece::Lb | Piece::Pb(_) => false,
        _ => true,
    })
}

fn merge_continuations(blocks: Vec<Block>) -> Result<(Vec<Block>, Vec<usize>)> {
    let mut out: Vec<Block> = Vec::with_capacity(blocks.len());
    let mut continued_heads = Vec::new();
    for block in blocks {
        match block.kind {
            Kind::Para {
                pieces,
                id: part_id,
                prev: Some(prev),
                ..
            } => {
                let mut pbs = Vec::new();
                while matches!(
                    out.last(),
                    Some(Block {
                        kind: Kind::Pb(_),
                        ..
                    })
                ) {
                    if let Some(Block {
                        kind: Kind::Pb(pb), ..
                    }) = out.pop()
                    {
                        pbs.push(Piece::Pb(pb));
                    }
                }
                pbs.reverse();
                let target = out.iter_mut().rev().find_map(|b| match &mut b.kind {
                    Kind::Para { pieces, id, .. } if id.as_deref() == Some(prev.as_str()) => {
                        Some((pieces, id))
                    }
                    _ => None,
                });
                let Some((target, target_id)) = target else {
                    return Err(format!("paragraph continues unknown paragraph {prev}"));
                };
                target.push(Piece::Lb);
                target.extend(pbs);
                target.extend(pieces);
                *target_id = part_id;
            }
            Kind::Head {
                ord,
                pieces,
                id: part_id,
                prev: Some(prev),
            } => {
                let target = out.iter_mut().rev().find_map(|b| match &mut b.kind {
                    Kind::Head { pieces, id, .. } if id.as_deref() == Some(prev.as_str()) => {
                        Some((pieces, id))
                    }
                    _ => None,
                });
                let Some((target, target_id)) = target else {
                    return Err(format!("heading continues unknown heading {prev}"));
                };
                target.push(Piece::Lb);
                target.extend(pieces);
                *target_id = part_id;
                continued_heads.push(ord);
            }
            _ => out.push(block),
        }
    }
    Ok((out, continued_heads))
}

const CLOSING: [char; 8] = [',', '.', ';', ':', ')', ']', '!', '?'];

pub fn lift_punctuation(pieces: Vec<Piece>) -> (Vec<Piece>, bool) {
    let mut out: Vec<Piece> = Vec::with_capacity(pieces.len());
    let mut ends_on_marker = false;
    let mut i = 0;
    while i < pieces.len() {
        let Piece::Pb(_) = &pieces[i] else {
            out.push(pieces[i].clone());
            i += 1;
            continue;
        };
        let mut j = i + 1;
        while matches!(pieces.get(j), Some(Piece::Close(_))) {
            j += 1;
        }
        let Some(Piece::Text(text)) = pieces.get(j) else {
            out.push(pieces[i].clone());
            i += 1;
            continue;
        };
        if !text.starts_with(CLOSING) {
            out.push(pieces[i].clone());
            i += 1;
            continue;
        }
        let split = text
            .find(|c: char| !CLOSING.contains(&c))
            .unwrap_or(text.len());
        let (closing, rest) = text.split_at(split);
        loop {
            match out.last_mut() {
                Some(Piece::Lb) => {
                    out.pop();
                }
                Some(Piece::Text(t)) => {
                    t.truncate(t.trim_end().len());
                    if t.is_empty() {
                        out.pop();
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        out.extend(pieces[i + 1..j].iter().cloned());
        out.push(Piece::Text(closing.to_string()));
        out.push(pieces[i].clone());
        if !rest.is_empty() {
            out.push(Piece::Text(rest.to_string()));
        }
        ends_on_marker = j + 1 == pieces.len() && rest.is_empty();
        i = j + 1;
    }
    (out, ends_on_marker)
}

pub fn build_oracle(source: &Source, extra_texts: &[String]) -> Oracle {
    let mut oracle = Oracle::default();
    for block in &source.blocks {
        match &block.kind {
            Kind::Head { pieces, .. } | Kind::SubHead(pieces) | Kind::Para { pieces, .. } => {
                oracle.add_pieces(pieces);
            }
            Kind::List { items, .. } => items.iter().for_each(|i| oracle.add_pieces(i)),
            _ => {}
        }
    }
    for note in source.notes.values() {
        oracle.add_pieces(&note.pieces);
    }
    for text in extra_texts {
        oracle.add_text(text);
    }
    oracle
}

pub fn prepare(source: &Source, oracle: &Oracle, rulings: &Rulings) -> Result<Prepared> {
    let (mut blocks, continued_heads) = merge_continuations(source.blocks.clone())?;
    let mut resolver = Resolver::new(oracle, rulings, &source.notes);
    let mut tails: Vec<Option<PbRef>> = vec![None; blocks.len()];
    for (index, block) in blocks.iter_mut().enumerate() {
        match &mut block.kind {
            Kind::Pb(pb) => resolver.set_page(&pb.facs),
            Kind::Head { pieces, .. } | Kind::SubHead(pieces) => {
                *pieces = lift_punctuation(resolver.resolve(std::mem::take(pieces))?).0;
            }
            Kind::Para { pieces, .. } => {
                let (mut lifted, ends_on_marker) =
                    lift_punctuation(resolver.resolve(std::mem::take(pieces))?);
                if ends_on_marker && let Some(Piece::Pb(pb)) = lifted.pop() {
                    tails[index] = Some(pb);
                }
                *pieces = lifted;
            }
            Kind::List { items, .. } => {
                for item in items {
                    *item = lift_punctuation(resolver.resolve(std::mem::take(item))?).0;
                }
            }
            Kind::Anchor(_) | Kind::Sep => {}
        }
    }
    let mut kept = Vec::with_capacity(blocks.len());
    for (index, block) in blocks.into_iter().enumerate() {
        if let Kind::Para { pieces, .. } = &block.kind
            && !visible(pieces)
        {
            for p in pieces {
                if let Piece::Pb(pb) = p {
                    kept.push(Block {
                        kind: Kind::Pb(pb.clone()),
                        lane: block.lane,
                    });
                }
            }
            continue;
        }
        let lane = block.lane;
        kept.push(block);
        if let Some(pb) = tails[index].take() {
            kept.push(Block {
                kind: Kind::Pb(pb),
                lane,
            });
        }
    }
    let consumed = resolver.consumed_note_ids()?;
    let standalone = source
        .notes
        .iter()
        .filter(|(id, n)| n.prev.is_none() && !consumed.contains(*id))
        .count();
    if standalone != 0 || consumed.len() != source.notes.len() {
        return Err(format!(
            "{} of {} notes were never reached by a reference",
            source.notes.len() - consumed.len(),
            source.notes.len()
        ));
    }
    Ok(Prepared {
        blocks: kept,
        continued_heads,
        resolved_notes: resolver
            .resolved_notes
            .into_iter()
            .map(|(id, pieces)| (id, lift_punctuation(pieces).0))
            .collect(),
        proposals: resolver.proposals,
        counts: HyphenCounts {
            by_oracle: resolver.joins_by_oracle,
            by_ruling: resolver.decisions_by_ruling,
            unsettled: resolver.unsettled,
            kept: resolver.kept,
            spaced: resolver.spaced,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pb() -> Piece {
        Piece::Pb(PbRef {
            facs: "f0001".into(),
            n: Some("7".into()),
            bracketed: false,
        })
    }

    fn text(t: &str) -> Piece {
        Piece::Text(t.into())
    }

    #[test]
    fn punctuation_moves_before_the_marker() {
        let (out, tail) =
            lift_punctuation(vec![text("behauptete"), Piece::Lb, pb(), text(", wodurch")]);
        assert_eq!(
            out,
            vec![text("behauptete"), text(","), pb(), text(" wodurch")]
        );
        assert!(!tail);
    }

    #[test]
    fn a_span_closing_at_the_marker_ends_before_the_punctuation() {
        let (out, _) = lift_punctuation(vec![
            Piece::Open(crate::source::Style::Fr),
            text("Wort"),
            pb(),
            Piece::Close(crate::source::Style::Fr),
            text(". Neu"),
        ]);
        assert_eq!(
            out,
            vec![
                Piece::Open(crate::source::Style::Fr),
                text("Wort"),
                Piece::Close(crate::source::Style::Fr),
                text("."),
                pb(),
                text(" Neu"),
            ]
        );
    }

    #[test]
    fn a_marker_left_at_the_end_is_reported() {
        let (out, tail) = lift_punctuation(vec![text("Ende"), pb(), text(".")]);
        assert_eq!(out, vec![text("Ende"), text("."), pb()]);
        assert!(tail);
    }

    #[test]
    fn other_markers_stay_put() {
        let input = vec![text("Wort "), pb(), text("Wort")];
        assert_eq!(lift_punctuation(input.clone()).0, input);
    }
}
