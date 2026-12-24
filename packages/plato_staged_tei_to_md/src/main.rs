//! Perseus EpiDoc TEI (Burnet's text) → curated `md_modernized` for the staged
//! Platonic dialogues, one `--corpus` at a time.
//!
//! Run-once bootstrap converter: after it runs for a corpus, the curated
//! markdown is the editorial surface and it is not run for that corpus again.
//! See `common::staged` for the contents tables and filenames it targets, and
//! `common::greek` for the normalization it applies.
//!
//! Unlike the *Republic*, these dialogues are staged: their block structure
//! comes from the speech turns, not from reconstructed paragraphing. A division
//! opens on a genuine (non-`rend="merge"`) turn, or, inside a long speech, on a
//! sentence the contents list names.
//!
//! The narrated dialogues (`common::staged::NARRATED`) have no turns: their
//! paragraphs are Burnet's own, and every division after the first opens on a
//! named sentence.

mod convert;
mod xml;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use clap::Parser;
use regex::Regex;

use common::greek::normalize_greek;
use common::staged::{self, Dialogue, Opening, stephanus_key};
use convert::{Ctx, Piece, ReportRow};

#[derive(Parser)]
#[command(about = "Convert the Perseus TEI of a staged Platonic dialogue into curated markdown")]
struct Cli {
    /// e.g. plato2 (Gorgias), plato3 (Euthyphro)
    #[arg(long)]
    corpus: String,
    /// Defaults to the corpus's file under assets/<corpus>/raw/
    #[arg(long)]
    tei_file: Option<PathBuf>,
    /// Defaults to assets/<corpus>/curated/md_modernized, which must be empty:
    /// once converted, the curated markdown is edited by hand.
    #[arg(long)]
    out_dir: Option<PathBuf>,
    #[arg(long)]
    report: Option<PathBuf>,
    /// Read the source no further than the end of this book, for a work
    /// published in stages: the last division would otherwise run on to the end
    /// of the whole work.
    #[arg(long)]
    through_book: Option<u32>,
    /// Report the source's shape and exit without writing markdown. The element
    /// set is verified either way — `xml::parse_body` refuses anything outside
    /// it.
    #[arg(long)]
    survey: bool,
}

