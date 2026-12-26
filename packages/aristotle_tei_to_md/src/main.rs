//! Perseus EpiDoc TEI (`tlg0086.tlg010.perseus-grc2.xml`, the *Nicomachean
//! Ethics* in Bywater's text) → aristotle1's curated `md_modernized`.
//!
//! Run once per batch of books. After that the markdown is the editorial
//! surface and those books are not converted again.

mod lines;
mod tei;

use std::fs;
use std::path::{Path, PathBuf};

use clap::Parser;
use common::aristotle1::{filenames, toc};

#[derive(Parser)]
#[command(about = "Convert Perseus's Nicomachean Ethics into aristotle1 curated markdown")]
struct Cli {
    /// Path to tlg0086.tlg010.perseus-grc2.xml
    #[arg(long)]
    tei_file: PathBuf,
    /// `column<TAB>line<TAB>text` table, one row per Bekker line
    #[arg(long)]
    line_witness: PathBuf,
    #[arg(long, default_value_t = 1)]
    from_book: usize,
    #[arg(long)]
    through_book: usize,
    #[arg(long, default_value = "assets/aristotle1/curated/md_modernized")]
    out_dir: PathBuf,
    /// Quotation sources and moved line marks, for review
    #[arg(
        long,
        default_value = "assets/aristotle1/derived/conversion_report.tsv"
    )]
    report: PathBuf,
}

fn main() {
    if let Err(e) = run(&Cli::parse()) {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, content: &str) -> Result<(), String> {
    fs::write(path, content).map_err(|e| format!("{}: {e}", path.display()))
}

fn run(cli: &Cli) -> Result<(), String> {
    let (blocks, notes) = tei::parse(&read(&cli.tei_file)?, cli.through_book)?;
    let witness = lines::Witness::parse(&read(&cli.line_witness)?)?;
    let (rendered, moved) = lines::render(&blocks, &witness)?;

    fs::create_dir_all(&cli.out_dir).map_err(|e| e.to_string())?;
    let (mut book, mut chapter, mut used) = (0, 0, 0);
    for (flat_index, filename) in filenames::all_filenames() {
        let entry = &toc::TOC[flat_index];
        if entry.depth == 0 {
            book += 1;
            chapter = 0;
        } else {
            chapter += 1;
        }
        if book > cli.through_book {
            break;
        }
        let paragraphs: Vec<String> = blocks
            .iter()
            .zip(&rendered)
            .filter(|(b, _)| entry.depth == 1 && (b.book, b.chapter) == (book, chapter))
            .map(|(_, lines)| lines.join("\n"))
            .collect();
        used += paragraphs.len();
        if entry.depth == 1 && paragraphs.is_empty() {
            return Err(format!("Book {book} chapter {chapter} has no text"));
        }
        if book < cli.from_book {
            continue;
        }
        let mut content = format!(
            "---\nposition: {}\nlabel: \"{label}\"\ndepth: {}\npage_bekker: \"{}\"\n---\n\n## {label}\n",
            filenames::position_number(flat_index),
            entry.depth,
            entry.bekker,
            label = entry.label,
        );
        for p in &paragraphs {
            content.push_str(&format!("\n{p}\n"));
        }
        write(&cli.out_dir.join(filename), &content)?;
    }
    if used != blocks.len() {
        return Err(format!(
            "{} of {} paragraphs belong to no chapter in the contents list",
            blocks.len() - used,
            blocks.len()
        ));
    }

    let mut report = String::from("kind\tat\tdetail\n");
    for n in &notes {
        let at = n.at.map(|l| l.to_string()).unwrap_or_default();
        report.push_str(&format!("quotation\t{at}\t{}\n", n.text));
    }
    for m in &moved {
        report.push_str(&format!("mark\t{}\tmoved {} letters\n", m.line, m.by));
    }
    if let Some(dir) = cli.report.parent() {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    write(&cli.report, &report)?;
    println!(
        "{} paragraphs, {} quotation sources, {} marks moved",
        blocks.len(),
        notes.len(),
        moved.len()
    );
    Ok(())
}
