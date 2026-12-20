use sqlx::PgPool;
use std::collections::HashMap;
use uuid::Uuid;

use crate::modules::corpus::bibliography::models::{
    LinkedPassage, ParentSourceResponse, ReferenceDirection, ResourceResponse,
    ResourceReviewStatus, ResourceScope, ResourceSubmissionListResponse,
    ResourceSubmissionResponse, ResourceSubmitter, ResourceType, SentenceKind,
    SourcePersonResponse, SourceResponse, SourceType, VerbatimKind,
};
use crate::modules::corpus::bibliography::sources::db::{fetch_source_persons, get_source};
use crate::system::error::AppError;

struct ResourceRow {
    id: Uuid,
    direction: ReferenceDirection,
    resource_type: ResourceType,
    verbatim_kind: Option<VerbatimKind>,
    start_number: Option<i32>,
    end_number: Option<i32>,
    sentence_kind: SentenceKind,
    quoted_text: Option<String>,
    editor_note: Option<String>,
    source_page_start: Option<i32>,
    source_page_end: Option<i32>,
    source_location_freeform: Option<String>,
    is_featured: bool,
    weight: i16,
    admin_notes: Option<String>,
    review_status: ResourceReviewStatus,
    scope: ResourceScope,
    created_at: time::OffsetDateTime,
    // Source fields (joined)
    src_id: Option<Uuid>,
    src_type: Option<SourceType>,
    src_title: Option<String>,
    src_title_display: Option<String>,
    src_year: Option<i16>,
    src_original_year: Option<i16>,
    src_original_year_circa: Option<bool>,
    src_publisher: Option<String>,
    src_publication_place: Option<String>,
    src_isbn: Option<Vec<String>>,
    src_doi: Option<String>,
    src_edition: Option<String>,
    src_volume: Option<String>,
    src_journal_name: Option<String>,
    src_url: Option<String>,
    src_page_start: Option<i32>,
    src_page_end: Option<i32>,
    src_parent_id: Option<Uuid>,
    src_translation_of_id: Option<Uuid>,
    src_created_by: Option<Uuid>,
    src_protected: Option<bool>,
    // The other end's sentences when it is a Scholia passage: the target for
    // a row read from its anchor, the anchor for one read from its target.
    counterpart_start_id: Option<Uuid>,
    counterpart_end_id: Option<Uuid>,
}

pub async fn list_resources(
    pool: &PgPool,
    book_id: Uuid,
    start: i32,
    end: i32,
    kind: SentenceKind,
    // The reader only sees approved resources, plus the caller's own pending
    // submissions (so a submitter gets immediate feedback that their suggestion
    // landed). `None` for anonymous callers → approved only. Rejected rows are
    // never surfaced here; they live in the editor queue.
    viewer_id: Option<Uuid>,
    // `admin_notes` is an editor-internal field. This endpoint is public, so
    // callers without ResourcesManage must never receive it. Editor callers
    // (create/update re-fetch) pass `true`.
    include_admin_notes: bool,
) -> Result<Vec<ResourceResponse>, AppError> {
    let rows = sqlx::query_as!(
        ResourceRow,
        r#"SELECT r.id AS "id!",
                  r.direction AS "direction!: ReferenceDirection",
                  r.resource_type AS "resource_type!: ResourceType",
                  r.verbatim_kind AS "verbatim_kind?: VerbatimKind",
                  ss.sentence_number AS "start_number?",
                  se.sentence_number AS "end_number?",
                  r.sentence_kind AS "sentence_kind!: SentenceKind",
                  r.quoted_text, r.editor_note,
                  r.source_page_start, r.source_page_end, r.source_location_freeform,
                  r.is_featured AS "is_featured!", r.weight AS "weight!", r.admin_notes,
                  r.review_status AS "review_status!: ResourceReviewStatus",
                  r.scope AS "scope!: ResourceScope",
                  r.created_at AS "created_at!",
                  s.id AS "src_id?",
                  s.source_type AS "src_type?: SourceType",
                  s.title AS "src_title?",
                  s.title_display AS "src_title_display?",
                  s.publication_year AS "src_year?",
                  s.original_year AS "src_original_year?",
                  s.original_year_circa AS "src_original_year_circa?",
                  s.publisher AS "src_publisher?",
                  s.publication_place AS "src_publication_place?",
                  s.isbn AS "src_isbn?",
                  s.doi AS "src_doi?",
                  s.edition AS "src_edition?",
                  s.volume AS "src_volume?",
                  s.journal_name AS "src_journal_name?",
                  s.url AS "src_url?",
                  s.page_start AS "src_page_start?",
                  s.page_end AS "src_page_end?",
                  s.parent_source_id AS "src_parent_id?",
                  s.translation_of_id AS "src_translation_of_id?",
                  s.created_by AS "src_created_by?",
                  s.protected AS "src_protected?",
                  r.target_sentence_start_id AS counterpart_start_id,
                  r.target_sentence_end_id AS counterpart_end_id
           FROM resources r
           JOIN sentences ss ON ss.id = r.anchor_sentence_start_id
           LEFT JOIN sentences se ON se.id = r.anchor_sentence_end_id
           LEFT JOIN sentences lts ON lts.id = r.target_sentence_start_id
           LEFT JOIN books lbk ON lbk.id = lts.book_id
           LEFT JOIN sources s ON s.id = COALESCE(r.source_id, lbk.source_id)
           WHERE r.book_id = $1
             AND r.archived_at IS NULL
             AND r.sentence_kind = $2::sentence_kind
             AND ss.sentence_number <= $4
             AND COALESCE(se.sentence_number, ss.sentence_number) >= $3
             AND (r.review_status = 'approved'
                  OR (r.submitted_by = $5 AND r.review_status = 'pending'))
           "#,
        book_id,
        kind as _,
        start,
        end,
        viewer_id,
    )
    .fetch_all(pool)
    .await?;

    let reader_language = sqlx::query_scalar!("SELECT language FROM books WHERE id = $1", book_id)
        .fetch_one(pool)
        .await?;
    let lang = Some(reader_language.as_str());

    let mut resources = build_resource_responses(pool, rows, include_admin_notes, lang).await?;

    // Links whose cited end lies in this range, read from that end.
    let cited_here = list_linked_here(
        pool,
        book_id,
        start,
        end,
        kind,
        viewer_id,
        include_admin_notes,
        lang,
    )
    .await?;
    // Sibling-edition resources projected through canonical passages
    // (ADR 0008), from either end of a link. Approved only — pending stays
    // visible solely to its submitter on its origin edition.
    let projected = list_projected_resources(pool, book_id, start, end, kind, lang).await?;
    let projected_cited = list_projected_linked_here(pool, book_id, start, end, kind, lang).await?;

    resources.extend(cited_here);
    resources.extend(projected);
    resources.extend(projected_cited);
    rank_resources(pool, &mut resources, viewer_id).await?;

    Ok(resources)
}

/// Links whose target overlaps the requested range on this book, reported
/// from the target's side: `referenced_by`, placed at the target sentences,
/// with the citing passage as counterpart and its book as source. Scope is
/// the cataloguer's claim about the citing end, so it reads as `work` here.
async fn list_linked_here(
    pool: &PgPool,
    book_id: Uuid,
    start: i32,
    end: i32,
    kind: SentenceKind,
    viewer_id: Option<Uuid>,
    include_admin_notes: bool,
    reader_language: Option<&str>,
) -> Result<Vec<ResourceResponse>, AppError> {
    let rows = sqlx::query_as!(
        ResourceRow,
        r#"SELECT r.id,
                  'referenced_by'::reference_direction AS "direction!: ReferenceDirection",
                  r.resource_type AS "resource_type: ResourceType",
                  r.verbatim_kind AS "verbatim_kind?: VerbatimKind",
                  ts.sentence_number AS "start_number?",
                  te.sentence_number AS "end_number?",
                  $2::sentence_kind AS "sentence_kind!: SentenceKind",
                  r.quoted_text, r.editor_note,
                  r.source_page_start, r.source_page_end, r.source_location_freeform,
                  r.is_featured, r.weight, r.admin_notes,
                  r.review_status AS "review_status: ResourceReviewStatus",
                  'work'::resource_scope AS "scope!: ResourceScope",
                  r.created_at,
                  s.id AS "src_id?",
                  s.source_type AS "src_type?: SourceType",
                  s.title AS "src_title?",
                  s.title_display AS "src_title_display?",
                  s.publication_year AS "src_year?",
                  s.original_year AS "src_original_year?",
                  s.original_year_circa AS "src_original_year_circa?",
                  s.publisher AS "src_publisher?",
                  s.publication_place AS "src_publication_place?",
                  s.isbn AS "src_isbn?",
                  s.doi AS "src_doi?",
                  s.edition AS "src_edition?",
                  s.volume AS "src_volume?",
                  s.journal_name AS "src_journal_name?",
                  s.url AS "src_url?",
                  s.page_start AS "src_page_start?",
                  s.page_end AS "src_page_end?",
                  s.parent_source_id AS "src_parent_id?",
                  s.translation_of_id AS "src_translation_of_id?",
                  s.created_by AS "src_created_by?",
                  s.protected AS "src_protected?",
                  r.anchor_sentence_start_id AS "counterpart_start_id?",
                  r.anchor_sentence_end_id AS counterpart_end_id
           FROM resources r
           JOIN sentences ts ON ts.id = r.target_sentence_start_id
           LEFT JOIN sentences te ON te.id = r.target_sentence_end_id
           JOIN books abk ON abk.id = r.book_id
           LEFT JOIN sources s ON s.id = abk.source_id
           WHERE ts.book_id = $1
             AND r.archived_at IS NULL
             AND CASE $2::sentence_kind
                     WHEN 'body' THEN ts.block_id IS NOT NULL
                     WHEN 'footnote' THEN ts.footnote_id IS NOT NULL
                     ELSE false
                 END
             AND ts.sentence_number <= $4
             AND COALESCE(te.sentence_number, ts.sentence_number) >= $3
             AND (r.review_status = 'approved'
                  OR (r.submitted_by = $5 AND r.review_status = 'pending'))"#,
        book_id,
        kind as _,
        start,
        end,
        viewer_id,
    )
    .fetch_all(pool)
    .await?;

    build_resource_responses(pool, rows, include_admin_notes, reader_language).await
}