fn main() {
    let cli = Cli::parse();
    if let Err(e) = run(&cli) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run(cli: &Cli) -> Result<(), String> {
    let dialogue = staged::by_corpus(&cli.corpus)
        .or_else(|| staged::narrated_by_corpus(&cli.corpus))
        .ok_or_else(|| format!("{} is not a dialogue of Plato's known here", cli.corpus))?;
    let or_asset = |given: &Option<PathBuf>, path: &str| {
        given
            .clone()
            .unwrap_or_else(|| PathBuf::from(dialogue.asset(path)))
    };
    let tei_file = or_asset(&cli.tei_file, &format!("raw/{}", dialogue.tei_file));
    if cli.survey {
        return survey(&tei_file);
    }

    let out_dir = or_asset(&cli.out_dir, "curated/md_modernized");
    if fs::read_dir(&out_dir).is_ok_and(|mut entries| entries.next().is_some()) {
        return Err(format!(
            "{} is not empty; curated markdown is edited by hand and never regenerated",
            out_dir.display()
        ));
    }

    let result = convert_tei_file(dialogue, &tei_file, cli.through_book)?;
    write_files(&out_dir, &result.files);
    write_report(
        &or_asset(&cli.report, "derived/quotations_report.tsv"),
        &result.report,
    );
    print_self_check(&result);
    Ok(())
}

struct ConversionResult {
    /// (filename, file content), in TOC order.
    files: Vec<(String, String)>,
    report: Vec<ReportRow>,
    doubted: Vec<(String, String, String)>,
    /// `{{{ ... }}}` values, in document order.
    markers: Vec<String>,
    /// (speaker, said_index, section) for every genuine turn, in document
    /// order.
    turns: Vec<(String, usize, Option<String>)>,
    /// The `said_index` each division resolved to, in TOC order — the split
    /// the run actually made, for the caller to check.
    division_opening_said_indices: Vec<usize>,
}

fn yaml_escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn convert_tei_file(
    dialogue: &Dialogue,
    tei_path: &Path,
    through_book: Option<u32>,
) -> Result<ConversionResult, String> {
    let xml = fs::read_to_string(tei_path)
        .map_err(|e| format!("failed to read TEI file {}: {e}", tei_path.display()))?;
    convert_tei_str(dialogue, &xml, through_book)
}

fn convert_tei_str(
    dialogue: &Dialogue,
    xml: &str,
    through_book: Option<u32>,
) -> Result<ConversionResult, String> {
    let body_span = xml::extract_body(xml)?;
    let mut nodes = xml::parse_body(body_span)?;
    if let Some(last) = through_book {
        convert::drop_books_after(&mut nodes, last)?;
    }

    let narrated = staged::narrated_by_corpus(dialogue.corpus).is_some();
    let mut ctx = Ctx::default();
    ctx.narrated = narrated;
    let mut pieces = convert::render_block(&nodes, &mut ctx);
    if narrated {
        pieces = convert::restore_exchange_dashes(pieces);
    }
    let markers = convert::find_markers(&pieces);

    let mut starts: Vec<usize> = Vec::new();
    let mut division_opening_said_indices: Vec<usize> = Vec::new();
    for (index, division) in dialogue.toc.iter().enumerate() {
        if dialogue.is_container(index) {
            continue;
        }
        let (piece_idx, said_index) = match division.opens {
            Opening::Sentence(words) => {
                open_sentence(&mut pieces, division.stephanus, &normalize_greek(words))?
            }
            Opening::Section if narrated && starts.is_empty() => (0, 0),
            _ => opening_turn(division, &pieces, &convert::find_turns(&pieces))?,
        };
        if starts.last().is_some_and(|&previous| previous >= piece_idx) {
            return Err(format!(
                "division {} ({}) does not open after the one before it",
                division.stephanus, division.label
            ));
        }
        starts.push(piece_idx);
        division_opening_said_indices.push(said_index);
    }
    let turns = convert::find_turns(&pieces);
    if let Some(&(first_turn, ..)) = turns.first()
        && starts.first() != Some(&first_turn)
    {
        return Err("the first division does not open on the first speech".into());
    }

    let mut spans = starts.iter().enumerate().map(|(i, &start)| {
        let end = starts.get(i + 1).copied().unwrap_or(pieces.len());
        &pieces[start..end]
    });
    let mut files = Vec::with_capacity(dialogue.toc.len());
    for (index, node) in dialogue.nodes().into_iter().enumerate() {
        let division = &dialogue.toc[index];
        let front_matter = format!(
            "---\nposition: {}\nlabel: \"{}\"\ndepth: {}\npage_stephanus: \"{}\"\n---\n\n## {}\n",
            node.position,
            yaml_escape(division.label),
            division.depth,
            division.stephanus,
            division.label,
        );
        let content = if dialogue.is_container(index) {
            front_matter
        } else {
            let span = spans.next().expect("one span per division with text");
            let body = normalize_greek(&if narrated {
                convert::render_narration(span)
            } else {
                convert::render_speeches(span)
            });
            format!("{front_matter}\n{body}\n")
        };
        files.push((node.filename, content));
    }

    let turns = turns
        .into_iter()
        .map(|(_, speaker, said_index, section)| {
            (speaker.to_string(), said_index, section.map(str::to_string))
        })
        .collect();

    Ok(ConversionResult {
        files,
        report: ctx.report,
        doubted: ctx.doubted,
        markers,
        turns,
        division_opening_said_indices,
    })
}

/// The speech a division opens on, as (piece index, said index).
///
/// By default the FIRST genuine turn whose section-in-force is the anchor.
/// Nothing in the source distinguishes the later turns of a section, so a
/// division opening on one of those names its opening words, which must match
/// exactly one speech of the section.
fn opening_turn(
    division: &staged::Division,
    pieces: &[Piece],
    turns: &[(usize, &str, usize, Option<&str>)],
) -> Result<(usize, usize), String> {
    let mut in_section = turns
        .iter()
        .filter(|(_, _, _, section)| *section == Some(division.stephanus))
        .map(|&(piece_idx, _, said_index, _)| (piece_idx, said_index));
    let Opening::Speech(opening) = division.opens else {
        return in_section
            .next()
            .ok_or_else(|| format!("no speech turn opens division {}", division.stephanus));
    };
    let opening = normalize_greek(opening);
    let matches: Vec<_> = in_section
        .filter(|&(piece_idx, _)| {
            normalize_greek(&convert::turn_text(pieces, piece_idx)).starts_with(&opening)
        })
        .collect();
    match matches[..] {
        [only] => Ok(only),
        _ => Err(format!(
            "{} speeches of section {} open with {opening:?}, expected exactly one",
            matches.len(),
            division.stephanus
        )),
    }
}

/// The paragraph's text from byte `at` of the first piece on. Name tags cut one
/// sentence into several prose pieces.
fn sentence_text(pieces: &[Piece], at: usize) -> String {
    let mut text = String::new();
    for piece in pieces {
        match piece {
            Piece::Prose(prose) if convert::marker_value(prose).is_none() => text.push_str(prose),
            Piece::Prose(_) => {}
            _ => break,
        }
    }
    normalize_greek(&text[at..])
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Breaks the speech before the sentence that begins with `opening`, taking the
/// section's marker along when it stands right in front, and returns the piece
/// the division opens on with the speech's said index.
fn open_sentence(
    pieces: &mut Vec<Piece>,
    stephanus: &str,
    opening: &str,
) -> Result<(usize, usize), String> {
    let mut matches = Vec::new();
    let mut section = None;
    let mut said = 0;
    let mut ends_sentence = false;
    for (idx, piece) in pieces.iter().enumerate() {
        let text = match piece {
            Piece::TurnStart { said_index, .. } => {
                said = *said_index;
                ends_sentence = false;
                continue;
            }
            Piece::ParaBreak => {
                ends_sentence = true;
                continue;
            }
            Piece::Prose(text) => text,
            _ => continue,
        };
        if let Some(n) = convert::marker_value(text) {
            section = Some(n.to_string());
            continue;
        }
        let mut previous = ' ';
        for (at, c) in text.char_indices() {
            if section.as_deref() == Some(stephanus)
                && ends_sentence
                && previous.is_whitespace()
                && !c.is_whitespace()
                && sentence_text(&pieces[idx..], at).starts_with(opening)
            {
                matches.push((idx, at, said));
            }
            if !c.is_whitespace() {
                ends_sentence = matches!(c, '.' | ';') || (ends_sentence && c == ']');
            }
            previous = c;
        }
    }
    let [(idx, at, said)] = matches[..] else {
        return Err(format!(
            "{} sentences of section {stephanus} open with {opening:?}, expected exactly one",
            matches.len()
        ));
    };
    let Piece::Prose(text) = &pieces[idx] else {
        unreachable!("only prose is searched")
    };
    let (before, after) = (text[..at].to_string(), text[at..].to_string());
    let mut start = idx;
    if before.trim().is_empty() {
        while start > 0
            && match &pieces[start - 1] {
                Piece::ParaBreak => true,
                Piece::Prose(s) => s.trim().is_empty() || convert::marker_value(s).is_some(),
                _ => false,
            }
        {
            start -= 1;
        }
    } else {
        start += 1;
    }
    pieces[idx] = Piece::Prose(before);
    pieces.insert(idx + 1, Piece::Prose(after));
    pieces.insert(start, Piece::ParaBreak);
    Ok((start, said))
}

/// Punctuation run straight into a letter: a lost space or a stray character in
/// the transcription. The splitter needs the space, so each one hides a
/// sentence boundary until it is repaired by hand.
fn fused_punctuation(content: &str) -> Vec<String> {
    let fused = Regex::new(r"\S*[.;·,]\]?\p{Greek}\S*").unwrap();
    fused
        .find_iter(content)
        .map(|m| m.as_str().to_string())
        .collect()
}

fn write_files(out_dir: &Path, files: &[(String, String)]) {
    fs::create_dir_all(out_dir)
        .unwrap_or_else(|e| panic!("failed to create {}: {e}", out_dir.display()));
    for (name, content) in files {
        let path = out_dir.join(name);
        fs::write(&path, content)
            .unwrap_or_else(|e| panic!("failed to write {}: {e}", path.display()));
    }
}

fn write_report(path: &Path, report: &[ReportRow]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .unwrap_or_else(|e| panic!("failed to create {}: {e}", parent.display()));
    }
    let mut out = String::from("stephanus\ttype\tperseus_bibl\tgreek_text\n");
    for row in report {
        out.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            row.stephanus.replace('\t', " "),
            row.kind.as_str(),
            row.perseus_bibl.replace('\t', " "),
            row.greek_text.replace('\t', " "),
        ));
    }
    fs::write(path, out).unwrap_or_else(|e| panic!("failed to write {}: {e}", path.display()));
}

