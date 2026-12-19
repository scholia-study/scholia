//! Applies a curated link file to the database: passage links between two books
//! (`assets/links/internal/<citing>--<cited>.yaml`), or references between a book
//! and an external source (`assets/links/external/<author>/<citing>--<cited>.yaml`), whose
//! source and persons come from the bibliography. Each link's permanent `id` is
//! its row's `link_key`, and the file owns the rows it lists (`link_file`), so
//! a re-run inserts new links, updates corrected ones in place and removes
//! links dropped from every file, without touching references made through
//! the reader. See ADR 0016 and ADR 0017.

mod bibliography;
mod file;

use std::collections::HashMap;
use std::path::Path;

use bibliography::Bibliography;
use clap::Parser;
use file::{
    Direction, ExternalFile, InternalFile, LinkFile, Pages, ResourceType, SentenceKind,
    VerbatimKind, fingerprint_matches,
};
use sqlx::{PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

type Error = Box<dyn std::error::Error>;

#[derive(Parser)]
#[command(about = "Apply curated passage-link YAML files to PostgreSQL")]
struct Cli {
    /// Link file, e.g. assets/links/internal/hegel2--kant1.yaml. Repeat it to
    /// apply several; pass every link file so ids are checked across all of
    /// them and a link moved between files keeps its row.
    #[arg(long = "input-file", required = true)]
    input_files: Vec<String>,

    /// Persons and sources cited by external link files.
    #[arg(long, default_value = "assets/links/external/bibliography.yaml")]
    bibliography: String,

    /// PostgreSQL connection URL (overrides POSTGRES_*/DATABASE_URL env).
    #[arg(long)]
    database_url: Option<String>,

    /// Apply then roll back: validate every link without committing.
    #[arg(long)]
    dry_run: bool,
}

fn main() {
    let cli = Cli::parse();
    let rt = tokio::runtime::Runtime::new().expect("create tokio runtime");
    if let Err(e) = rt.block_on(run(cli)) {
        eprintln!("Link import failed: {e}");
        std::process::exit(1);
    }
}

/// A link file that parsed and passed every check that needs no database.
struct Parsed {
    path: String,
    /// Stored as `resources.link_file`: the file's stem, prefixed `external/`
    /// for references to external sources.
    owner: String,
    file: LinkFile,
}

impl Parsed {
    fn ids(&self) -> Vec<Uuid> {
        match &self.file {
            LinkFile::Internal(file) => file.links.iter().map(|link| link.id).collect(),
            LinkFile::External(file) => file.links.iter().map(|link| link.id).collect(),
        }
    }
}

struct Sentence {
    id: Uuid,
    node_id: Uuid,
}

struct ResolvedEnd {
    start: Sentence,
    end_id: Option<Uuid>,
}

/// One `resources` row as the file describes it.
struct Reference<'a> {
    link_key: Uuid,
    weight: i16,
    book_id: Uuid,
    anchor: ResolvedEnd,
    kind: SentenceKind,
    counterpart: Counterpart<'a>,
    resource_type: ResourceType,
    verbatim_kind: Option<VerbatimKind>,
    note: &'a str,
}

/// The end of a reference opposite its anchor.
enum Counterpart<'a> {
    Passage(ResolvedEnd),
    Source {
        id: Uuid,
        direction: Direction,
        pages: Option<Pages>,
        location: Option<&'a str>,
        quoted_text: Option<&'a str>,
    },
}

#[derive(Default)]
struct Tally {
    inserted: usize,
    updated: usize,
    unchanged: usize,
}

