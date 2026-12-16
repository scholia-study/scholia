//! Applies a curated passage-link file (`assets/links/internal/<citing>-<cited>.yaml`)
//! to the database. The file owns the rows it creates: each is named by an
//! `import_key` prefixed with the file's stem, so a re-run inserts new links,
//! updates changed ones and removes links dropped from the file, without
//! touching references made through the reader. See ADR 0016.

mod file;

use std::collections::HashSet;
use std::path::Path;

use clap::Parser;
use file::{Link, LinkFile, SentenceKind, fingerprint_matches};
use sqlx::{PgPool, Postgres, Row, Transaction};
use uuid::Uuid;

type Error = Box<dyn std::error::Error>;

#[derive(Parser)]
#[command(about = "Apply a curated passage-link YAML file to PostgreSQL")]
struct Cli {
    /// Link file, e.g. assets/links/internal/hegel2-kant1.yaml.
    #[arg(long)]
    input_file: String,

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

struct Sentence {
    id: Uuid,
    node_id: Uuid,
}

struct ResolvedEnd {
    start: Sentence,
    end_id: Option<Uuid>,
}

#[derive(Default)]
struct Tally {
    inserted: usize,
    updated: usize,
    unchanged: usize,
}

async fn run(cli: Cli) -> Result<(), Error> {
    dotenvy::dotenv().ok();
    let path = cli.input_file.as_str();
    let raw = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    let file: LinkFile = serde_yaml::from_str(&raw).map_err(|e| format!("{path}: {e}"))?;
    let prefix = Path::new(path)
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| format!("{path}: no file name"))?
        .to_string();

    let mut problems = Vec::new();
    let mut keys = HashSet::new();
    for (i, link) in file.links.iter().enumerate() {
        let key = link.import_key(&prefix);
        if let Err(e) = link.check() {
            problems.push(format!("link {} ({key}): {e}", i + 1));
        }
        if !keys.insert(key.clone()) {
            problems.push(format!("link {} ({key}): duplicate", i + 1));
        }
    }
    fail_on(&problems, path)?;

    let pool = PgPool::connect_with(dataduct::db::pg_connect_options(cli.database_url)?).await?;
    let (Some(citing_book), Some(cited_book)) = (
        book_id(&pool, &file.citing_book).await?,
        book_id(&pool, &file.cited_book).await?,
    ) else {
        println!(
            "{path}: skipped, {} and {} are not both imported",
            file.citing_book, file.cited_book
        );
        return Ok(());
    };
    if same_work(&pool, citing_book, cited_book).await? {
        return Err(format!("{path}: a link must connect two different works").into());
    }

    let mut tx = pool.begin().await?;
    let mut resolved = Vec::with_capacity(file.links.len());
    for (i, link) in file.links.iter().enumerate() {
        let citing = resolve_end(&mut tx, citing_book, &link.citing).await;
        let cited = resolve_end(&mut tx, cited_book, &link.cited).await;
        match (citing, cited) {
            (Ok(citing), Ok(cited)) => resolved.push((link, citing, cited)),
            (Err(e), _) | (_, Err(e)) => problems.push(format!(
                "link {} ({}): {e}",
                i + 1,
                link.import_key(&prefix)
            )),
        }
    }
    fail_on(&problems, path)?;

    let mut tally = Tally::default();
    for (link, citing, cited) in &resolved {
        upsert(
            &mut tx,
            &prefix,
            citing_book,
            link,
            citing,
            cited,
            &mut tally,
        )
        .await?;
    }

    let keys: Vec<String> = keys.into_iter().collect();
    let removed = sqlx::query(
        "DELETE FROM resources
         WHERE left(import_key, length($1) + 1) = $1 || ':'
           AND NOT (import_key = ANY($2))",
    )
    .bind(&prefix)
    .bind(&keys)
    .execute(&mut *tx)
    .await?
    .rows_affected();

    let archived: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM resources
         WHERE import_key = ANY($1) AND archived_at IS NOT NULL",
    )
    .bind(&keys)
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
    prefix: &str,
    citing_book: Uuid,
    link: &Link,
    citing: &ResolvedEnd,
    cited: &ResolvedEnd,
    tally: &mut Tally,
) -> Result<(), Error> {
    let inserted: Option<bool> = sqlx::query_scalar(
        "INSERT INTO resources (
             book_id, resource_type, anchor_node_id,
             anchor_sentence_start_id, anchor_sentence_end_id, sentence_kind,
             verbatim_kind, editor_note, review_status, scope, direction,
             target_sentence_start_id, target_sentence_end_id, import_key
         ) VALUES (
             $1, $2::resource_type, $3, $4, $5, $6::sentence_kind,
             $7::verbatim_kind, $8, 'approved', 'work', 'refers_to', $9, $10, $11
         )
         ON CONFLICT (import_key) WHERE import_key IS NOT NULL DO UPDATE SET
             resource_type = EXCLUDED.resource_type,
             anchor_node_id = EXCLUDED.anchor_node_id,
             anchor_sentence_start_id = EXCLUDED.anchor_sentence_start_id,
             anchor_sentence_end_id = EXCLUDED.anchor_sentence_end_id,
             verbatim_kind = EXCLUDED.verbatim_kind,
             editor_note = EXCLUDED.editor_note,
             target_sentence_start_id = EXCLUDED.target_sentence_start_id,
             target_sentence_end_id = EXCLUDED.target_sentence_end_id,
             updated_at = now()
         WHERE (resources.resource_type, resources.anchor_node_id,
                resources.anchor_sentence_start_id, resources.anchor_sentence_end_id,
                resources.verbatim_kind, resources.editor_note,
                resources.target_sentence_start_id, resources.target_sentence_end_id)
               IS DISTINCT FROM
               (EXCLUDED.resource_type, EXCLUDED.anchor_node_id,
                EXCLUDED.anchor_sentence_start_id, EXCLUDED.anchor_sentence_end_id,
                EXCLUDED.verbatim_kind, EXCLUDED.editor_note,
                EXCLUDED.target_sentence_start_id, EXCLUDED.target_sentence_end_id)
         RETURNING (xmax = 0)",
    )
    .bind(citing_book)
    .bind(link.resource_type.as_str())
    .bind(citing.start.node_id)
    .bind(citing.start.id)
    .bind(citing.end_id)
    .bind(link.citing.kind.as_str())
    .bind(link.verbatim_kind.map(|k| k.as_str()))
    .bind(link.note.trim())
    .bind(cited.start.id)
    .bind(cited.end_id)
    .bind(link.import_key(prefix))
    .fetch_optional(&mut **tx)
    .await?;

    match inserted {
        Some(true) => tally.inserted += 1,
        Some(false) => tally.updated += 1,
        None => tally.unchanged += 1,
    }
    Ok(())
}
