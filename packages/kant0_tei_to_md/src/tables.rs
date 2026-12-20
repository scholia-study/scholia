//! The small curated tables the converter is steered by: which headings open
//! nodes and how each `<list>` is rendered.

use std::collections::BTreeMap;

use crate::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Node,
    Sub,
    SubLeft,
    SubRight,
    Cont,
    SplitNodes,
}

impl Action {
    pub fn parse(s: &str) -> Result<Action> {
        Ok(match s {
            "node" => Action::Node,
            "sub" => Action::Sub,
            "sub!left" => Action::SubLeft,
            "sub!right" => Action::SubRight,
            "cont" => Action::Cont,
            "split:node,node" => Action::SplitNodes,
            other => return Err(format!("unknown heading action {other:?}")),
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Action::Node => "node",
            Action::Sub => "sub",
            Action::SubLeft => "sub!left",
            Action::SubRight => "sub!right",
            Action::Cont => "cont",
            Action::SplitNodes => "split:node,node",
        }
    }
}

#[derive(Debug, Clone)]
pub struct HeadRow {
    pub page: String,
    pub key: String,
    pub action: Action,
}

#[derive(Debug, Default)]
pub struct Headings {
    pub rows: BTreeMap<usize, HeadRow>,
}

impl Headings {
    pub fn parse(tsv: &str) -> Result<Headings> {
        let mut rows = BTreeMap::new();
        for line in tsv.lines() {
            if line.trim().is_empty() || line.starts_with("ord\t") {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 4 {
                return Err(format!("malformed heading row: {line}"));
            }
            let ord = f[0].parse().map_err(|_| format!("bad ord in {line}"))?;
            rows.insert(
                ord,
                HeadRow {
                    page: f[1].to_string(),
                    key: f[2].to_string(),
                    action: Action::parse(f[3])?,
                },
            );
        }
        Ok(Headings { rows })
    }

    pub fn to_tsv(&self) -> String {
        let mut out = String::from("ord\tpage\ttext\taction\n");
        for (ord, r) in &self.rows {
            out.push_str(&format!(
                "{ord}\t{}\t{}\t{}\n",
                r.page,
                r.key,
                r.action.name()
            ));
        }
        out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListKind {
    Enum,
    Items,
    Pairs,
    PairsCaption,
    PairsCont,
}

impl ListKind {
    pub fn parse(s: &str) -> Result<ListKind> {
        Ok(match s {
            "enum" => ListKind::Enum,
            "items" => ListKind::Items,
            "pairs" => ListKind::Pairs,
            "pairs+caption" => ListKind::PairsCaption,
            "pairs-cont" => ListKind::PairsCont,
            other => return Err(format!("unknown list kind {other:?}")),
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            ListKind::Enum => "enum",
            ListKind::Items => "items",
            ListKind::Pairs => "pairs",
            ListKind::PairsCaption => "pairs+caption",
            ListKind::PairsCont => "pairs-cont",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ListRow {
    pub page: String,
    pub first_words: String,
    pub kind: ListKind,
    pub title_lines: Vec<usize>,
}

#[derive(Debug, Default)]
pub struct Lists {
    pub rows: BTreeMap<usize, ListRow>,
}

impl Lists {
    pub fn parse(tsv: &str) -> Result<Lists> {
        let mut rows = BTreeMap::new();
        for line in tsv.lines() {
            if line.trim().is_empty() || line.starts_with("ord\t") {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            if f.len() < 4 {
                return Err(format!("malformed list row: {line}"));
            }
            let ord = f[0].parse().map_err(|_| format!("bad ord in {line}"))?;
            rows.insert(
                ord,
                ListRow {
                    page: f[1].to_string(),
                    first_words: f[2].to_string(),
                    kind: ListKind::parse(f[3])?,
                    title_lines: match f.get(4).copied().unwrap_or("") {
                        "" => Vec::new(),
                        v => v
                            .split(',')
                            .map(|n| n.parse().map_err(|_| format!("bad title_lines in {line}")))
                            .collect::<Result<_>>()?,
                    },
                },
            );
        }
        Ok(Lists { rows })
    }

    pub fn to_tsv(&self) -> String {
        let mut out = String::from("ord\tpage\tfirst_words\tkind\ttitle_lines\n");
        for (ord, r) in &self.rows {
            out.push_str(&format!(
                "{ord}\t{}\t{}\t{}\t{}\n",
                r.page,
                r.first_words,
                r.kind.name(),
                r.title_lines
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        }
        out
    }
}