/// Every file is parsed and checked, and ids are compared across all of them,
/// before anything is written. Each file then applies in its own transaction:
/// one that fails is reported and the rest still run.
async fn run(cli: Cli) -> Result<(), Error> {
    dotenvy::dotenv().ok();
    let files = parse_all(&cli.input_files)?;
    let listed: Vec<Uuid> = files.iter().flat_map(Parsed::ids).collect();

    let pool = connect(&cli).await?;
    let mut failed = Vec::new();
    for parsed in &files {
        let result = match &parsed.file {
            LinkFile::Internal(file) => import_internal(&cli, &pool, parsed, file, &listed).await,
            LinkFile::External(file) => import_external(&cli, &pool, parsed, file, &listed).await,
        };
        if let Err(e) = result {
            eprintln!("{e}");
            failed.push(parsed.path.as_str());
        }
    }
    if !failed.is_empty() {
        return Err(format!(
            "{} link file(s) not applied:\n  {}",
            failed.len(),
            failed.join("\n  ")
        )
        .into());
    }
    Ok(())
}

fn parse_all(paths: &[String]) -> Result<Vec<Parsed>, Error> {
    let mut problems = Vec::new();
    let mut files = Vec::new();
    let mut seen: HashMap<Uuid, String> = HashMap::new();
    for path in paths {
        let parsed = std::fs::read_to_string(path)
            .map_err(|e| e.to_string())
            .and_then(|raw| LinkFile::parse(&raw).map_err(|e| e.to_string()));
        let file = match parsed {
            Ok(file) => file,
            Err(e) => {
                problems.push(format!("{path}: {e}"));
                continue;
            }
        };
        let Some(stem) = Path::new(path).file_stem().and_then(|s| s.to_str()) else {
            problems.push(format!("{path}: no file name"));
            continue;
        };
        let (owner, links) = match &file {
            LinkFile::Internal(file) => (
                stem.to_string(),
                file.links
                    .iter()
                    .map(|link| (link.id, link.label(), link.check()))
                    .collect::<Vec<_>>(),
            ),
            LinkFile::External(file) => (
                format!("external/{stem}"),
                file.links
                    .iter()
                    .map(|link| (link.id, link.label(), link.check()))
                    .collect(),
            ),
        };
        for (i, (id, label, check)) in links.into_iter().enumerate() {
            let at = format!("{path}: link {} ({label})", i + 1);
            if let Err(e) = check {
                problems.push(format!("{at}: {e}"));
            }
            if let Some(first) = seen.insert(id, at.clone()) {
                problems.push(format!("{at}: id {id} is also used by {first}"));
            }
        }
        files.push(Parsed {
            path: path.clone(),
            owner,
            file,
        });
    }
    if !problems.is_empty() {
        return Err(format!(
            "{} problem(s), nothing applied\n  {}",
            problems.len(),
            problems.join("\n  ")
        )
        .into());
    }
    Ok(files)
}

async fn import_internal(
    cli: &Cli,
    pool: &PgPool,
    parsed: &Parsed,
    file: &InternalFile,
    listed: &[Uuid],
) -> Result<(), Error> {
    let path = parsed.path.as_str();
    let (Some(citing_book), Some(cited_book)) = (
        book_id(pool, &file.citing_book).await?,
        book_id(pool, &file.cited_book).await?,
    ) else {
        println!(
            "{path}: skipped, {} and {} are not both imported",
            file.citing_book, file.cited_book
        );
        return Ok(());
    };
    if same_work(pool, citing_book, cited_book).await? {
        return Err(format!("{path}: a link must connect two different works").into());
    }

    let mut tx = pool.begin().await?;
    let mut rows = Vec::with_capacity(file.links.len());
    let mut problems = Vec::new();
    for (i, link) in file.links.iter().enumerate() {
        let citing = resolve_end(&mut tx, citing_book, &link.citing).await;
        let cited = resolve_end(&mut tx, cited_book, &link.cited).await;
        match (citing, cited) {
            (Ok(anchor), Ok(cited)) => rows.push(Reference {
                link_key: link.id,
                weight: link.weight.get(),
                book_id: citing_book,
                anchor,
                kind: link.citing.kind,
                counterpart: Counterpart::Passage(cited),
                resource_type: link.resource_type,
                verbatim_kind: link.verbatim_kind,
                note: link.note.trim(),
            }),
            (Err(e), _) | (_, Err(e)) => {
                problems.push(format!("link {} ({}): {e}", i + 1, link.label()))
            }
        }
    }
    fail_on(&problems, path)?;
    apply(cli, tx, parsed, listed, &rows).await
}