/// Upvotes worth one step of editorial weight (ADR 0017). Small while few
/// readers vote; raise it as votes grow, so they reorder within a weight
/// before they can lift a link past the editor's judgement.
const UPVOTES_PER_WEIGHT_STEP: i64 = 5;

/// Order a passage's references: featured first, then by score (editorial
/// weight plus upvotes, see `UPVOTES_PER_WEIGHT_STEP`), then source year
/// (newest first, unknown last), then source page (unknown last). Also marks
/// the ones the viewer has upvoted. Upvote counts never leave this function.
async fn rank_resources(
    pool: &PgPool,
    resources: &mut [ResourceResponse],
    viewer_id: Option<Uuid>,
) -> Result<(), AppError> {
    let ids: Vec<Uuid> = resources
        .iter()
        .filter_map(|r| Uuid::parse_str(&r.id).ok())
        .collect();
    let tallies = sqlx::query!(
        r#"SELECT resource_id,
                  count(*) AS "upvotes!",
                  bool_or(user_id = $2) AS "viewer_upvoted!"
           FROM resource_upvotes
           WHERE resource_id = ANY($1)
           GROUP BY resource_id"#,
        &ids,
        viewer_id,
    )
    .fetch_all(pool)
    .await?;
    let tallies: HashMap<String, (i64, bool)> = tallies
        .into_iter()
        .map(|t| (t.resource_id.to_string(), (t.upvotes, t.viewer_upvoted)))
        .collect();

    let mut scores = HashMap::with_capacity(resources.len());
    for r in resources.iter_mut() {
        let (upvotes, viewer_upvoted) = tallies.get(&r.id).copied().unwrap_or_default();
        r.viewer_upvoted = viewer_upvoted;
        scores.insert(
            r.id.clone(),
            i64::from(r.weight) * UPVOTES_PER_WEIGHT_STEP + upvotes,
        );
    }
    resources.sort_by(|a, b| {
        b.is_featured
            .cmp(&a.is_featured)
            .then_with(|| scores[&b.id].cmp(&scores[&a.id]))
            .then_with(|| {
                let ya = a.source.as_ref().and_then(|s| s.publication_year);
                let yb = b.source.as_ref().and_then(|s| s.publication_year);
                match (ya, yb) {
                    (Some(x), Some(y)) => y.cmp(&x),
                    (Some(_), None) => std::cmp::Ordering::Less,
                    (None, Some(_)) => std::cmp::Ordering::Greater,
                    (None, None) => std::cmp::Ordering::Equal,
                }
            })
            .then_with(|| match (a.source_page_start, b.source_page_start) {
                (Some(x), Some(y)) => x.cmp(&y),
                (Some(_), None) => std::cmp::Ordering::Less,
                (None, Some(_)) => std::cmp::Ordering::Greater,
                (None, None) => std::cmp::Ordering::Equal,
            })
    });
    Ok(())
}

/// Map raw resource rows into their nested response shape, batch-fetching the
/// joined source persons and parent sources. Shared by the reader listing and
/// the editor submission queue so both render sources identically.
/// `reader_language` shows each linked passage in that language's edition of
/// its work when one exists (see `fetch_linked_passages`); `None` keeps the
/// stored edition, as the review queue needs.
async fn build_resource_responses(
    pool: &PgPool,
    rows: Vec<ResourceRow>,
    include_admin_notes: bool,
    reader_language: Option<&str>,
) -> Result<Vec<ResourceResponse>, AppError> {
    // Collect unique source IDs and parent IDs for batch fetching
    let source_ids: Vec<Uuid> = rows.iter().filter_map(|r| r.src_id).collect();
    let parent_ids: Vec<Uuid> = rows
        .iter()
        .filter_map(|r| r.src_parent_id)
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();

    let persons_map = fetch_source_persons(pool, &source_ids).await?;
    let linked_map = fetch_linked_passages(pool, &rows, reader_language).await?;
    let mut localized_sources: HashMap<Uuid, SourceResponse> = HashMap::new();
    for shown in linked_map.values() {
        if let Some(source_id) = shown.localized_source_id
            && !localized_sources.contains_key(&source_id)
        {
            localized_sources.insert(source_id, get_source(pool, source_id).await?);
        }
    }

    // Batch fetch parent sources
    let mut parent_persons_map: HashMap<Uuid, Vec<SourcePersonResponse>> = HashMap::new();
    if !parent_ids.is_empty() {
        parent_persons_map = fetch_source_persons(pool, &parent_ids).await?;
    }

    let parent_rows = if !parent_ids.is_empty() {
        sqlx::query_as!(
            ParentRow,
            r#"SELECT id, source_type AS "source_type: SourceType", title, publication_year, publisher
               FROM sources
               WHERE id = ANY($1)"#,
            &parent_ids,
        )
        .fetch_all(pool)
        .await?
    } else {
        vec![]
    };

    let parent_map: HashMap<Uuid, ParentSourceResponse> = parent_rows
        .into_iter()
        .map(|r| {
            let persons = parent_persons_map.get(&r.id).cloned().unwrap_or_default();
            (
                r.id,
                ParentSourceResponse {
                    id: r.id.to_string(),
                    source_type: r.source_type,
                    title: r.title,
                    publication_year: r.publication_year,
                    publisher: r.publisher,
                    persons,
                },
            )
        })
        .collect();

    // Build responses
    Ok(rows
        .into_iter()
        .map(|r| {
            let shown = r.counterpart_start_id.and_then(|start| {
                linked_map
                    .get(&(start, r.counterpart_end_id.unwrap_or(start)))
                    .cloned()
            });
            let localized_source = shown
                .as_ref()
                .and_then(|p| p.localized_source_id)
                .and_then(|id| localized_sources.get(&id).cloned());
            let source = localized_source.or_else(|| {
                r.src_id.map(|sid| {
                    let persons = persons_map.get(&sid).cloned().unwrap_or_default();
                    let parent = r
                        .src_parent_id
                        .and_then(|pid| parent_map.get(&pid).cloned())
                        .map(Box::new);
                    SourceResponse {
                        id: sid.to_string(),
                        source_type: r.src_type.unwrap_or(SourceType::Book),
                        title: r.src_title.unwrap_or_default(),
                        title_display: r.src_title_display,
                        publication_year: r.src_year,
                        original_year: r.src_original_year,
                        original_year_circa: r.src_original_year_circa.unwrap_or(false),
                        publisher: r.src_publisher,
                        publication_place: r.src_publication_place,
                        isbn: r.src_isbn,
                        doi: r.src_doi,
                        edition: r.src_edition,
                        volume: r.src_volume,
                        journal_name: r.src_journal_name,
                        url: r.src_url,
                        page_start: r.src_page_start,
                        page_end: r.src_page_end,
                        translation_of_id: r.src_translation_of_id.map(|id| id.to_string()),
                        created_by: r
                            .src_created_by
                            .map(|id| id.to_string())
                            .unwrap_or_default(),
                        protected: r.src_protected.unwrap_or(false),
                        persons,
                        parent,
                    }
                })
            });
            let linked_passage = shown.map(|p| p.passage);

            ResourceResponse {
                id: r.id.to_string(),
                direction: r.direction,
                linked_passage,
                resource_type: r.resource_type,
                verbatim_kind: r.verbatim_kind,
                anchor_sentence_start_number: r.start_number.unwrap_or(0),
                anchor_sentence_end_number: r.end_number,
                sentence_kind: r.sentence_kind,
                quoted_text: r.quoted_text,
                editor_note: r.editor_note,
                source,
                source_page_start: r.source_page_start,
                source_page_end: r.source_page_end,
                source_location_freeform: r.source_location_freeform,
                is_featured: r.is_featured,
                weight: r.weight,
                viewer_upvoted: false,
                admin_notes: if include_admin_notes {
                    r.admin_notes
                } else {
                    None
                },
                review_status: r.review_status,
                scope: r.scope,
                is_projected: false,
                origin_book_slug: None,
                origin_language: None,
                projected_sentence_start_number: None,
                projected_sentence_end_number: None,
                created_at: r
                    .created_at
                    .format(&time::format_description::well_known::Rfc3339)
                    .unwrap_or_default(),
            }
        })
        .collect())
}