/// Rough word count over a division file's dialogue text only: front matter,
/// the `## Label` heading, `@ Speaker` lines, `{{{ ... }}}` markers and `| `
/// verse prefixes stripped first, then a plain whitespace split. Exact enough
/// for a self-check figure, not a linguistic tokenizer.
fn count_words(content: &str) -> usize {
    let Some((_, after_front_matter)) = content.split_once("---\n\n") else {
        return 0;
    };
    let body = after_front_matter
        .split_once('\n')
        .map(|(_, rest)| rest.trim_start_matches('\n'))
        .unwrap_or("");
    body.lines()
        .filter(|l| !l.starts_with("@ "))
        .map(|l| l.strip_prefix("| ").unwrap_or(l))
        .map(|l| convert::marker_free(l).split_whitespace().count())
        .sum()
}

fn print_self_check(result: &ConversionResult) {
    println!("{} files written", result.files.len());

    println!("{} Stephanus section markers total", result.markers.len());
    let mut seen = std::collections::HashSet::new();
    let unique = result.markers.iter().all(|m| seen.insert(m.clone()));
    println!("all markers unique: {unique}");
    let mut ascending = true;
    for w in result.markers.windows(2) {
        if stephanus_key(&w[0]) >= stephanus_key(&w[1]) {
            ascending = false;
        }
    }
    println!("markers strictly ascending: {ascending}");

    println!("{} '@ ' speaker lines", result.turns.len());
    let mut by_speaker: BTreeMap<&str, usize> = BTreeMap::new();
    for (speaker, _, _) in &result.turns {
        *by_speaker.entry(speaker.as_str()).or_default() += 1;
    }
    for (speaker, n) in &by_speaker {
        println!("  {speaker}: {n}");
    }

    let has_u02bc = result.files.iter().any(|(_, c)| c.contains('\u{02BC}'));
    println!("U+02BC present: {has_u02bc}");

    let total_words: usize = result.files.iter().map(|(_, c)| count_words(c)).sum();
    println!("total Greek word count (approx): {total_words}");

    let braces_balanced = result
        .files
        .iter()
        .all(|(_, c)| c.matches('{').count() == c.matches('}').count());
    println!("braces balanced in every file: {braces_balanced}");

    println!("{} quotations report rows written", result.report.len());
    println!(
        "divisions opened on turns: {:?}",
        result.division_opening_said_indices
    );
    for (section, element, text) in &result.doubted {
        println!("RULE ON <{element}> at {section}: {text}");
    }
    for (name, content) in &result.files {
        for token in fused_punctuation(content) {
            println!("REPAIR {name}: {token}");
        }
    }
}

