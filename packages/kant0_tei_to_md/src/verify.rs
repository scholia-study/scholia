//! Checks on the emitted files against the TEI, independent of the
//! converter's own block model.

use std::collections::{BTreeMap, HashMap};
use std::fs;

use regex::Regex;
use roxmltree::{Document, Node, NodeId};

use crate::Result;
use crate::cli::{Paths, read_file};

fn is_letter(c: char) -> bool {
    c.is_alphanumeric() || c == '\u{0364}'
}

fn decompose(c: char) -> Vec<char> {
    match c {
        'ä' => vec!['a', '\u{0364}'],
        'ö' => vec!['o', '\u{0364}'],
        'ü' => vec!['u', '\u{0364}'],
        'Ä' => vec!['A', '\u{0364}'],
        'Ö' => vec!['O', '\u{0364}'],
        'Ü' => vec!['U', '\u{0364}'],
        c => vec![c],
    }
}

fn excluded(node: Node) -> bool {
    node.ancestors().any(|a| {
        a.has_tag_name("fw")
            || a.has_tag_name("teiHeader")
            || a.has_tag_name("corr")
            || (a.has_tag_name("div") && a.attribute("type") == Some("contents"))
    })
}

fn letters(text: &str) -> String {
    text.chars()
        .filter(|c| is_letter(*c))
        .flat_map(decompose)
        .collect()
}

fn xml_id<'a, 'i>(node: Node<'a, 'i>) -> Option<&'a str> {
    node.attribute(("http://www.w3.org/XML/1998/namespace", "id"))
}

fn link<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<&'a str> {
    node.attribute(name).map(|v| v.trim_start_matches('#'))
}

#[derive(Default)]
struct TeiText {
    main: String,
    notes: Vec<String>,
    lane_units: Vec<String>,
    lane_notes: Vec<String>,
}

fn is_foot_note(n: Node) -> bool {
    n.has_tag_name("note")
}

fn tei_text<'a, 'i>(doc: &'a Document<'i>) -> TeiText {
    let mut by_id = HashMap::new();
    for n in doc.descendants() {
        if let Some(id) = xml_id(n) {
            by_id.insert(id, n);
        }
    }
    let mut in_lanes = false;
    let mut main = String::new();
    let mut unit_order: Vec<Node> = Vec::new();
    let mut unit_text: HashMap<NodeId, String> = HashMap::new();
    let mut note_order: Vec<(Node, bool)> = Vec::new();
    let mut note_text: HashMap<NodeId, String> = HashMap::new();
    for node in doc.descendants() {
        if node.is_element() && node.has_tag_name("pb") && !excluded(node) {
            match node.attribute("n") {
                Some("[426]") => in_lanes = true,
                Some("462") => in_lanes = false,
                _ => {}
            }
        }
        if node.is_element() && is_foot_note(node) && !excluded(node) {
            let outer = node.ancestors().skip(1).any(is_foot_note);
            if !outer {
                note_order.push((node, in_lanes));
            }
        }
        if !node.is_text() || excluded(node) {
            continue;
        }
        let text = letters(node.text().unwrap_or(""));
        if text.is_empty() {
            continue;
        }
        if let Some(note) = node.ancestors().filter(|a| is_foot_note(*a)).last() {
            note_text.entry(note.id()).or_default().push_str(&text);
        } else if in_lanes {
            let unit = node
                .ancestors()
                .find(|a| a.has_tag_name("p") || a.has_tag_name("head"))
                .unwrap_or_else(|| node.parent().unwrap());
            if !unit_text.contains_key(&unit.id()) {
                unit_order.push(unit);
            }
            unit_text.entry(unit.id()).or_default().push_str(&text);
        } else {
            main.push_str(&text);
        }
    }
    let mut out = TeiText {
        main,
        ..TeiText::default()
    };
    let root_of = |mut n: Node<'a, 'i>| {
        while let Some(prev) = link(n, "prev") {
            match by_id.get(prev) {
                Some(t) => n = *t,
                None => break,
            }
        }
        n.id()
    };
    let mut merged: Vec<(NodeId, String)> = Vec::new();
    for unit in &unit_order {
        let root = root_of(*unit);
        let text = unit_text[&unit.id()].clone();
        match merged.iter_mut().find(|(id, _)| *id == root) {
            Some((_, t)) => t.push_str(&text),
            None => merged.push((root, text)),
        }
    }
    out.lane_units = merged.into_iter().map(|(_, t)| t).collect();
    for (note, lanes) in note_order {
        if link(note, "prev").is_some() {
            continue;
        }
        let mut text = note_text.get(&note.id()).cloned().unwrap_or_default();
        let mut cursor = note;
        while let Some(next) = link(cursor, "next") {
            let Some(n) = by_id.get(next) else { break };
            text.push_str(note_text.get(&n.id()).map_or("", String::as_str));
            cursor = *n;
        }
        if lanes {
            out.lane_notes.push(text);
        } else {
            out.notes.push(text);
        }
    }
    out.lane_units.sort();
    out.lane_notes.sort();
    out
}