struct LinkedPassageRow {
    start_id: Uuid,
    end_id: Uuid,
    book_slug: String,
    book_title: String,
    language: String,
    node_slug: String,
    node_label: String,
    is_footnote: bool,
    start_number: i32,
    end_number: i32,
    excerpt: Option<String>,
    localized_source_id: Option<Uuid>,
}

#[derive(Clone)]
pub(crate) struct ShownPassage {
    pub(crate) passage: LinkedPassage,
    /// Set when the passage is shown in another edition than the one the
    /// link is stored on; the row's `source` becomes that edition's source.
    localized_source_id: Option<Uuid>,
}

async fn fetch_linked_passages(
    pool: &PgPool,
    rows: &[ResourceRow],
    reader_language: Option<&str>,
) -> Result<HashMap<(Uuid, Uuid), ShownPassage>, AppError> {
    let (starts, ends): (Vec<Uuid>, Vec<Uuid>) = rows
        .iter()
        .filter_map(|r| {
            r.counterpart_start_id
                .map(|start| (start, r.counterpart_end_id.unwrap_or(start)))
        })
        .unzip();
    resolve_passages(pool, &starts, &ends, reader_language).await
}

/// Resolve sentence ranges to passages in one query, keyed by the given
/// (start, end) sentence ids. With a `reader_language`, a passage stored in
/// another language is shown in a sibling edition in that language, mapped
/// through canonical passages (ADR 0008) — the oldest such edition when there
/// are several. Passages without canonical passages, or of works with no
/// edition in that language, stay in the stored edition.
pub(crate) async fn resolve_passages(
    pool: &PgPool,
    starts: &[Uuid],
    ends: &[Uuid],
    reader_language: Option<&str>,
) -> Result<HashMap<(Uuid, Uuid), ShownPassage>, AppError> {
    if starts.is_empty() {
        return Ok(HashMap::new());
    }

    let passages = sqlx::query_as!(
        LinkedPassageRow,
        r#"WITH shown AS (
               SELECT p.start_id, p.end_id,
                      (ss.footnote_id IS NOT NULL) AS is_footnote,
                      COALESCE(alt.book_id, ss.book_id) AS book_id,
                      COALESCE(alt.start_number, ss.sentence_number) AS start_number,
                      COALESCE(alt.end_number, se.sentence_number) AS end_number,
                      (alt.book_id IS NOT NULL) AS localized
               FROM unnest($1::uuid[], $2::uuid[]) AS p(start_id, end_id)
               JOIN sentences ss ON ss.id = p.start_id
               JOIN sentences se ON se.id = p.end_id
               JOIN books sb ON sb.id = ss.book_id
               LEFT JOIN canonical_passages cps ON cps.id = ss.canonical_passage_id
               LEFT JOIN canonical_passages cpe ON cpe.id = se.canonical_passage_id
               LEFT JOIN LATERAL (
                   SELECT t.book_id,
                          MIN(t.sentence_number) AS start_number,
                          MAX(t.sentence_number) AS end_number
                   FROM sentences t
                   JOIN books tb ON tb.id = t.book_id
                   JOIN canonical_passages c ON c.id = t.canonical_passage_id
                   WHERE tb.language = $3
                     AND sb.language <> $3
                     AND c.work_root = cps.work_root
                     AND c.sentence_kind = cps.sentence_kind
                     AND c.ordinal BETWEEN cps.ordinal
                                       AND COALESCE(cpe.ordinal, cps.ordinal)
                   GROUP BY t.book_id, tb.created_at
                   ORDER BY tb.created_at
                   LIMIT 1
               ) alt ON true
           )
           SELECT sh.start_id AS "start_id!",
                  sh.end_id AS "end_id!",
                  b.slug AS book_slug,
                  src.title AS book_title,
                  b.language,
                  n.slug AS node_slug,
                  n.label AS node_label,
                  sh.is_footnote AS "is_footnote!",
                  sh.start_number AS "start_number!",
                  sh.end_number AS "end_number!",
                  passage.excerpt,
                  CASE WHEN sh.localized THEN src.id END AS localized_source_id
           FROM shown sh
           JOIN books b ON b.id = sh.book_id
           JOIN sources src ON src.id = b.source_id
           -- One arm per sentence kind: each matches a partial index, which a
           -- single CASE filter would not.
           CROSS JOIN LATERAL (
               SELECT string_agg(x.text, ' ' ORDER BY x.sentence_number) AS excerpt,
                      (array_agg(x.node_id ORDER BY x.sentence_number))[1] AS node_id
               FROM (
                   SELECT body.text, body.node_id, body.sentence_number
                   FROM sentences body
                   WHERE NOT sh.is_footnote
                     AND body.block_id IS NOT NULL
                     AND body.book_id = sh.book_id
                     AND body.sentence_number BETWEEN sh.start_number AND sh.end_number
                   UNION ALL
                   SELECT note.text, note.node_id, note.sentence_number
                   FROM sentences note
                   WHERE sh.is_footnote
                     AND note.footnote_id IS NOT NULL
                     AND note.book_id = sh.book_id
                     AND note.sentence_number BETWEEN sh.start_number AND sh.end_number
               ) x
           ) passage
           JOIN toc_nodes n ON n.id = passage.node_id"#,
        starts,
        ends,
        reader_language,
    )
    .fetch_all(pool)
    .await?;

    Ok(passages
        .into_iter()
        .map(|p| {
            (
                (p.start_id, p.end_id),
                ShownPassage {
                    passage: LinkedPassage {
                        book_slug: p.book_slug,
                        book_title: p.book_title,
                        language: p.language,
                        node_slug: p.node_slug,
                        node_label: p.node_label,
                        sentence_kind: if p.is_footnote {
                            SentenceKind::Footnote
                        } else {
                            SentenceKind::Body
                        },
                        sentence_start_number: p.start_number,
                        sentence_end_number: (p.end_number != p.start_number)
                            .then_some(p.end_number),
                        excerpt: p.excerpt.unwrap_or_default(),
                    },
                    localized_source_id: p.localized_source_id,
                },
            )
        })
        .collect())
}

/// A projected row: every `ResourceRow` column plus the origin edition and
/// the target-local placement range.
struct PeerResourceRow {
    id: Uuid,
    direction: ReferenceDirection,
    resource_type: ResourceType,
    verbatim_kind: Option<VerbatimKind>,
    start_number: Option<i32>,
    end_number: Option<i32>,
    sentence_kind: SentenceKind,
    quoted_text: Option<String>,
    editor_note: Option<String>,
    source_page_start: Option<i32>,
    source_page_end: Option<i32>,
    source_location_freeform: Option<String>,
    is_featured: bool,
    weight: i16,
    admin_notes: Option<String>,
    review_status: ResourceReviewStatus,
    scope: ResourceScope,
    created_at: time::OffsetDateTime,
    src_id: Option<Uuid>,
    src_type: Option<SourceType>,
    src_title: Option<String>,
    src_title_display: Option<String>,
    src_year: Option<i16>,
    src_original_year: Option<i16>,
    src_original_year_circa: Option<bool>,
    src_publisher: Option<String>,
    src_publication_place: Option<String>,
    src_isbn: Option<Vec<String>>,
    src_doi: Option<String>,
    src_edition: Option<String>,
    src_volume: Option<String>,
    src_journal_name: Option<String>,
    src_url: Option<String>,
    src_page_start: Option<i32>,
    src_page_end: Option<i32>,
    src_parent_id: Option<Uuid>,
    src_translation_of_id: Option<Uuid>,
    src_created_by: Option<Uuid>,
    src_protected: Option<bool>,
    counterpart_start_id: Option<Uuid>,
    counterpart_end_id: Option<Uuid>,
    origin_book_slug: String,
    origin_language: String,
    projected_start: Option<i32>,
    projected_end: Option<i32>,
}