async fn import_external(
    cli: &Cli,
    pool: &PgPool,
    parsed: &Parsed,
    file: &ExternalFile,
    listed: &[Uuid],
) -> Result<(), Error> {
    let path = parsed.path.as_str();
    let raw = std::fs::read_to_string(&cli.bibliography)
        .map_err(|e| format!("{}: {e}", cli.bibliography))?;
    let bibliography =
        Bibliography::parse(&raw).map_err(|e| format!("{}: {e}", cli.bibliography))?;

    let Some(book) = book_id(pool, &file.book).await? else {
        println!("{path}: skipped, {} is not imported", file.book);
        return Ok(());
    };

    let mut tx = pool.begin().await?;
    let mut anchors = Vec::with_capacity(file.links.len());
    let mut problems = Vec::new();
    for (i, link) in file.links.iter().enumerate() {
        match resolve_end(&mut tx, book, &link.passage).await {
            Ok(anchor) => anchors.push(anchor),
            Err(e) => problems.push(format!("link {} ({}): {e}", i + 1, link.label())),
        }
    }
    fail_on(&problems, path)?;

    let source_id = bibliography
        .sync(&mut tx, &file.source)
        .await
        .map_err(|e| format!("{path}: {e}"))?;
    let rows: Vec<Reference> = file
        .links
        .iter()
        .zip(anchors)
        .map(|(link, anchor)| Reference {
            link_key: link.id,
            weight: link.weight.get(),
            book_id: book,
            anchor,
            kind: link.passage.kind,
            counterpart: Counterpart::Source {
                id: source_id,
                direction: file.direction,
                pages: link.pages,
                location: link.location(),
                quoted_text: link.quoted_text.as_deref().map(str::trim),
            },
            resource_type: link.resource_type,
            verbatim_kind: link.verbatim_kind,
            note: link.note.trim(),
        })
        .collect();
    apply(cli, tx, parsed, listed, &rows).await
}

async fn connect(cli: &Cli) -> Result<PgPool, Error> {
    let options = dataduct::db::pg_connect_options(cli.database_url.clone())?;
    Ok(PgPool::connect_with(options).await?)
}

/// Writes the file's rows, removes those no link file lists any more, and
/// commits unless this is a dry run. A link that moved to another file of
/// this run is still listed, so it is never removed: its new file updates
/// the same row.
async fn apply(
    cli: &Cli,
    mut tx: Transaction<'_, Postgres>,
    parsed: &Parsed,
    listed: &[Uuid],
    rows: &[Reference<'_>],
) -> Result<(), Error> {
    let path = parsed.path.as_str();
    let mut tally = Tally::default();
    for row in rows {
        upsert(&mut tx, row, &parsed.owner, &mut tally).await?;
    }

    let removed = sqlx::query(
        "DELETE FROM resources
         WHERE link_file = $1 AND NOT (link_key = ANY($2))",
    )
    .bind(&parsed.owner)
    .bind(listed)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    let ids: Vec<Uuid> = rows.iter().map(|row| row.link_key).collect();
    let archived: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM resources
         WHERE link_key = ANY($1) AND archived_at IS NOT NULL",
    )
    .bind(&ids)
    .fetch_one(&mut *tx)
    .await?;

    if cli.dry_run {
        tx.rollback().await?;
    } else {
        tx.commit().await?;
    }

    println!(
        "{path}: {} inserted, {} updated, {} unchanged, {removed} removed{}",
        tally.inserted,
        tally.updated,
        tally.unchanged,
        if cli.dry_run {
            " (dry run, rolled back)"
        } else {
            ""
        }
    );
    if archived > 0 {
        println!(
            "{path}: {archived} link(s) archived by an editor stay hidden; drop them from the file to remove them"
        );
    }
    Ok(())
}

