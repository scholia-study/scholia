use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use common::kant0::{filenames, toc};
use roxmltree::Document;

use crate::assemble::{Assembled, Context, ErratumRow, GapRow, assemble, head_key, list_key};
use crate::hyphen::Rulings;
use crate::pages::{Pages, Row, roman};
use crate::prepare::{Prepared, build_oracle, prepare};
use crate::source::{self, Kind, Piece, Source};
use crate::tables::{Action, HeadRow, Headings, ListKind, ListRow, Lists};
use crate::{Result, verify};

pub const PREFACE_FIRST_FACS: u32 = 13;
pub const PREFACE_LAST_FACS: u32 = 28;
pub const PREFACE_OFFSET: u32 = 6;

pub struct Paths {
    pub input: PathBuf,
    pub tables: PathBuf,
    pub kant1: PathBuf,
    pub out: PathBuf,
}

impl Paths {
    fn table(&self, name: &str) -> PathBuf {
        self.tables.join(name)
    }
}

fn read(path: &Path) -> Result<String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, text: &str) -> Result<()> {
    fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

fn read_optional(path: &Path) -> Result<String> {
    if path.exists() {
        read(path)
    } else {
        Ok(String::new())
    }
}

fn facs_number(facs: &str) -> Option<u32> {
    facs.trim_start_matches('f').parse().ok()
}

fn first_words(doc: &Document) -> BTreeMap<String, String> {
    let nodes: Vec<_> = doc.descendants().collect();
    let mut out = BTreeMap::new();
    for (i, node) in nodes.iter().enumerate() {
        if !node.has_tag_name("pb") {
            continue;
        }
        let facs = node.attribute("facs").unwrap_or("").trim_start_matches('#');
        let mut words = Vec::new();
        for next in &nodes[i + 1..] {
            if next.has_tag_name("pb") {
                break;
            }
            if next.is_text()
                && !next
                    .ancestors()
                    .any(|a| a.has_tag_name("fw") || a.has_tag_name("teiHeader"))
            {
                words.extend(
                    next.text()
                        .unwrap_or("")
                        .split_whitespace()
                        .map(str::to_string),
                );
            }
            if words.len() >= 6 {
                break;
            }
        }
        words.truncate(6);
        out.insert(facs.to_string(), words.join(" "));
    }
    out
}

pub fn cmd_pages(paths: &Paths) -> Result<()> {
    let target = paths.table("page_numbers.tsv");
    if target.exists() {
        return Err(format!(
            "{} exists; delete it to regenerate",
            target.display()
        ));
    }
    let xml = read(&paths.input)?;
    let doc = Document::parse(&xml).map_err(|e| e.to_string())?;
    let words = first_words(&doc);
    let first_numbered = doc
        .descendants()
        .find(|n| n.has_tag_name("pb") && n.attribute("n") == Some("[1]"))
        .ok_or("no pb [1]")?;
    let anchor = facs_number(
        first_numbered
            .attribute("facs")
            .unwrap_or("")
            .trim_start_matches('#'),
    )
    .ok_or("bad facs")?;
    if anchor != PREFACE_LAST_FACS + 3 {
        return Err("page A 1 is not where the Preface numbering expects".into());
    }
    let mut pages = Pages::default();
    for pb in doc.descendants().filter(|n| n.has_tag_name("pb")) {
        if pb.attribute("n").is_some() {
            continue;
        }
        let facs = pb
            .attribute("facs")
            .unwrap_or("")
            .trim_start_matches('#')
            .to_string();
        let k = facs_number(&facs).ok_or("bad facs")?;
        let (label, status) = if (PREFACE_FIRST_FACS..=PREFACE_LAST_FACS).contains(&k) {
            (roman(k - PREFACE_OFFSET), "derived")
        } else {
            (String::new(), "unnumbered")
        };
        pages.rows.insert(
            facs.clone(),
            Row {
                label,
                status: status.to_string(),
                first_words: words.get(&facs).cloned().unwrap_or_default(),
            },
        );
    }
    write(&target, &pages.to_tsv())?;
    println!(
        "page_numbers.tsv: {} unnumbered page breaks",
        pages.rows.len()
    );
    Ok(())
}

struct Loaded {
    source: Source,
    pages: Pages,
}

fn kant1_texts(dir: &Path) -> Result<Vec<String>> {
    let mut texts = Vec::new();
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|e| e == "md") {
            texts.push(read(&path)?);
        }
    }
    Ok(texts)
}

fn load(paths: &Paths) -> Result<Loaded> {
    let xml = read(&paths.input)?;
    let source = source::parse(&xml)?;
    let pages = Pages::parse(&read(&paths.table("page_numbers.tsv"))?)?;
    Ok(Loaded { source, pages })
}

fn prepared(paths: &Paths, loaded: &Loaded, rulings: &Rulings) -> Result<Prepared> {
    let oracle = build_oracle(&loaded.source, &kant1_texts(&paths.kant1)?);
    prepare(&loaded.source, &oracle, rulings)
}