struct PeerExtra {
    origin_book_slug: String,
    origin_language: String,
    projected_start: Option<i32>,
    projected_end: Option<i32>,
}

impl PeerResourceRow {
    fn split(self) -> (ResourceRow, PeerExtra) {
        let extra = PeerExtra {
            origin_book_slug: self.origin_book_slug,
            origin_language: self.origin_language,
            projected_start: self.projected_start,
            projected_end: self.projected_end,
        };
        let row = ResourceRow {
            id: self.id,
            direction: self.direction,
            resource_type: self.resource_type,
            verbatim_kind: self.verbatim_kind,
            start_number: self.start_number,
            end_number: self.end_number,
            sentence_kind: self.sentence_kind,
            quoted_text: self.quoted_text,
            editor_note: self.editor_note,
            source_page_start: self.source_page_start,
            source_page_end: self.source_page_end,
            source_location_freeform: self.source_location_freeform,
            is_featured: self.is_featured,
            weight: self.weight,
            admin_notes: self.admin_notes,
            review_status: self.review_status,
            scope: self.scope,
            created_at: self.created_at,
            src_id: self.src_id,
            src_type: self.src_type,
            src_title: self.src_title,
            src_title_display: self.src_title_display,
            src_year: self.src_year,
            src_original_year: self.src_original_year,
            src_original_year_circa: self.src_original_year_circa,
            src_publisher: self.src_publisher,
            src_publication_place: self.src_publication_place,
            src_isbn: self.src_isbn,
            src_doi: self.src_doi,
            src_edition: self.src_edition,
            src_volume: self.src_volume,
            src_journal_name: self.src_journal_name,
            src_url: self.src_url,
            src_page_start: self.src_page_start,
            src_page_end: self.src_page_end,
            src_parent_id: self.src_parent_id,
            src_translation_of_id: self.src_translation_of_id,
            src_created_by: self.src_created_by,
            src_protected: self.src_protected,
            counterpart_start_id: self.counterpart_start_id,
            counterpart_end_id: self.counterpart_end_id,
        };
        (row, extra)
    }
}

// Peer split above; the submission split below mirrors it.

/// Approved resources anchored on sibling editions of the same work whose
/// canonical-passage span overlaps the requested range (ADR 0008). The
/// target span resolves the requested sentences to canonical ordinals;
/// a peer anchor matches when its own ordinal span overlaps. Sentences
/// without a passage (standalone works, figure anchors, DARBY title
/// verses) never resolve, so such selections and anchors simply don't
/// project. `admin_notes` stays origin-side (never returned here).
async fn list_projected_resources(
    pool: &PgPool,
    book_id: Uuid,
    start: i32,
    end: i32,
    kind: SentenceKind,
    reader_language: Option<&str>,
) -> Result<Vec<ResourceResponse>, AppError> {
    let rows = sqlx::query_as!(
        PeerResourceRow,
        r#"WITH target_span AS (
               SELECT cp.work_root, MIN(cp.ordinal) AS lo, MAX(cp.ordinal) AS hi
               FROM sentences ts
               JOIN canonical_passages cp ON cp.id = ts.canonical_passage_id
               WHERE ts.book_id = $1
                 AND cp.sentence_kind = $2::sentence_kind
                 AND ts.sentence_number BETWEEN $3 AND $4
               GROUP BY cp.work_root
           )
           SELECT r.id,
                  r.direction AS "direction: ReferenceDirection",
                  r.resource_type AS "resource_type: ResourceType",
                  r.verbatim_kind AS "verbatim_kind?: VerbatimKind",
                  ss.sentence_number AS "start_number?",
                  se.sentence_number AS "end_number?",
                  r.sentence_kind AS "sentence_kind: SentenceKind",
                  r.quoted_text, r.editor_note,
                  r.source_page_start, r.source_page_end, r.source_location_freeform,
                  r.is_featured,
                  r.weight,
                  NULL::TEXT AS "admin_notes?",
                  r.review_status AS "review_status: ResourceReviewStatus",
                  r.scope AS "scope: ResourceScope",
                  r.created_at,
                  s.id AS "src_id?",
                  s.source_type AS "src_type?: SourceType",
                  s.title AS "src_title?",
                  s.title_display AS "src_title_display?",
                  s.publication_year AS "src_year?",
                  s.original_year AS "src_original_year?",
                  s.original_year_circa AS "src_original_year_circa?",
                  s.publisher AS "src_publisher?",
                  s.publication_place AS "src_publication_place?",
                  s.isbn AS "src_isbn?",
                  s.doi AS "src_doi?",
                  s.edition AS "src_edition?",
                  s.volume AS "src_volume?",
                  s.journal_name AS "src_journal_name?",
                  s.url AS "src_url?",
                  s.page_start AS "src_page_start?",
                  s.page_end AS "src_page_end?",
                  s.parent_source_id AS "src_parent_id?",
                  s.translation_of_id AS "src_translation_of_id?",
                  s.created_by AS "src_created_by?",
                  s.protected AS "src_protected?",
                  r.target_sentence_start_id AS counterpart_start_id,
                  r.target_sentence_end_id AS counterpart_end_id,
                  rb.slug AS origin_book_slug,
                  rb.language AS origin_language,
                  (SELECT MIN(t2.sentence_number)
                   FROM sentences t2
                   JOIN canonical_passages c2 ON c2.id = t2.canonical_passage_id
                   WHERE t2.book_id = $1
                     AND c2.work_root = tsp.work_root
                     AND c2.sentence_kind = $2::sentence_kind
                     AND c2.ordinal BETWEEN cps.ordinal
                                        AND COALESCE(cpe.ordinal, cps.ordinal)
                  ) AS "projected_start?",
                  (SELECT MAX(t2.sentence_number)
                   FROM sentences t2
                   JOIN canonical_passages c2 ON c2.id = t2.canonical_passage_id
                   WHERE t2.book_id = $1
                     AND c2.work_root = tsp.work_root
                     AND c2.sentence_kind = $2::sentence_kind
                     AND c2.ordinal BETWEEN cps.ordinal
                                        AND COALESCE(cpe.ordinal, cps.ordinal)
                  ) AS "projected_end?"
           FROM resources r
           JOIN books rb ON rb.id = r.book_id
           JOIN sentences ss ON ss.id = r.anchor_sentence_start_id
           JOIN canonical_passages cps ON cps.id = ss.canonical_passage_id
           LEFT JOIN sentences se ON se.id = r.anchor_sentence_end_id
           LEFT JOIN canonical_passages cpe ON cpe.id = se.canonical_passage_id
           JOIN target_span tsp ON tsp.work_root = cps.work_root
           LEFT JOIN sentences lts ON lts.id = r.target_sentence_start_id
           LEFT JOIN books lbk ON lbk.id = lts.book_id
           LEFT JOIN sources s ON s.id = COALESCE(r.source_id, lbk.source_id)
           WHERE r.book_id <> $1
             AND r.archived_at IS NULL
             AND r.review_status = 'approved'
             AND r.sentence_kind = $2::sentence_kind
             AND cps.ordinal <= tsp.hi
             AND COALESCE(cpe.ordinal, cps.ordinal) >= tsp.lo"#,
        book_id,
        kind as _,
        start,
        end,
    )
    .fetch_all(pool)
    .await?;

    let (resource_rows, extras): (Vec<ResourceRow>, Vec<PeerExtra>) =
        rows.into_iter().map(PeerResourceRow::split).unzip();

    let resources = build_resource_responses(pool, resource_rows, false, reader_language).await?;

    Ok(resources
        .into_iter()
        .zip(extras)
        .map(|(mut resource, extra)| {
            resource.is_projected = true;
            resource.origin_book_slug = Some(extra.origin_book_slug);
            resource.origin_language = Some(extra.origin_language);
            resource.projected_sentence_start_number = extra.projected_start;
            resource.projected_sentence_end_number = extra.projected_end;
            resource
        })
        .collect())
}