fn survey(tei_path: &Path) -> Result<(), String> {
    let raw = fs::read_to_string(tei_path)
        .map_err(|e| format!("failed to read TEI file {}: {e}", tei_path.display()))?;
    let nodes = xml::parse_body(xml::extract_body(&raw)?)?;

    let mut turns = 0usize;
    let mut speakers: BTreeMap<String, usize> = BTreeMap::new();
    let mut sections: Vec<String> = Vec::new();
    let mut pages = 0usize;
    walk(&nodes, &mut turns, &mut speakers, &mut sections, &mut pages);

    println!("speech turns:        {turns}");
    for (who, n) in &speakers {
        println!("  {who}: {n}");
    }
    println!("section milestones:  {}", sections.len());
    println!("page milestones:     {pages} (dropped as redundant)");
    println!(
        "Stephanus span:      {} … {}",
        sections.first().map(String::as_str).unwrap_or("-"),
        sections.last().map(String::as_str).unwrap_or("-")
    );

    let mut seen = std::collections::HashSet::new();
    let dupes: Vec<&String> = sections.iter().filter(|s| !seen.insert(*s)).collect();
    if !dupes.is_empty() {
        return Err(format!("duplicate section milestones: {dupes:?}"));
    }
    Ok(())
}

fn walk(
    nodes: &[xml::Node],
    turns: &mut usize,
    speakers: &mut BTreeMap<String, usize>,
    sections: &mut Vec<String>,
    pages: &mut usize,
) {
    for node in nodes {
        let xml::Node::Element {
            name,
            attrs,
            children,
        } = node
        else {
            continue;
        };
        match name.as_str() {
            "said" => {
                *turns += 1;
                let who = attrs
                    .get("who")
                    .map(|w| w.trim_start_matches('#').to_string())
                    .unwrap_or_else(|| "?".into());
                *speakers.entry(who).or_default() += 1;
            }
            "milestone" => match attrs.get("unit").map(String::as_str) {
                Some("section") => sections.push(attrs.get("n").cloned().unwrap_or_default()),
                Some("page") => *pages += 1,
                _ => {}
            },
            _ => {}
        }
        walk(children, turns, speakers, sections, pages);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const REAL_TEI: &str = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../assets/plato2/raw/tlg0059.tlg023.perseus-grc2.xml"
    );

    fn gorgias() -> &'static Dialogue {
        staged::by_corpus("plato2").unwrap()
    }

    /// Runs the real converter once and shares the result across every test
    /// in this module — cheap enough that each test re-running it
    /// independently would just be wasted wall time.
    fn convert_real() -> Option<ConversionResult> {
        if !Path::new(REAL_TEI).exists() {
            eprintln!(
                "skipping plato_staged_tei_to_md integration tests: {REAL_TEI} not present on this machine"
            );
            return None;
        }
        Some(
            convert_tei_file(gorgias(), Path::new(REAL_TEI), None)
                .expect("conversion should succeed"),
        )
    }

    #[test]
    fn exactly_22_files_named_by_the_contents_table() {
        let Some(result) = convert_real() else {
            return;
        };
        let expected: Vec<String> = gorgias().nodes().into_iter().map(|n| n.filename).collect();
        let actual: Vec<String> = result.files.iter().map(|(n, _)| n.clone()).collect();
        assert_eq!(actual, expected);
        assert_eq!(actual.len(), 22);
    }

    #[test]
    fn markers_total_404_unique_and_ascending() {
        let Some(result) = convert_real() else {
            return;
        };
        assert_eq!(result.markers.len(), 404);
        let mut seen = std::collections::HashSet::new();
        for m in &result.markers {
            assert!(seen.insert(m.clone()), "marker {m} appeared more than once");
        }
        for w in result.markers.windows(2) {
            assert!(
                stephanus_key(&w[0]) < stephanus_key(&w[1]),
                "markers not strictly increasing: {} then {}",
                w[0],
                w[1]
            );
        }
    }

    #[test]
    fn every_marker_appears_exactly_once_across_the_written_files() {
        let Some(result) = convert_real() else {
            return;
        };
        let mut counts: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
        for (_, content) in &result.files {
            let mut rest = content.as_str();
            while let Some(open) = rest.find("{{{ ") {
                let after = &rest[open + 4..];
                let Some(close) = after.find(" }}}") else {
                    break;
                };
                *counts.entry(after[..close].to_string()).or_default() += 1;
                rest = &after[close + 4..];
            }
        }
        assert_eq!(counts.len(), 404);
        for (value, n) in &counts {
            assert_eq!(*n, 1, "marker {value} appeared {n} times across files");
        }
    }

    #[test]
    fn depth_zero_files_carry_no_marker_and_no_body() {
        let Some(result) = convert_real() else {
            return;
        };
        for (entry, node) in gorgias().toc.iter().zip(gorgias().nodes()) {
            let filename = node.filename;
            if entry.depth != 0 {
                continue;
            }
            let (_, content) = result
                .files
                .iter()
                .find(|(n, _)| n == &filename)
                .expect("conversation file present");
            assert!(
                !content.contains("{{{"),
                "{filename} (depth 0) contains a marker"
            );
            let body_after_heading = content
                .split_once(&format!("## {}\n", entry.label))
                .map(|x| x.1)
                .unwrap_or("");
            assert!(
                body_after_heading.trim().is_empty(),
                "{filename} (depth 0) has body content: {body_after_heading:?}"
            );
        }
    }

    #[test]
    fn speaker_lines_total_1081_with_the_expected_distribution() {
        let Some(result) = convert_real() else {
            return;
        };
        assert_eq!(result.turns.len(), 1081);
        let mut by_speaker: BTreeMap<&str, usize> = BTreeMap::new();
        for (speaker, _, _) in &result.turns {
            *by_speaker.entry(speaker.as_str()).or_default() += 1;
        }
        let expected: BTreeMap<&str, usize> = [
            ("Σωκράτης", 527),
            ("Καλλίκλης", 236),
            ("Πῶλος", 207),
            ("Γοργίας", 97),
            ("Χαιρεφῶν", 14),
        ]
        .into_iter()
        .collect();
        assert_eq!(by_speaker, expected);
    }

    #[test]
    fn no_modifier_letter_apostrophe_survives() {
        let Some(result) = convert_real() else {
            return;
        };
        for (name, content) in &result.files {
            assert!(
                !content.contains('\u{02BC}'),
                "{name} still contains U+02BC (elision not unified)"
            );
        }
    }

    #[test]
    fn editorial_bracket_shapes_match_source_counts() {
        let Some(result) = convert_real() else {
            return;
        };
        let mut angle = 0usize;
        let mut square = 0usize;
        for (_, content) in &result.files {
            angle += content.matches('⟨').count();
            assert_eq!(content.matches('⟨').count(), content.matches('⟩').count());
            square += content.matches('[').count();
            assert_eq!(content.matches('[').count(), content.matches(']').count());
        }
        assert_eq!(angle, 4, "<add> count");
        assert_eq!(square, 17, "<del> count");
    }

    #[test]
    fn verse_lines_total_10() {
        let Some(result) = convert_real() else {
            return;
        };
        let count: usize = result
            .files
            .iter()
            .map(|(_, c)| c.lines().filter(|l| l.starts_with("| ")).count())
            .sum();
        assert_eq!(count, 10);
    }

    #[test]
    fn quotations_report_has_one_row_per_quote_or_q() {
        let Some(result) = convert_real() else {
            return;
        };
        // 15 <quote> + 33 <q> = 48.
        assert_eq!(result.report.len(), 48);
    }

    /// The rule is "first genuine turn whose section-in-force is the anchor",
    /// and it has to be a rule rather than a lookup table because 14 of the 19
    /// anchors sit in a section carrying several turns. This pins the turns it
    /// resolves to, so a change in the source or the TOC that moves a division
    /// boundary fails here rather than silently re-splitting the corpus.
    #[test]
    fn divisions_open_on_the_first_turn_of_their_anchor_section() {
        let Some(result) = convert_real() else {
            return;
        };
        assert_eq!(
            result.division_opening_said_indices,
            vec![
                0, 46, 99, 153, 211, 273, 359, 401, 481, 624, 634, 690, 793, 892, 969, 984, 1029,
                1069, 1102,
            ]
        );
    }

    #[test]
    fn division_boundaries_strictly_increase() {
        let Some(result) = convert_real() else {
            return;
        };
        let idx = &result.division_opening_said_indices;
        assert!(idx.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(idx.len(), 19);
    }

    #[test]
    fn no_file_contains_a_bare_double_brace() {
        let Some(result) = convert_real() else {
            return;
        };
        for (name, content) in &result.files {
            let bytes = content.as_bytes();
            let mut i = 0;
            while let Some(rel) = content[i..].find("{{") {
                let idx = i + rel;
                assert!(
                    bytes[idx..].starts_with(b"{{{"),
                    "{name} contains a bare {{{{ not part of a {{{{{{ marker at byte {idx}"
                );
                i = idx + 2;
            }
        }
    }

    const TWO_TURNS_IN_ONE_SECTION: &str = r##"<body><said who="#Σωκράτης"><milestone unit="section" resp="Stephanus" n="2a"/><label>ΣΩ.</label> ναί.</said><said who="#Εὐθύφρων"><label>ΕΥΘ.</label> τί δʼ οὔ;</said></body>"##;

    fn two_divisions(second: Opening) -> Dialogue {
        let division = |label, opens| staged::Division {
            stephanus: "2a",
            depth: 0,
            label,
            opens,
        };
        Dialogue {
            corpus: "test",
            tei_file: "",
            slug: "",
            title_grc: "",
            title_en: "",
            original_year: 0,
            volume: "",
            volume_year: "",
            source: "",
            about: "",
            about_en: "",
            toc: Vec::leak(vec![
                division("One", Opening::Section),
                division("Two", second),
            ]),
        }
    }

    #[test]
    fn a_division_can_open_on_a_later_speech_of_its_section() {
        let result = convert_tei_str(
            &two_divisions(Opening::Speech("τί δ\u{2BC} οὔ")),
            TWO_TURNS_IN_ONE_SECTION,
            None,
        )
        .unwrap();
        assert_eq!(result.division_opening_said_indices, vec![0, 1]);
        assert!(
            result.files[0]
                .1
                .ends_with("@ Σωκράτης\n\n{{{ 2a }}} ναί.\n")
        );
        assert!(result.files[1].1.contains("@ Εὐθύφρων"));
    }

    #[test]
    fn opening_words_that_match_no_speech_are_refused() {
        assert!(
            convert_tei_str(
                &two_divisions(Opening::Speech("οὐδαμῶς")),
                TWO_TURNS_IN_ONE_SECTION,
                None
            )
            .is_err()
        );
    }

    const ONE_LONG_SPEECH: &str = r##"<body><said who="#Σωκράτης"><milestone unit="section" resp="Stephanus" n="1e"/><label>ΣΩ.</label> πρῶτον. <milestone unit="section" resp="Stephanus" n="2a"/> δεύτερόν ἐστʼ ἐκεῖνο, δεύτερον. τρίτον.</said></body>"##;

    fn divisions_at_1e_and_2a(second: Opening) -> Dialogue {
        let division = |stephanus, label, opens| staged::Division {
            stephanus,
            depth: 0,
            label,
            opens,
        };
        Dialogue {
            toc: Vec::leak(vec![
                division("1e", "One", Opening::Section),
                division("2a", "Two", second),
            ]),
            ..two_divisions(Opening::Section)
        }
    }

    fn split_long_speech(words: &'static str) -> Result<ConversionResult, String> {
        convert_tei_str(
            &divisions_at_1e_and_2a(Opening::Sentence(words)),
            ONE_LONG_SPEECH,
            None,
        )
    }

    #[test]
    fn a_division_can_open_on_a_sentence_and_takes_its_marker_along() {
        let files = split_long_speech("δεύτερόν ἐστ’ ἐκεῖνο").unwrap().files;
        assert!(files[0].1.ends_with("@ Σωκράτης\n\n{{{ 1e }}} πρῶτον.\n"));
        assert!(
            files[1]
                .1
                .ends_with("## Two\n\n{{{ 2a }}} δεύτερόν ἐστ’ ἐκεῖνο, δεύτερον. τρίτον.\n")
        );
    }

    #[test]
    fn a_division_opening_past_its_marker_leaves_the_marker_behind() {
        let files = split_long_speech("τρίτον").unwrap().files;
        assert!(files[0].1.ends_with("δεύτερον.\n"));
        assert!(files[1].1.ends_with("## Two\n\nτρίτον.\n"));
    }

    #[test]
    fn a_new_paragraph_can_open_a_division_after_a_dash() {
        let dialogue = divisions_at_1e_and_2a(Opening::Sentence("ὦ παῖδες"));
        let xml = r##"<body><said who="#Σωκράτης"><milestone unit="section" resp="Stephanus" n="1e"/><label>ΣΩ.</label> ἔλεγον δὲ τάδε— <milestone unit="section" resp="Stephanus" n="SECOND"/> <milestone ed="P" unit="para"/>ὦ παῖδες, ἀκούετε.</said></body>"##
            .replace("SECOND", dialogue.toc[1].stephanus);
        let files = convert_tei_str(&dialogue, &xml, None).unwrap().files;
        assert!(files[0].1.ends_with("ἔλεγον δὲ τάδε—\n"));
        assert!(files[1].1.ends_with("}}} ὦ παῖδες, ἀκούετε.\n"));
    }

    #[test]
    fn a_section_shared_by_two_letters_is_marked_once() {
        let dialogue = Dialogue {
            corpus: "plato35",
            ..divisions_at_1e_and_2a(Opening::Sentence("δεύτερον"))
        };
        let shared = dialogue.toc[1].stephanus;
        let xml = r##"<body><div type="textpart" subtype="letter" n="1"><p><milestone unit="section" resp="Stephanus" n="1e"/>ἀρχή. <milestone unit="section" resp="Stephanus" n="SHARED"/>πρῶτον.</p></div><div type="textpart" subtype="letter" n="2"><p><milestone unit="section" resp="Stephanus" n="SHARED"/>δεύτερον.</p></div></body>"##
            .replace("SHARED", shared);
        let files = convert_tei_str(&dialogue, &xml, None).unwrap().files;
        let marker = format!("{{{{{{ {shared} }}}}}}");
        assert_eq!(files[0].1.matches(&marker).count(), 1);
        assert!(files[1].1.ends_with("\n\nδεύτερον.\n"));
    }

    #[test]
    fn a_staged_work_is_read_no_further_than_the_book_asked_for() {
        let xml = r##"<body><div type="edition"><div type="textpart" subtype="book" n="1"><said who="#Ἀθηναῖος"><milestone unit="section" resp="Stephanus" n="2a"/>ναί.</said></div><div type="textpart" subtype="book" n="2"><said who="#Ἀθηναῖος"><milestone unit="section" resp="Stephanus" n="2b"/>πάνυ.</said></div></div></body>"##;
        let markers = |last| {
            let mut nodes = xml::parse_body(xml::extract_body(xml).unwrap()).unwrap();
            convert::drop_books_after(&mut nodes, last)?;
            Ok::<_, String>(convert::find_markers(&convert::render_block(
                &nodes,
                &mut Ctx::default(),
            )))
        };
        assert_eq!(markers(1).unwrap(), ["2a"]);
        assert_eq!(markers(2).unwrap(), ["2a", "2b"]);
        assert!(markers(3).is_err());
    }

    #[test]
    fn a_supplied_speech_keeps_its_speaker_outside_the_bracket() {
        let xml = r##"<body><said who="#Σωκράτης"><milestone unit="section" resp="Stephanus" n="2a"/><label>ΣΩ.</label> πρῶτον.</said><p><add><said who="#Κρίτων"><milestone unit="section" resp="Stephanus" n="2b"/><label>ΚΡ.</label> ναί.</said></add></p></body>"##;
        let mut dialogue = two_divisions(Opening::Section);
        dialogue.toc = &dialogue.toc[..1];
        let files = convert_tei_str(&dialogue, xml, None).unwrap().files;
        assert!(
            files[0].1.ends_with("@ Κρίτων\n\n{{{ 2b }}} ⟨ναί.⟩\n"),
            "{}",
            files[0].1
        );
    }

    #[test]
    fn a_division_cannot_open_inside_a_sentence() {
        assert!(split_long_speech("ἐκεῖνο").is_err());
    }

    #[test]
    fn punctuation_fused_to_a_letter_is_reported() {
        assert_eq!(
            fused_punctuation("τί δή;γ οὐ λέγεις.ἀλλὰ ναί. [εἴρηται γάρ.]γ"),
            ["δή;γ", "λέγεις.ἀλλὰ", "γάρ.]γ"]
        );
    }
}