fn fail_on(problems: &[String], path: &str) -> Result<(), Error> {
    if problems.is_empty() {
        return Ok(());
    }
    Err(format!(
        "{path}: {} problem(s), nothing applied\n  {}",
        problems.len(),
        problems.join("\n  ")
    )
    .into())
}

async fn book_id(pool: &PgPool, slug: &str) -> Result<Option<Uuid>, Error> {
    Ok(sqlx::query_scalar("SELECT id FROM books WHERE slug = $1")
        .bind(slug)
        .fetch_optional(pool)
        .await?)
}

/// Mirrors the API's same-work rule: books share a work when their sources
/// resolve to one original.
async fn same_work(pool: &PgPool, a: Uuid, b: Uuid) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT COUNT(DISTINCT COALESCE(s.translation_of_id, s.id)) = 1
         FROM books b JOIN sources s ON s.id = b.source_id
         WHERE b.id = ANY($1)",
    )
    .bind(&[a, b][..])
    .fetch_one(pool)
    .await?)
}

async fn sentence(
    tx: &mut Transaction<'_, Postgres>,
    book_id: Uuid,
    number: i32,
    kind: SentenceKind,
) -> Result<(Sentence, String), String> {
    let row = sqlx::query(
        "SELECT id, node_id, text FROM sentences
         WHERE book_id = $1 AND sentence_number = $2
           AND CASE WHEN $3 = 'footnote' THEN footnote_id IS NOT NULL
                    ELSE block_id IS NOT NULL END",
    )
    .bind(book_id)
    .bind(number)
    .bind(kind.as_str())
    .fetch_optional(&mut **tx)
    .await
    .map_err(|e| e.to_string())?
    .ok_or_else(|| format!("{} sentence {number} not found", kind.as_str()))?;
    Ok((
        Sentence {
            id: row.get("id"),
            node_id: row.get("node_id"),
        },
        row.get("text"),
    ))
}

async fn resolve_end(
    tx: &mut Transaction<'_, Postgres>,
    book_id: Uuid,
    end: &file::End,
) -> Result<ResolvedEnd, String> {
    let (start, text) = sentence(tx, book_id, end.start, end.kind).await?;
    if !fingerprint_matches(&text, &end.fp) {
        let opening: String = text.chars().take(50).collect();
        return Err(format!(
            "{} sentence {} no longer opens with \"{}\" (it reads \"{opening}…\")",
            end.kind.as_str(),
            end.start,
            end.fp
        ));
    }
    let end_id = match end.end {
        Some(n) => Some(sentence(tx, book_id, n, end.kind).await?.0.id),
        None => None,
    };
    Ok(ResolvedEnd { start, end_id })
}