/// Links whose target lies on a sibling edition of this work and overlaps
/// the requested range through canonical passages (ADR 0008), read from the
/// target's side. The cited end always projects at work level; `origin_*`
/// names the edition holding the target.
async fn list_projected_linked_here(
    pool: &PgPool,
    book_id: Uuid,
    start: i32,
    end: i32,
    kind: SentenceKind,
    reader_language: Option<&str>,
) -> Result<Vec<ResourceResponse>, AppError> {
    let rows = sqlx::query_as!(
        PeerResourceRow,
        r#"WITH target_span AS (
               SELECT cp.work_root, MIN(cp.ordinal) AS lo, MAX(cp.ordinal) AS hi
               FROM sentences ts
               JOIN canonical_passages cp ON cp.id = ts.canonical_passage_id
               WHERE ts.book_id = $1
                 AND cp.sentence_kind = $2::sentence_kind
                 AND ts.sentence_number BETWEEN $3 AND $4
               GROUP BY cp.work_root
           )
           SELECT r.id,
                  'referenced_by'::reference_direction AS "direction!: ReferenceDirection",
                  r.resource_type AS "resource_type: ResourceType",
                  r.verbatim_kind AS "verbatim_kind?: VerbatimKind",
                  ls.sentence_number AS "start_number?",
                  le.sentence_number AS "end_number?",
                  cps.sentence_kind AS "sentence_kind!: SentenceKind",
                  r.quoted_text, r.editor_note,
                  r.source_page_start, r.source_page_end, r.source_location_freeform,
                  r.is_featured,
                  r.weight,
                  NULL::TEXT AS "admin_notes?",
                  r.review_status AS "review_status: ResourceReviewStatus",
                  'work'::resource_scope AS "scope!: ResourceScope",
                  r.created_at,
                  s.id AS "src_id?",
                  s.source_type AS "src_type?: SourceType",
                  s.title AS "src_title?",
                  s.title_display AS "src_title_display?",
                  s.publication_year AS "src_year?",
                  s.original_year AS "src_original_year?",
                  s.original_year_circa AS "src_original_year_circa?",
                  s.publisher AS "src_publisher?",
                  s.publication_place AS "src_publication_place?",
                  s.isbn AS "src_isbn?",
                  s.doi AS "src_doi?",
                  s.edition AS "src_edition?",
                  s.volume AS "src_volume?",
                  s.journal_name AS "src_journal_name?",
                  s.url AS "src_url?",
                  s.page_start AS "src_page_start?",
                  s.page_end AS "src_page_end?",
                  s.parent_source_id AS "src_parent_id?",
                  s.translation_of_id AS "src_translation_of_id?",
                  s.created_by AS "src_created_by?",
                  s.protected AS "src_protected?",
                  r.anchor_sentence_start_id AS "counterpart_start_id?",
                  r.anchor_sentence_end_id AS counterpart_end_id,
                  lb.slug AS origin_book_slug,
                  lb.language AS origin_language,
                  (SELECT MIN(t2.sentence_number)
                   FROM sentences t2
                   JOIN canonical_passages c2 ON c2.id = t2.canonical_passage_id
                   WHERE t2.book_id = $1
                     AND c2.work_root = tsp.work_root
                     AND c2.sentence_kind = $2::sentence_kind
                     AND c2.ordinal BETWEEN cps.ordinal
                                        AND COALESCE(cpe.ordinal, cps.ordinal)
                  ) AS "projected_start?",
                  (SELECT MAX(t2.sentence_number)
                   FROM sentences t2
                   JOIN canonical_passages c2 ON c2.id = t2.canonical_passage_id
                   WHERE t2.book_id = $1
                     AND c2.work_root = tsp.work_root
                     AND c2.sentence_kind = $2::sentence_kind
                     AND c2.ordinal BETWEEN cps.ordinal
                                        AND COALESCE(cpe.ordinal, cps.ordinal)
                  ) AS "projected_end?"
           FROM resources r
           JOIN sentences ls ON ls.id = r.target_sentence_start_id
           JOIN books lb ON lb.id = ls.book_id
           JOIN canonical_passages cps ON cps.id = ls.canonical_passage_id
           LEFT JOIN sentences le ON le.id = r.target_sentence_end_id
           LEFT JOIN canonical_passages cpe ON cpe.id = le.canonical_passage_id
           JOIN target_span tsp ON tsp.work_root = cps.work_root
           JOIN books abk ON abk.id = r.book_id
           LEFT JOIN sources s ON s.id = abk.source_id
           WHERE ls.book_id <> $1
             AND r.archived_at IS NULL
             AND r.review_status = 'approved'
             AND cps.sentence_kind = $2::sentence_kind
             AND cps.ordinal <= tsp.hi
             AND COALESCE(cpe.ordinal, cps.ordinal) >= tsp.lo"#,
        book_id,
        kind as _,
        start,
        end,
    )
    .fetch_all(pool)
    .await?;

    let (resource_rows, extras): (Vec<ResourceRow>, Vec<PeerExtra>) =
        rows.into_iter().map(PeerResourceRow::split).unzip();

    let resources = build_resource_responses(pool, resource_rows, false, reader_language).await?;

    Ok(resources
        .into_iter()
        .zip(extras)
        .map(|(mut resource, extra)| {
            resource.is_projected = true;
            resource.origin_book_slug = Some(extra.origin_book_slug);
            resource.origin_language = Some(extra.origin_language);
            resource.projected_sentence_start_number = extra.projected_start;
            resource.projected_sentence_end_number = extra.projected_end;
            resource
        })
        .collect())
}

struct SentenceLookup {
    id: Uuid,
    node_id: Uuid,
}

const MAX_RANGE_SENTENCES: i32 = 15;

/// A body anchor resolves among block sentences; any other kind among
/// footnote sentences.
async fn lookup_sentence(
    pool: &PgPool,
    book_id: Uuid,
    number: i32,
    kind: SentenceKind,
) -> Result<SentenceLookup, AppError> {
    let found = if kind == SentenceKind::Body {
        sqlx::query_as!(
            SentenceLookup,
            r#"SELECT id, node_id FROM sentences
               WHERE book_id = $1 AND sentence_number = $2 AND block_id IS NOT NULL"#,
            book_id,
            number,
        )
        .fetch_optional(pool)
        .await?
    } else {
        sqlx::query_as!(
            SentenceLookup,
            r#"SELECT id, node_id FROM sentences
               WHERE book_id = $1 AND sentence_number = $2 AND footnote_id IS NOT NULL"#,
            book_id,
            number,
        )
        .fetch_optional(pool)
        .await?
    };
    found.ok_or_else(|| {
        AppError::BadRequest(format!(
            "Sentence {number} not found for kind '{}'",
            kind.as_str()
        ))
    })
}

/// Resolve a sentence range to its start sentence and (when a range was
/// given) end sentence id, enforcing the range cap.
async fn resolve_range(
    pool: &PgPool,
    book_id: Uuid,
    start: i32,
    end: Option<i32>,
    kind: SentenceKind,
) -> Result<(SentenceLookup, Option<Uuid>), AppError> {
    if end.unwrap_or(start) - start + 1 > MAX_RANGE_SENTENCES {
        return Err(AppError::BadRequest(format!(
            "Sentence range cannot exceed {MAX_RANGE_SENTENCES} sentences"
        )));
    }
    let start_sent = lookup_sentence(pool, book_id, start, kind).await?;
    let end_id = match end {
        Some(n) => Some(lookup_sentence(pool, book_id, n, kind).await?.id),
        None => None,
    };
    Ok((start_sent, end_id))
}

/// Do two books present the same work (one edition, or sibling editions)?
pub async fn same_work(pool: &PgPool, a: Uuid, b: Uuid) -> Result<bool, AppError> {
    let same = sqlx::query_scalar!(
        r#"SELECT COUNT(DISTINCT COALESCE(s.translation_of_id, s.id)) = 1 AS "same!"
           FROM books b
           JOIN sources s ON s.id = b.source_id
           WHERE b.id = ANY($1)"#,
        &[a, b][..],
    )
    .fetch_one(pool)
    .await?;
    Ok(same)
}

/// The cited end of a link, on an already-resolved book.
pub struct TargetRange {
    pub book_id: Uuid,
    pub sentence_start: i32,
    pub sentence_end: Option<i32>,
    pub sentence_kind: SentenceKind,
}

pub struct ResourceCreate<'a> {
    pub direction: ReferenceDirection,
    pub target: Option<TargetRange>,
    pub resource_type: ResourceType,
    pub verbatim_kind: Option<VerbatimKind>,
    pub sentence_start: i32,
    pub sentence_end: Option<i32>,
    pub sentence_kind: SentenceKind,
    pub source_id: Option<Uuid>,
    pub source_page_start: Option<i32>,
    pub source_page_end: Option<i32>,
    pub source_location_freeform: Option<&'a str>,
    pub quoted_text: Option<&'a str>,
    pub editor_note: Option<&'a str>,
    pub is_featured: bool,
    /// 1 passing, 2 substantive, 3 central (ADR 0017).
    pub weight: i16,
    pub admin_notes: Option<&'a str>,
    /// "approved" when an editor creates directly, "pending" for a community
    /// submission awaiting review.
    pub review_status: ResourceReviewStatus,
    /// The community submitter, when this arrived through the review flow.
    pub submitted_by: Option<Uuid>,
    /// "work" | "language" | "edition" (ADR 0008).
    pub scope: ResourceScope,
}