pub fn cmd_scan(paths: &Paths) -> Result<()> {
    let loaded = load(paths)?;
    let prepared = prepared(paths, &loaded, &Rulings::default())?;
    let mut headings = Headings::default();
    let mut lists = Lists::default();
    let mut current = String::new();
    let track = |pieces: &[Piece], current: &mut String| -> Result<()> {
        for p in pieces {
            if let Piece::Pb(pb) = p
                && let Some(l) = loaded.pages.label_for(pb)?
            {
                *current = l;
            }
        }
        Ok(())
    };
    for block in &prepared.blocks {
        match &block.kind {
            Kind::Pb(pb) => {
                if let Some(l) = loaded.pages.label_for(pb)? {
                    current = l;
                }
            }
            Kind::Head { ord, pieces, .. } => {
                headings.rows.insert(
                    *ord,
                    HeadRow {
                        page: current.clone(),
                        key: head_key(pieces),
                        action: Action::Sub,
                    },
                );
            }
            Kind::Para { pieces, .. } | Kind::SubHead(pieces) => track(pieces, &mut current)?,
            Kind::List { ord, items } => {
                for item in items {
                    track(item, &mut current)?;
                }
                lists.rows.insert(
                    *ord,
                    ListRow {
                        page: current.clone(),
                        first_words: list_key(items),
                        kind: ListKind::Enum,
                        title_lines: Vec::new(),
                    },
                );
            }
            Kind::Anchor(_) | Kind::Sep => {}
        }
    }
    let mut current = String::new();
    for block in &loaded.source.blocks {
        match &block.kind {
            Kind::Pb(pb) => {
                if let Some(l) = loaded.pages.label_for(pb)? {
                    current = l;
                }
            }
            Kind::Head {
                ord,
                pieces,
                prev: Some(_),
                ..
            } => {
                headings.rows.insert(
                    *ord,
                    HeadRow {
                        page: current.clone(),
                        key: head_key(pieces),
                        action: Action::Cont,
                    },
                );
            }
            _ => {}
        }
    }
    let h = paths.table("headings.tsv");
    let l = paths.table("lists.tsv");
    if h.exists() || l.exists() {
        return Err("headings.tsv or lists.tsv exists; delete to regenerate".into());
    }
    write(&h, &headings.to_tsv())?;
    write(&l, &lists.to_tsv())?;
    println!(
        "headings.tsv: {} rows ({} continuations); lists.tsv: {} rows",
        headings.rows.len(),
        prepared.continued_heads.len(),
        lists.rows.len()
    );
    Ok(())
}

fn context<'a>(
    loaded: &'a Loaded,
    headings: &'a Headings,
    lists: &'a Lists,
    toc: &'a [common::FlatTocEntry],
) -> Context<'a> {
    Context {
        pages: &loaded.pages,
        headings,
        lists,
        toc,
    }
}

fn check_continuations(headings: &Headings, prepared: &Prepared) -> Result<()> {
    for (ord, row) in &headings.rows {
        let continued = prepared.continued_heads.contains(ord);
        if (row.action == Action::Cont) != continued {
            return Err(format!(
                "heading {ord}: action {} disagrees with the TEI prev link",
                row.action.name()
            ));
        }
    }
    Ok(())
}

fn errata_tsv(rows: &[ErratumRow]) -> String {
    let mut s = String::from("facs\tpage\tsic\tcorr\tcontext\n");
    for r in rows {
        s.push_str(&format!(
            "{}\tA{}\t{}\t{}\t{}\n",
            r.facs, r.page, r.sic, r.corr, r.context
        ));
    }
    s
}

fn gaps_tsv(rows: &[GapRow]) -> String {
    let mut s = String::from("facs\tpage\tquantity\tunit\tplace\tcontext\n");
    for r in rows {
        let place = if r.body {
            "body"
        } else {
            "excluded running matter"
        };
        let page = if r.page.is_empty() {
            String::new()
        } else {
            format!("A{}", r.page)
        };
        s.push_str(&format!(
            "{}\t{page}\t{}\t{}\t{place}\t{}\n",
            r.facs, r.quantity, r.unit, r.context
        ));
    }
    s
}

fn labels_by_facs(source: &Source, pages: &Pages) -> Result<BTreeMap<String, String>> {
    let mut pbs: Vec<&crate::source::PbRef> = Vec::new();
    let take = |pieces: &'_ [Piece]| -> Vec<crate::source::PbRef> {
        pieces
            .iter()
            .filter_map(|p| {
                if let Piece::Pb(pb) = p {
                    Some(pb.clone())
                } else {
                    None
                }
            })
            .collect()
    };
    let mut owned: Vec<crate::source::PbRef> = Vec::new();
    for b in &source.blocks {
        match &b.kind {
            Kind::Pb(pb) => pbs.push(pb),
            Kind::Head { pieces, .. } | Kind::Para { pieces, .. } | Kind::SubHead(pieces) => {
                owned.extend(take(pieces));
            }
            Kind::List { items, .. } => {
                for item in items {
                    owned.extend(take(item));
                }
            }
            Kind::Anchor(_) | Kind::Sep => {}
        }
    }
    for note in source.notes.values() {
        owned.extend(take(&note.pieces));
    }
    let mut map = BTreeMap::new();
    for pb in pbs.into_iter().chain(owned.iter()) {
        map.insert(
            pb.facs.clone(),
            pages
                .label_for(pb)?
                .map_or(String::new(), |l| format!("A{l}")),
        );
    }
    Ok(map)
}