async fn upsert(
    tx: &mut Transaction<'_, Postgres>,
    row: &Reference<'_>,
    owner: &str,
    tally: &mut Tally,
) -> Result<(), Error> {
    let target = match &row.counterpart {
        Counterpart::Passage(end) => Some(end),
        Counterpart::Source { .. } => None,
    };
    let (source_id, direction, pages, location, quoted_text) = match row.counterpart {
        Counterpart::Passage(_) => (None, Direction::RefersTo, None, None, None),
        Counterpart::Source {
            id,
            direction,
            pages,
            location,
            quoted_text,
        } => (Some(id), direction, pages, location, quoted_text),
    };
    // A passage link's file has no quoted text, so it leaves that column alone.
    let inserted: Option<bool> = sqlx::query_scalar(
        "INSERT INTO resources (
             book_id, resource_type, anchor_node_id,
             anchor_sentence_start_id, anchor_sentence_end_id, sentence_kind,
             verbatim_kind, editor_note, review_status, scope, direction,
             target_sentence_start_id, target_sentence_end_id, link_key,
             source_id, source_page_start, source_page_end, source_location_freeform,
             quoted_text, weight, link_file
         ) VALUES (
             $1, $2::resource_type, $3, $4, $5, $6::sentence_kind,
             $7::verbatim_kind, $8, 'approved', 'work', $9::reference_direction,
             $10, $11, $12, $13, $14, $15, $16, $17, $18, $19
         )
         ON CONFLICT (link_key) WHERE link_key IS NOT NULL DO UPDATE SET
             book_id = EXCLUDED.book_id,
             sentence_kind = EXCLUDED.sentence_kind,
             weight = EXCLUDED.weight,
             link_file = EXCLUDED.link_file,
             resource_type = EXCLUDED.resource_type,
             anchor_node_id = EXCLUDED.anchor_node_id,
             anchor_sentence_start_id = EXCLUDED.anchor_sentence_start_id,
             anchor_sentence_end_id = EXCLUDED.anchor_sentence_end_id,
             verbatim_kind = EXCLUDED.verbatim_kind,
             editor_note = EXCLUDED.editor_note,
             direction = EXCLUDED.direction,
             target_sentence_start_id = EXCLUDED.target_sentence_start_id,
             target_sentence_end_id = EXCLUDED.target_sentence_end_id,
             source_id = EXCLUDED.source_id,
             source_page_start = EXCLUDED.source_page_start,
             source_page_end = EXCLUDED.source_page_end,
             source_location_freeform = EXCLUDED.source_location_freeform,
             quoted_text = CASE WHEN EXCLUDED.source_id IS NULL THEN resources.quoted_text
                                ELSE EXCLUDED.quoted_text END,
             updated_at = now()
         WHERE (resources.book_id, resources.sentence_kind, resources.weight,
                resources.link_file, resources.resource_type, resources.anchor_node_id,
                resources.anchor_sentence_start_id, resources.anchor_sentence_end_id,
                resources.verbatim_kind, resources.editor_note, resources.direction,
                resources.target_sentence_start_id, resources.target_sentence_end_id,
                resources.source_id)
               IS DISTINCT FROM
               (EXCLUDED.book_id, EXCLUDED.sentence_kind, EXCLUDED.weight,
                EXCLUDED.link_file, EXCLUDED.resource_type, EXCLUDED.anchor_node_id,
                EXCLUDED.anchor_sentence_start_id, EXCLUDED.anchor_sentence_end_id,
                EXCLUDED.verbatim_kind, EXCLUDED.editor_note, EXCLUDED.direction,
                EXCLUDED.target_sentence_start_id, EXCLUDED.target_sentence_end_id,
                EXCLUDED.source_id)
            OR (EXCLUDED.source_id IS NOT NULL
                AND (resources.source_page_start, resources.source_page_end,
                     resources.source_location_freeform, resources.quoted_text)
                    IS DISTINCT FROM
                    (EXCLUDED.source_page_start, EXCLUDED.source_page_end,
                     EXCLUDED.source_location_freeform, EXCLUDED.quoted_text))
         RETURNING (xmax = 0)",
    )
    .bind(row.book_id)
    .bind(row.resource_type.as_str())
    .bind(row.anchor.start.node_id)
    .bind(row.anchor.start.id)
    .bind(row.anchor.end_id)
    .bind(row.kind.as_str())
    .bind(row.verbatim_kind.map(|k| k.as_str()))
    .bind(row.note)
    .bind(direction.as_str())
    .bind(target.map(|t| t.start.id))
    .bind(target.and_then(|t| t.end_id))
    .bind(row.link_key)
    .bind(source_id)
    .bind(pages.map(|p| p.start))
    .bind(pages.and_then(|p| p.end))
    .bind(location)
    .bind(quoted_text)
    .bind(row.weight)
    .bind(owner)
    .fetch_optional(&mut **tx)
    .await?;

    match inserted {
        Some(true) => tally.inserted += 1,
        Some(false) => tally.updated += 1,
        None => tally.unchanged += 1,
    }
    Ok(())
}