pub async fn create_resource(
    pool: &PgPool,
    book_id: Uuid,
    entry: ResourceCreate<'_>,
) -> Result<Uuid, AppError> {
    let (start_sent, end_sent_id) = resolve_range(
        pool,
        book_id,
        entry.sentence_start,
        entry.sentence_end,
        entry.sentence_kind,
    )
    .await?;

    let (target_start_id, target_end_id) = match &entry.target {
        Some(t) => {
            let (start, end) = resolve_range(
                pool,
                t.book_id,
                t.sentence_start,
                t.sentence_end,
                t.sentence_kind,
            )
            .await?;
            (Some(start.id), end)
        }
        None => (None, None),
    };

    let id = sqlx::query_scalar!(
        r#"INSERT INTO resources (
               book_id, resource_type, anchor_node_id,
               anchor_sentence_start_id, anchor_sentence_end_id,
               sentence_kind, source_id,
               source_page_start, source_page_end, source_location_freeform,
               verbatim_kind, quoted_text, editor_note, is_featured, admin_notes,
               review_status, submitted_by, scope,
               direction, target_sentence_start_id, target_sentence_end_id, weight
           ) VALUES (
               $1, $2::resource_type, $3, $4, $5,
               $6::sentence_kind, $7, $8, $9, $10,
               $11::verbatim_kind, $12, $13, $14, $15,
               $16::resource_review_status, $17, $18::resource_scope,
               $19::reference_direction, $20, $21, $22
           )
           RETURNING id"#,
        book_id,
        entry.resource_type as _,
        start_sent.node_id,
        start_sent.id,
        end_sent_id,
        entry.sentence_kind as _,
        entry.source_id,
        entry.source_page_start,
        entry.source_page_end,
        entry.source_location_freeform,
        entry.verbatim_kind as _,
        entry.quoted_text,
        entry.editor_note,
        entry.is_featured,
        entry.admin_notes,
        entry.review_status as _,
        entry.submitted_by,
        entry.scope as _,
        entry.direction as _,
        target_start_id,
        target_end_id,
        entry.weight,
    )
    .fetch_one(pool)
    .await?;

    Ok(id)
}

pub struct ResourceUpdate<'a> {
    pub direction: Option<ReferenceDirection>,
    pub target: Option<TargetRange>,
    pub resource_type: Option<ResourceType>,
    pub verbatim_kind: Option<Option<VerbatimKind>>,
    pub sentence_start: Option<i32>,
    pub sentence_end: Option<i32>,
    pub sentence_kind: Option<SentenceKind>,
    pub source_id: Option<Option<Uuid>>,
    pub source_page_start: Option<Option<i32>>,
    pub source_page_end: Option<Option<i32>>,
    pub source_location_freeform: Option<Option<&'a str>>,
    pub quoted_text: Option<Option<&'a str>>,
    pub editor_note: Option<Option<&'a str>>,
    pub is_featured: Option<bool>,
    pub weight: Option<i16>,
    pub admin_notes: Option<Option<&'a str>>,
    pub scope: Option<ResourceScope>,
}

impl ResourceUpdate<'_> {
    fn sets_source_field(&self) -> bool {
        matches!(self.source_id, Some(Some(_)))
            || matches!(self.source_page_start, Some(Some(_)))
            || matches!(self.source_page_end, Some(Some(_)))
            || matches!(self.source_location_freeform, Some(Some(_)))
    }
}

pub async fn update_resource(
    pool: &PgPool,
    resource_id: Uuid,
    book_id: Uuid,
    patch: ResourceUpdate<'_>,
) -> Result<(), AppError> {
    // sentence_kind only makes sense alongside a re-resolved anchor: it
    // decides whether the anchor is a body or footnote sentence, so changing
    // it without a sentence_start would leave the stored anchor inconsistent
    // (and silently no-op, since kind is only written in the range branch).
    if patch.sentence_kind.is_some() && patch.sentence_start.is_none() {
        return Err(AppError::BadRequest(
            "sentence_kind can only be changed together with sentence_start".into(),
        ));
    }

    // Scope the update to the book in the URL. The UPDATEs below match on id
    // only, so without this a resource could be re-anchored to another book's
    // sentences (leaving book_id stale and the resource invisible in its own
    // book), and an id from a different book — or a nonexistent one — would
    // silently succeed.
    let is_link = sqlx::query_scalar!(
        r#"SELECT target_sentence_start_id IS NOT NULL AS "is_link!"
           FROM resources WHERE id = $1 AND book_id = $2"#,
        resource_id,
        book_id,
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Resource not found".into()))?;

    if is_link {
        if patch.direction == Some(ReferenceDirection::ReferencedBy) {
            return Err(AppError::BadRequest(
                "A link to a Scholia passage always refers to its target".into(),
            ));
        }
        if patch.sets_source_field() {
            return Err(AppError::BadRequest(
                "A link to a Scholia passage cannot carry an external source".into(),
            ));
        }
    } else if patch.target.is_some() {
        return Err(AppError::BadRequest(
            "An external reference cannot become a link; archive it and create a link instead"
                .into(),
        ));
    }

    if let Some(start) = patch.sentence_start {
        let kind = patch.sentence_kind.unwrap_or(SentenceKind::Body);
        let (start_sent, end_sent_id) =
            resolve_range(pool, book_id, start, patch.sentence_end, kind).await?;

        sqlx::query!(
            r#"UPDATE resources
               SET anchor_node_id = $2,
                   anchor_sentence_start_id = $3,
                   anchor_sentence_end_id = $4,
                   sentence_kind = COALESCE($5::sentence_kind, sentence_kind),
                   updated_at = now()
               WHERE id = $1"#,
            resource_id,
            start_sent.node_id,
            start_sent.id,
            end_sent_id,
            patch.sentence_kind as _,
        )
        .execute(pool)
        .await?;
    }

    if let Some(t) = &patch.target {
        let (start_sent, end_sent_id) = resolve_range(
            pool,
            t.book_id,
            t.sentence_start,
            t.sentence_end,
            t.sentence_kind,
        )
        .await?;

        sqlx::query!(
            r#"UPDATE resources
               SET target_sentence_start_id = $2,
                   target_sentence_end_id = $3,
                   updated_at = now()
               WHERE id = $1"#,
            resource_id,
            start_sent.id,
            end_sent_id,
        )
        .execute(pool)
        .await?;
    }

    // Update the remaining fields, touching only those present in the patch.
    // Nullable columns carry an inner Option, so an explicit null binds NULL
    // and clears the column while an absent field is left unchanged.
    let mut qb = sqlx::QueryBuilder::new("UPDATE resources SET updated_at = now()");
    if let Some(v) = patch.direction {
        qb.push(", direction = ")
            .push_bind(v)
            .push("::reference_direction");
    }
    if let Some(v) = patch.resource_type {
        qb.push(", resource_type = ")
            .push_bind(v)
            .push("::resource_type");
    }
    if let Some(v) = patch.verbatim_kind {
        qb.push(", verbatim_kind = ")
            .push_bind(v)
            .push("::verbatim_kind");
    }
    if let Some(v) = patch.source_id {
        qb.push(", source_id = ").push_bind(v);
    }
    if let Some(v) = patch.source_page_start {
        qb.push(", source_page_start = ").push_bind(v);
    }
    if let Some(v) = patch.source_page_end {
        qb.push(", source_page_end = ").push_bind(v);
    }
    if let Some(v) = patch.source_location_freeform {
        qb.push(", source_location_freeform = ").push_bind(v);
    }
    if let Some(v) = patch.quoted_text {
        qb.push(", quoted_text = ").push_bind(v);
    }
    if let Some(v) = patch.editor_note {
        qb.push(", editor_note = ").push_bind(v);
    }
    if let Some(v) = patch.is_featured {
        qb.push(", is_featured = ").push_bind(v);
    }
    if let Some(v) = patch.weight {
        qb.push(", weight = ").push_bind(v);
    }
    if let Some(v) = patch.admin_notes {
        qb.push(", admin_notes = ").push_bind(v);
    }
    if let Some(v) = patch.scope {
        qb.push(", scope = ").push_bind(v).push("::resource_scope");
    }
    qb.push(" WHERE id = ").push_bind(resource_id);
    qb.build().execute(pool).await?;

    Ok(())
}

pub async fn soft_delete_resource(
    pool: &PgPool,
    resource_id: Uuid,
    user_id: Uuid,
) -> Result<(), AppError> {
    let result = sqlx::query!(
        r#"UPDATE resources
           SET archived_at = now(), archived_by = $2
           WHERE id = $1 AND archived_at IS NULL"#,
        resource_id,
        user_id,
    )
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Resource not found".to_string()));
    }

    Ok(())
}