pub fn cmd_tables(paths: &Paths) -> Result<()> {
    let loaded = load(paths)?;
    let headings = Headings::parse(&read(&paths.table("headings.tsv"))?)?;
    let lists = Lists::parse(&read(&paths.table("lists.tsv"))?)?;
    let path = paths.table("hyphen_rulings.tsv");
    let mut rulings = Rulings::parse(&read_optional(&path)?)?;
    let prepared = prepared(paths, &loaded, &rulings)?;
    check_continuations(&headings, &prepared)?;
    let mut added = 0;
    for (key, (decision, reading)) in &prepared.proposals {
        rulings.rows.entry(key.clone()).or_insert_with(|| {
            added += 1;
            crate::hyphen::Ruling {
                decision: *decision,
                reading: reading.clone(),
                status: "proposed".into(),
                reason: String::new(),
            }
        });
    }
    let labels = labels_by_facs(&loaded.source, &loaded.pages)?;
    write(&path, &rulings.to_tsv(&labels))?;
    let toc_entries = toc::flat_toc_entries();
    let ctx = context(&loaded, &headings, &lists, &toc_entries);
    let built = assemble(&loaded.source, &prepared, &ctx)?;
    write(&paths.table("errata.tsv"), &errata_tsv(&built.errata))?;
    write(&paths.table("gaps.tsv"), &gaps_tsv(&built.gaps))?;
    println!(
        "hyphen_rulings.tsv: {} rows ({added} new); errata.tsv: {}; gaps.tsv: {}",
        rulings.rows.len(),
        built.errata.len(),
        built.gaps.len()
    );
    Ok(())
}

fn prepare_empty_dir(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let entries = fs::read_dir(dir).map_err(|e| e.to_string())?;
    for e in entries {
        let p = e.map_err(|e| e.to_string())?.path();
        if p.extension().is_some_and(|x| x == "md") {
            return Err(format!(
                "{} already holds markdown; refusing to overwrite",
                dir.display()
            ));
        }
    }
    Ok(())
}

pub fn build(paths: &Paths) -> Result<(Source, Prepared, Assembled)> {
    let loaded = load(paths)?;
    let headings = Headings::parse(&read(&paths.table("headings.tsv"))?)?;
    let lists = Lists::parse(&read(&paths.table("lists.tsv"))?)?;
    let rulings = Rulings::parse(&read(&paths.table("hyphen_rulings.tsv"))?)?;
    let pending: Vec<&(String, String, String)> = rulings
        .rows
        .iter()
        .filter(|(_, r)| r.status != "approved")
        .map(|(k, _)| k)
        .collect();
    if !pending.is_empty() {
        return Err(format!(
            "{} hyphen rulings are not approved (e.g. {} {}/{})",
            pending.len(),
            pending[0].0,
            pending[0].1,
            pending[0].2
        ));
    }
    let prepared = prepared(paths, &loaded, &rulings)?;
    check_continuations(&headings, &prepared)?;
    if prepared.counts.unsettled > 0 {
        let sample: Vec<String> = prepared
            .proposals
            .keys()
            .take(5)
            .map(|(f, l, r)| format!("{f} {l}/{r}"))
            .collect();
        return Err(format!(
            "{} line-end hyphens have no ruling and no confirming word (e.g. {}); run `tables`",
            prepared.counts.unsettled,
            sample.join(", ")
        ));
    }
    let toc_entries = toc::flat_toc_entries();
    let ctx = context(&loaded, &headings, &lists, &toc_entries);
    let built = assemble(&loaded.source, &prepared, &ctx)?;
    Ok((loaded.source, prepared, built))
}

pub fn cmd_emit(paths: &Paths) -> Result<()> {
    prepare_empty_dir(&paths.out)?;
    let (_, prepared, built) = build(paths)?;
    for node in &built.nodes {
        let name = filenames::filename(node.position - 1, node.label);
        write(&paths.out.join(&name), &node.text)?;
    }
    println!(
        "{} files; hyphens: {} joined by a printed word, {} by ruling ({} kept, {} suspended); {} tables; {} antinomies reordered",
        built.nodes.len(),
        prepared.counts.by_oracle,
        prepared.counts.by_ruling,
        prepared.counts.kept,
        prepared.counts.spaced,
        built.tables_rendered,
        built.lanes_reordered,
    );
    Ok(())
}

pub fn cmd_verify(paths: &Paths) -> Result<()> {
    verify::run(paths)
}

pub fn stats(paths: &Paths) -> Result<()> {
    let loaded = load(paths)?;
    println!("{:?}", loaded.source.stats);
    Ok(())
}

impl Paths {
    pub fn input_path(&self) -> &Path {
        &self.input
    }
    pub fn out_path(&self) -> &Path {
        &self.out
    }
    pub fn tables_path(&self) -> &Path {
        &self.tables
    }
}

pub fn read_file(path: &Path) -> Result<String> {
    read(path)
}