fn body_of(markdown: &str) -> &str {
    let rest = markdown.strip_prefix("---\n").unwrap_or(markdown);
    rest.split_once("\n---\n").map_or(rest, |(_, body)| body)
}

pub fn run(paths: &Paths) -> Result<()> {
    let xml = read_file(paths.input_path())?;
    let doc = Document::parse(&xml).map_err(|e| e.to_string())?;
    let mut failures: Vec<String> = Vec::new();

    let mut files: Vec<(String, String)> = Vec::new();
    for entry in fs::read_dir(paths.out_path()).map_err(|e| e.to_string())? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|e| e == "md") {
            let name = path.file_name().unwrap().to_string_lossy().to_string();
            files.push((name, read_file(&path)?));
        }
    }
    files.sort();
    let toc_len = common::kant0::toc::toc_len();
    println!("files: {} (TOC has {toc_len})", files.len());
    if files.len() != toc_len {
        failures.push(format!("{} files, TOC has {toc_len}", files.len()));
    }
    for (i, (name, text)) in files.iter().enumerate() {
        let expected =
            common::kant0::filenames::filename(i, common::kant0::toc::flat_toc_entries()[i].3);
        if *name != expected {
            failures.push(format!("file {i} is {name}, expected {expected}"));
        }
        if !text.starts_with(&format!("---\nposition: {}\n", i + 1)) {
            failures.push(format!("{name}: front matter position is not {}", i + 1));
        }
    }

    let marker = Regex::new(r"\{\{\{ ([^ }]+) \}\}\}").unwrap();
    let mut pages: BTreeMap<String, usize> = BTreeMap::new();
    for (_, text) in &files {
        for m in marker.captures_iter(body_of(text)) {
            *pages.entry(m[1].to_string()).or_insert(0) += 1;
        }
    }
    let bad_pages: Vec<u32> = (1..=856u32)
        .filter(|n| pages.get(&n.to_string()).copied() != Some(1))
        .collect();
    println!(
        "page markers: {} distinct; A 1..A 856 exactly once: {}",
        pages.len(),
        bad_pages.is_empty()
    );
    if !bad_pages.is_empty() {
        failures.push(format!("pages not exactly once: {bad_pages:?}"));
    }
    let repeated: Vec<_> = pages.iter().filter(|(_, c)| **c != 1).collect();
    if !repeated.is_empty() {
        failures.push(format!("markers not exactly once: {repeated:?}"));
    }

    let before_punctuation = Regex::new(r"\{\{\{ [^ }]+ \}\}\} ?[*_]*[,.;:)\]!?]").unwrap();
    let misplaced: usize = files
        .iter()
        .map(|(_, t)| before_punctuation.find_iter(body_of(t)).count())
        .sum();
    println!("page markers followed by closing punctuation: {misplaced}");
    if misplaced != 0 {
        failures.push(format!(
            "{misplaced} page markers stand before closing punctuation"
        ));
    }

    let reference = Regex::new(r"\[\^(\*+)\]").unwrap();
    let definition = Regex::new(r"(?m)^\[\^(\*+)\]: ").unwrap();
    let mut refs_total = 0;
    for (name, text) in &files {
        let body = body_of(text);
        let defs: Vec<usize> = definition.captures_iter(body).map(|c| c[1].len()).collect();
        let first_def = definition.find(body).map_or(body.len(), |m| m.start());
        let refs: Vec<usize> = reference
            .captures_iter(&body[..first_def])
            .map(|c| c[1].len())
            .collect();
        let numbers: Vec<usize> = (1..=refs.len()).collect();
        let mut sorted_refs = refs.clone();
        sorted_refs.sort_unstable();
        if sorted_refs != numbers || defs != numbers {
            failures.push(format!(
                "{name}: footnote refs {refs:?} and definitions {defs:?} do not pair"
            ));
        }
        refs_total += refs.len();
    }
    println!("footnotes: {refs_total} references, each with one definition and the reverse");

    let tei_notes = doc
        .descendants()
        .filter(|n| {
            n.has_tag_name("note")
                && n.attribute("place") == Some("foot")
                && n.attribute("prev").is_none()
        })
        .count();
    if tei_notes != refs_total {
        failures.push(format!(
            "TEI has {tei_notes} footnotes, output {refs_total}"
        ));
    }
    println!("TEI footnotes (continuations folded): {tei_notes}");

    let heads = doc
        .descendants()
        .filter(|n| n.has_tag_name("head") && !excluded(*n))
        .count();
    let heading_lines: usize = files
        .iter()
        .map(|(_, t)| body_of(t).lines().filter(|l| l.starts_with("## ")).count())
        .sum();
    println!(
        "TEI headings: {heads}; `##` lines in output: {heading_lines} (title, salute and split headings are counted there too)"
    );

    let tei = tei_text(&doc);
    let tag = Regex::new(r"<[^>]*>").unwrap();
    let ref_mark = Regex::new(r"\[\^\*+\]").unwrap();
    let definition_line = Regex::new(r"^\[\^\*+\]: ").unwrap();
    let mut out_main = String::new();
    let mut out_notes: Vec<String> = Vec::new();
    let mut out_units: Vec<String> = Vec::new();
    let mut out_lane_notes: Vec<String> = Vec::new();
    let toc = common::kant0::toc::flat_toc_entries();
    for (i, (_, text)) in files.iter().enumerate() {
        let lane_file = toc[i].3.ends_with(" Antinomie");
        let stripped = {
            let body = marker.replace_all(body_of(text), "");
            tag.replace_all(&body, "").to_string()
        };
        for chunk in stripped.split("\n\n") {
            let mut unit = String::new();
            for line in chunk.lines() {
                if definition_line.is_match(line) {
                    let note = letters(&definition_line.replace(line, ""));
                    if lane_file {
                        out_lane_notes.push(note);
                    } else {
                        out_notes.push(note);
                    }
                } else {
                    unit.push_str(&letters(&ref_mark.replace_all(line, "")));
                }
            }
            if unit.is_empty() {
                continue;
            }
            if lane_file {
                out_units.push(unit);
            } else {
                out_main.push_str(&unit);
            }
        }
    }
    out_units.sort();
    out_lane_notes.sort();
    println!(
        "letters and digits outside the antinomies: TEI {} / output {}",
        tei.main.chars().count(),
        out_main.chars().count()
    );
    if tei.main != out_main {
        failures.push(format!(
            "letter sequence differs outside the antinomies at {}",
            first_difference(&tei.main, &out_main)
        ));
    } else {
        println!("letter sequence outside the antinomies: identical, in order");
    }
    println!(
        "footnotes outside the antinomies: TEI {} / output {}",
        tei.notes.len(),
        out_notes.len()
    );
    if tei.notes != out_notes {
        let at = tei
            .notes
            .iter()
            .zip(&out_notes)
            .position(|(a, b)| a != b)
            .unwrap_or(tei.notes.len().min(out_notes.len()));
        failures.push(format!("footnote sequence differs at note {at}"));
    } else {
        println!("footnote text outside the antinomies: identical, in order");
    }
    println!(
        "antinomy blocks: TEI {} / output {}; antinomy footnotes: TEI {} / output {}",
        tei.lane_units.len(),
        out_units.len(),
        tei.lane_notes.len(),
        out_lane_notes.len()
    );
    if tei.lane_units != out_units {
        let at = tei
            .lane_units
            .iter()
            .zip(&out_units)
            .position(|(a, b)| a != b)
            .unwrap_or(0);
        failures.push(format!("antinomy blocks differ at sorted block {at}"));
    } else {
        println!("antinomy blocks: identical as sets of blocks");
    }
    let mut lane_notes_tei = tei.lane_notes.clone();
    lane_notes_tei.sort();
    if lane_notes_tei != out_lane_notes {
        failures.push("antinomy footnotes differ".to_string());
    }

    if failures.is_empty() {
        println!("all checks passed");
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

fn first_difference(a: &str, b: &str) -> String {
    let at = a
        .chars()
        .zip(b.chars())
        .position(|(x, y)| x != y)
        .unwrap_or(a.chars().count().min(b.chars().count()));
    let window = |s: &str| -> String {
        s.chars()
            .skip(at.saturating_sub(30))
            .take(60)
            .collect::<String>()
    };
    format!(
        "letter {at}: TEI \"{}\" output \"{}\"",
        window(a),
        window(b)
    )
}