/// Record the viewer's upvote. Only a live, approved reference can be
/// upvoted; upvoting twice is a no-op.
pub async fn upvote_resource(
    pool: &PgPool,
    resource_id: Uuid,
    user_id: Uuid,
) -> Result<(), AppError> {
    let live = sqlx::query_scalar!(
        r#"SELECT EXISTS (
               SELECT 1 FROM resources
               WHERE id = $1 AND archived_at IS NULL AND review_status = 'approved'
           ) AS "live!""#,
        resource_id,
    )
    .fetch_one(pool)
    .await?;
    if !live {
        return Err(AppError::NotFound("Resource not found".into()));
    }
    sqlx::query!(
        "INSERT INTO resource_upvotes (resource_id, user_id) VALUES ($1, $2)
         ON CONFLICT DO NOTHING",
        resource_id,
        user_id,
    )
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn remove_upvote(
    pool: &PgPool,
    resource_id: Uuid,
    user_id: Uuid,
) -> Result<(), AppError> {
    sqlx::query!(
        "DELETE FROM resource_upvotes WHERE resource_id = $1 AND user_id = $2",
        resource_id,
        user_id,
    )
    .execute(pool)
    .await?;
    Ok(())
}

// No caller as of the modular refactor — previously masked as reachable
// `pub` db API. Retained (not deleted) to keep this a pure reorganization;
// dead-code cleanup is tracked separately.
#[allow(dead_code)]
pub async fn get_resource_book_id(pool: &PgPool, resource_id: Uuid) -> Result<Uuid, AppError> {
    let book_id = sqlx::query_scalar!(
        r#"SELECT book_id FROM resources WHERE id = $1"#,
        resource_id,
    )
    .fetch_one(pool)
    .await?;

    Ok(book_id)
}

struct ParentRow {
    id: Uuid,
    source_type: SourceType,
    title: String,
    publication_year: Option<i16>,
    publisher: Option<String>,
}

// ── Community submission queue ──────────────────────────────────────────

/// Count resources submitted (via the review flow) by `user_id` in the last
/// 24 hours. Feeds the rate-limit gate on non-editor submissions.
pub async fn count_recent_submissions_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!"
           FROM resources
           WHERE submitted_by = $1
             AND created_at > now() - INTERVAL '24 hours'"#,
        user_id,
    )
    .fetch_one(pool)
    .await?;
    Ok(count)
}

/// A submission-queue row: every column `ResourceRow` needs plus the book,
/// submitter, and review metadata the editor sees alongside the proposal.
struct SubmissionRow {
    // Resource core (mirrors ResourceRow).
    id: Uuid,
    direction: ReferenceDirection,
    resource_type: ResourceType,
    verbatim_kind: Option<VerbatimKind>,
    start_number: Option<i32>,
    end_number: Option<i32>,
    sentence_kind: SentenceKind,
    quoted_text: Option<String>,
    editor_note: Option<String>,
    source_page_start: Option<i32>,
    source_page_end: Option<i32>,
    source_location_freeform: Option<String>,
    is_featured: bool,
    weight: i16,
    admin_notes: Option<String>,
    review_status: ResourceReviewStatus,
    scope: ResourceScope,
    created_at: time::OffsetDateTime,
    src_id: Option<Uuid>,
    src_type: Option<SourceType>,
    src_title: Option<String>,
    src_title_display: Option<String>,
    src_year: Option<i16>,
    src_original_year: Option<i16>,
    src_original_year_circa: Option<bool>,
    src_publisher: Option<String>,
    src_publication_place: Option<String>,
    src_isbn: Option<Vec<String>>,
    src_doi: Option<String>,
    src_edition: Option<String>,
    src_volume: Option<String>,
    src_journal_name: Option<String>,
    src_url: Option<String>,
    src_page_start: Option<i32>,
    src_page_end: Option<i32>,
    src_parent_id: Option<Uuid>,
    src_translation_of_id: Option<Uuid>,
    src_created_by: Option<Uuid>,
    src_protected: Option<bool>,
    counterpart_start_id: Option<Uuid>,
    counterpart_end_id: Option<Uuid>,
    // Submission context.
    book_slug: String,
    book_title: String,
    anchor_node_slug: String,
    anchor_excerpt: Option<String>,
    submitter_id: Option<Uuid>,
    submitter_display_name: Option<String>,
    review_note: Option<String>,
    reviewed_at: Option<time::OffsetDateTime>,
}

struct SubmissionExtra {
    book_slug: String,
    book_title: String,
    anchor_node_slug: String,
    anchor_excerpt: String,
    submitter: Option<ResourceSubmitter>,
    review_note: Option<String>,
    reviewed_at: Option<String>,
}

impl SubmissionRow {
    fn split(self) -> (ResourceRow, SubmissionExtra) {
        let submitter = match (self.submitter_id, self.submitter_display_name) {
            (Some(id), Some(display_name)) => Some(ResourceSubmitter {
                id: id.to_string(),
                display_name,
            }),
            _ => None,
        };
        let reviewed_at = self.reviewed_at.map(|t| {
            t.format(&time::format_description::well_known::Rfc3339)
                .unwrap_or_default()
        });
        let extra = SubmissionExtra {
            book_slug: self.book_slug,
            book_title: self.book_title,
            anchor_node_slug: self.anchor_node_slug,
            anchor_excerpt: self.anchor_excerpt.unwrap_or_default(),
            submitter,
            review_note: self.review_note,
            reviewed_at,
        };
        let row = ResourceRow {
            id: self.id,
            direction: self.direction,
            resource_type: self.resource_type,
            verbatim_kind: self.verbatim_kind,
            start_number: self.start_number,
            end_number: self.end_number,
            sentence_kind: self.sentence_kind,
            quoted_text: self.quoted_text,
            editor_note: self.editor_note,
            source_page_start: self.source_page_start,
            source_page_end: self.source_page_end,
            source_location_freeform: self.source_location_freeform,
            is_featured: self.is_featured,
            weight: self.weight,
            admin_notes: self.admin_notes,
            review_status: self.review_status,
            scope: self.scope,
            created_at: self.created_at,
            src_id: self.src_id,
            src_type: self.src_type,
            src_title: self.src_title,
            src_title_display: self.src_title_display,
            src_year: self.src_year,
            src_original_year: self.src_original_year,
            src_original_year_circa: self.src_original_year_circa,
            src_publisher: self.src_publisher,
            src_publication_place: self.src_publication_place,
            src_isbn: self.src_isbn,
            src_doi: self.src_doi,
            src_edition: self.src_edition,
            src_volume: self.src_volume,
            src_journal_name: self.src_journal_name,
            src_url: self.src_url,
            src_page_start: self.src_page_start,
            src_page_end: self.src_page_end,
            src_parent_id: self.src_parent_id,
            src_translation_of_id: self.src_translation_of_id,
            src_created_by: self.src_created_by,
            src_protected: self.src_protected,
            counterpart_start_id: self.counterpart_start_id,
            counterpart_end_id: self.counterpart_end_id,
        };
        (row, extra)
    }
}

async fn wrap_submissions(
    pool: &PgPool,
    rows: Vec<SubmissionRow>,
) -> Result<Vec<ResourceSubmissionResponse>, AppError> {
    let (resource_rows, extras): (Vec<ResourceRow>, Vec<SubmissionExtra>) =
        rows.into_iter().map(SubmissionRow::split).unzip();

    // Editor context: include admin_notes so edit-before-approve round-trips.
    let resources = build_resource_responses(pool, resource_rows, true, None).await?;

    Ok(resources
        .into_iter()
        .zip(extras)
        .map(|(resource, extra)| ResourceSubmissionResponse {
            resource,
            book_slug: extra.book_slug,
            book_title: extra.book_title,
            anchor_node_slug: extra.anchor_node_slug,
            anchor_excerpt: extra.anchor_excerpt,
            submitter: extra.submitter,
            review_note: extra.review_note,
            reviewed_at: extra.reviewed_at,
        })
        .collect())
}

pub async fn list_submissions(
    pool: &PgPool,
    statuses: &[ResourceReviewStatus],
    page: u32,
    per_page: u32,
) -> Result<ResourceSubmissionListResponse, AppError> {
    let offset = ((page.saturating_sub(1)) as i64) * per_page as i64;
    let limit = per_page as i64;
    let status_strs: Vec<String> = statuses
        .iter()
        .map(|s| review_status_str(*s).to_string())
        .collect();

    // The `?`-typed aliases inside SUBMISSION_SELECT require the compile-time
    // macro path, so the shared column list is concatenated into each literal.
    let rows = sqlx::query_as!(
        SubmissionRow,
        r#"SELECT
    r.id,
    r.direction AS "direction: ReferenceDirection",
                  r.resource_type AS "resource_type: ResourceType",
    r.verbatim_kind AS "verbatim_kind?: VerbatimKind",
    ss.sentence_number AS "start_number?",
    se.sentence_number AS "end_number?",
    r.sentence_kind AS "sentence_kind: SentenceKind",
    r.quoted_text, r.editor_note,
    r.source_page_start, r.source_page_end, r.source_location_freeform,
    r.is_featured, r.weight, r.admin_notes,
    r.review_status AS "review_status: ResourceReviewStatus",
    r.scope AS "scope: ResourceScope",
    r.created_at,
    s.id AS "src_id?",
    s.source_type AS "src_type?: SourceType",
    s.title AS "src_title?",
    s.title_display AS "src_title_display?",
    s.publication_year AS "src_year?",
    s.original_year AS "src_original_year?",
                  s.original_year_circa AS "src_original_year_circa?",
    s.publisher AS "src_publisher?",
    s.publication_place AS "src_publication_place?",
    s.isbn AS "src_isbn?",
    s.doi AS "src_doi?",
    s.edition AS "src_edition?",
    s.volume AS "src_volume?",
    s.journal_name AS "src_journal_name?",
    s.url AS "src_url?",
    s.page_start AS "src_page_start?",
    s.page_end AS "src_page_end?",
    s.parent_source_id AS "src_parent_id?",
    s.translation_of_id AS "src_translation_of_id?",
    s.created_by AS "src_created_by?",
    s.protected AS "src_protected?",
    r.target_sentence_start_id AS counterpart_start_id,
    r.target_sentence_end_id AS counterpart_end_id,
    b.slug AS book_slug,
    bs.title AS book_title,
    an.slug AS anchor_node_slug,
    (SELECT string_agg(x.text, ' ' ORDER BY x.sentence_number)
     FROM (
         SELECT body.text, body.sentence_number
         FROM sentences body
         WHERE r.sentence_kind <> 'footnote'
           AND body.block_id IS NOT NULL
           AND body.book_id = r.book_id
           AND body.sentence_number BETWEEN ss.sentence_number
                                     AND COALESCE(se.sentence_number, ss.sentence_number)
         UNION ALL
         SELECT note.text, note.sentence_number
         FROM sentences note
         WHERE r.sentence_kind = 'footnote'
           AND note.footnote_id IS NOT NULL
           AND note.book_id = r.book_id
           AND note.sentence_number BETWEEN ss.sentence_number
                                     AND COALESCE(se.sentence_number, ss.sentence_number)
     ) x
    ) AS anchor_excerpt,
    su.id AS "submitter_id?",
    su.display_name AS "submitter_display_name?",
    r.review_note,
    r.reviewed_at
           FROM resources r
           JOIN books b ON b.id = r.book_id
           JOIN sources bs ON bs.id = b.source_id
           JOIN sentences ss ON ss.id = r.anchor_sentence_start_id
           JOIN toc_nodes an ON an.id = ss.node_id
           LEFT JOIN sentences se ON se.id = r.anchor_sentence_end_id
           LEFT JOIN sentences lts ON lts.id = r.target_sentence_start_id
           LEFT JOIN books lbk ON lbk.id = lts.book_id
           LEFT JOIN sources s ON s.id = COALESCE(r.source_id, lbk.source_id)
           LEFT JOIN users su ON su.id = r.submitted_by
           WHERE r.submitted_by IS NOT NULL
             AND r.archived_at IS NULL
             AND r.review_status::TEXT = ANY($1)
           ORDER BY r.created_at DESC
           LIMIT $2 OFFSET $3"#,
        &status_strs,
        limit,
        offset,
    )
    .fetch_all(pool)
    .await?;

    let total: i64 = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!"
           FROM resources r
           WHERE r.submitted_by IS NOT NULL
             AND r.archived_at IS NULL
             AND r.review_status::TEXT = ANY($1)"#,
        &status_strs,
    )
    .fetch_one(pool)
    .await?;

    Ok(ResourceSubmissionListResponse {
        submissions: wrap_submissions(pool, rows).await?,
        total,
        page,
        per_page,
    })
}

pub async fn get_submission(
    pool: &PgPool,
    id: Uuid,
) -> Result<ResourceSubmissionResponse, AppError> {
    // The `!` overrides are needed: sqlx infers nullability from the query plan,
    // which moves `resources` to a join's nullable side once the table grows.
    let rows = sqlx::query_as!(
        SubmissionRow,
        r#"SELECT
    r.id AS "id!",
    r.direction AS "direction!: ReferenceDirection",
                  r.resource_type AS "resource_type!: ResourceType",
    r.verbatim_kind AS "verbatim_kind?: VerbatimKind",
    ss.sentence_number AS "start_number?",
    se.sentence_number AS "end_number?",
    r.sentence_kind AS "sentence_kind!: SentenceKind",
    r.quoted_text, r.editor_note,
    r.source_page_start, r.source_page_end, r.source_location_freeform,
    r.is_featured AS "is_featured!", r.weight AS "weight!", r.admin_notes,
    r.review_status AS "review_status!: ResourceReviewStatus",
    r.scope AS "scope!: ResourceScope",
    r.created_at AS "created_at!",
    s.id AS "src_id?",
    s.source_type AS "src_type?: SourceType",
    s.title AS "src_title?",
    s.title_display AS "src_title_display?",
    s.publication_year AS "src_year?",
    s.original_year AS "src_original_year?",
                  s.original_year_circa AS "src_original_year_circa?",
    s.publisher AS "src_publisher?",
    s.publication_place AS "src_publication_place?",
    s.isbn AS "src_isbn?",
    s.doi AS "src_doi?",
    s.edition AS "src_edition?",
    s.volume AS "src_volume?",
    s.journal_name AS "src_journal_name?",
    s.url AS "src_url?",
    s.page_start AS "src_page_start?",
    s.page_end AS "src_page_end?",
    s.parent_source_id AS "src_parent_id?",
    s.translation_of_id AS "src_translation_of_id?",
    s.created_by AS "src_created_by?",
    s.protected AS "src_protected?",
    r.target_sentence_start_id AS counterpart_start_id,
    r.target_sentence_end_id AS counterpart_end_id,
    b.slug AS "book_slug!",
    bs.title AS "book_title!",
    an.slug AS "anchor_node_slug!",
    (SELECT string_agg(x.text, ' ' ORDER BY x.sentence_number)
     FROM (
         SELECT body.text, body.sentence_number
         FROM sentences body
         WHERE r.sentence_kind <> 'footnote'
           AND body.block_id IS NOT NULL
           AND body.book_id = r.book_id
           AND body.sentence_number BETWEEN ss.sentence_number
                                     AND COALESCE(se.sentence_number, ss.sentence_number)
         UNION ALL
         SELECT note.text, note.sentence_number
         FROM sentences note
         WHERE r.sentence_kind = 'footnote'
           AND note.footnote_id IS NOT NULL
           AND note.book_id = r.book_id
           AND note.sentence_number BETWEEN ss.sentence_number
                                     AND COALESCE(se.sentence_number, ss.sentence_number)
     ) x
    ) AS anchor_excerpt,
    su.id AS "submitter_id?",
    su.display_name AS "submitter_display_name?",
    r.review_note,
    r.reviewed_at
           FROM resources r
           JOIN books b ON b.id = r.book_id
           JOIN sources bs ON bs.id = b.source_id
           JOIN sentences ss ON ss.id = r.anchor_sentence_start_id
           JOIN toc_nodes an ON an.id = ss.node_id
           LEFT JOIN sentences se ON se.id = r.anchor_sentence_end_id
           LEFT JOIN sentences lts ON lts.id = r.target_sentence_start_id
           LEFT JOIN books lbk ON lbk.id = lts.book_id
           LEFT JOIN sources s ON s.id = COALESCE(r.source_id, lbk.source_id)
           LEFT JOIN users su ON su.id = r.submitted_by
           WHERE r.id = $1 AND r.submitted_by IS NOT NULL"#,
        id,
    )
    .fetch_all(pool)
    .await?;

    wrap_submissions(pool, rows)
        .await?
        .into_iter()
        .next()
        .ok_or_else(|| AppError::NotFound("Submission not found".into()))
}

pub async fn review_submission(
    pool: &PgPool,
    id: Uuid,
    reviewer_id: Uuid,
    status: ResourceReviewStatus,
    review_note: Option<&str>,
) -> Result<ResourceSubmissionResponse, AppError> {
    let result = sqlx::query!(
        r#"UPDATE resources
           SET review_status = $2::resource_review_status,
               reviewed_by   = $3,
               reviewed_at   = now(),
               review_note   = $4,
               updated_at    = now()
           WHERE id = $1 AND submitted_by IS NOT NULL"#,
        id,
        review_status_str(status) as _,
        reviewer_id,
        review_note,
    )
    .execute(pool)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Submission not found".into()));
    }

    get_submission(pool, id).await
}

fn review_status_str(s: ResourceReviewStatus) -> &'static str {
    match s {
        ResourceReviewStatus::Pending => "pending",
        ResourceReviewStatus::Approved => "approved",
        ResourceReviewStatus::Rejected => "rejected",
    }
}
