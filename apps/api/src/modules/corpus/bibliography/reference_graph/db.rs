use std::collections::HashMap;

use sqlx::PgPool;
use uuid::Uuid;

use super::models::{
    ReferenceGraphEdge, ReferenceGraphPart, ReferenceGraphResponse, ReferenceGraphWork,
    ReferencePassage, ReferencePassageEnd, ReferencePassageListResponse, ReferencePassageQuery,
};
use crate::modules::corpus::bibliography::models::{
    LinkedPassage, ReferenceDirection, ResourceType, SentenceKind,
};
use crate::modules::corpus::bibliography::resources::db::resolve_passages;
use crate::system::error::AppError;

pub async fn get_reference_graph(pool: &PgPool) -> Result<ReferenceGraphResponse, AppError> {
    let edges = fetch_edges(pool).await?;
    let mut parts = fetch_parts(pool).await?;
    let works = fetch_works(pool, &edges)
        .await?
        .into_iter()
        .map(|w| ReferenceGraphWork {
            work_id: w.work_id.to_string(),
            title: w.title,
            short_title: w.short_title,
            author: w.author,
            year: w.year,
            year_circa: w.year_circa,
            parts: w
                .book_id
                .and_then(|id| parts.remove(&id))
                .unwrap_or_default(),
            book_slug: w.book_slug,
        })
        .collect();

    Ok(ReferenceGraphResponse {
        works,
        edges: edges
            .into_iter()
            .map(|e| ReferenceGraphEdge {
                citing_work_id: e.citing_work_id.to_string(),
                citing_part: e.citing_part,
                cited_work_id: e.cited_work_id.to_string(),
                cited_part: e.cited_part,
                resource_type: e.resource_type,
                count: e.count,
            })
            .collect(),
    })
}

struct EdgeRow {
    citing_work_id: Uuid,
    citing_part: Option<String>,
    cited_work_id: Uuid,
    cited_part: Option<String>,
    resource_type: ResourceType,
    count: i64,
}

async fn fetch_edges(pool: &PgPool) -> Result<Vec<EdgeRow>, AppError> {
    // A row is read from its anchor, so `referenced_by` (only ever an external
    // source, ADR 0016) is turned round here to make every edge citing → cited.
    // The parts are joined in place: as a CTE the planner takes them for a
    // handful of rows and rescans them for every link.
    let rows = sqlx::query_as!(
        EdgeRow,
        r#"WITH work_of AS (
               SELECT id AS source_id, COALESCE(translation_of_id, id) AS work_id
               FROM sources
           ),
           ends AS (
               SELECT r.direction, r.resource_type,
                      anchor.work_id AS anchor_work,
                      anchor_part.slug AS anchor_part,
                      other.work_id AS other_work,
                      target_part.slug AS other_part
               FROM resources r
               JOIN books ab ON ab.id = r.book_id
               JOIN work_of anchor ON anchor.source_id = ab.source_id
               LEFT JOIN toc_nodes anchor_node ON anchor_node.id = r.anchor_node_id
               LEFT JOIN toc_nodes anchor_part
                      ON anchor_part.book_id = anchor_node.book_id
                     AND anchor_part.path = subpath(anchor_node.path, 0, 1)
                     AND anchor_part.depth = 0
                     AND anchor_part.source_id IS NOT NULL
               LEFT JOIN sentences t ON t.id = r.target_sentence_start_id
               LEFT JOIN books tb ON tb.id = t.book_id
               LEFT JOIN toc_nodes target_node ON target_node.id = t.node_id
               LEFT JOIN toc_nodes target_part
                      ON target_part.book_id = target_node.book_id
                     AND target_part.path = subpath(target_node.path, 0, 1)
                     AND target_part.depth = 0
                     AND target_part.source_id IS NOT NULL
               JOIN work_of other ON other.source_id = COALESCE(tb.source_id, r.source_id)
               WHERE r.review_status = 'approved' AND r.archived_at IS NULL
           ),
           directed AS (
               SELECT anchor_work AS citing_work_id, anchor_part AS citing_part,
                      other_work AS cited_work_id, other_part AS cited_part,
                      resource_type
               FROM ends WHERE direction = 'refers_to'
               UNION ALL
               SELECT other_work, other_part, anchor_work, anchor_part, resource_type
               FROM ends WHERE direction = 'referenced_by'
           )
           SELECT citing_work_id AS "citing_work_id!",
                  citing_part AS "citing_part?",
                  cited_work_id AS "cited_work_id!",
                  cited_part AS "cited_part?",
                  resource_type AS "resource_type!: ResourceType",
                  COUNT(*) AS "count!"
           FROM directed
           WHERE citing_work_id <> cited_work_id
           GROUP BY 1, 2, 3, 4, 5
           ORDER BY 1, 3, 2, 4, 5"#,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

struct WorkRow {
    work_id: Uuid,
    title: String,
    short_title: Option<String>,
    author: Option<String>,
    year: Option<i16>,
    year_circa: bool,
    book_id: Option<Uuid>,
    book_slug: Option<String>,
}

async fn fetch_works(pool: &PgPool, edges: &[EdgeRow]) -> Result<Vec<WorkRow>, AppError> {
    let referenced: Vec<Uuid> = edges
        .iter()
        .flat_map(|e| [e.citing_work_id, e.cited_work_id])
        .collect();

    // One edition stands for the work: the English one, so the titles match
    // the library's. Among several the oldest printing wins (KJV for the Bible).
    let rows = sqlx::query_as!(
        WorkRow,
        r#"WITH work_of AS (
               SELECT id AS source_id, COALESCE(translation_of_id, id) AS work_id
               FROM sources
           ),
           edition AS (
               SELECT DISTINCT ON (w.work_id)
                      w.work_id, b.id AS book_id, b.slug, b.source_id
               FROM books b
               JOIN work_of w ON w.source_id = b.source_id
               JOIN sources s ON s.id = b.source_id
               ORDER BY w.work_id, (b.language = 'en') DESC,
                        s.publication_year NULLS LAST, b.slug
           )
           SELECT root.id AS "work_id!",
                  CASE WHEN compilation.is_compilation
                       THEN COALESCE(root.title_display, root.title)
                       ELSE COALESCE(shown.title_display, shown.title)
                  END AS "title!",
                  shown.title_short AS "short_title?",
                  (SELECT p.name FROM source_persons sp
                   JOIN persons p ON p.id = sp.person_id
                   WHERE sp.source_id = root.id AND sp.role = 'author'
                   ORDER BY sp.position LIMIT 1) AS "author?",
                  COALESCE(root.original_year, root.publication_year) AS "year?",
                  root.original_year_circa AS "year_circa!",
                  edition.book_id AS "book_id?",
                  edition.slug AS "book_slug?"
           FROM sources root
           LEFT JOIN edition ON edition.work_id = root.id
           JOIN sources shown ON shown.id = COALESCE(edition.source_id, root.id)
           CROSS JOIN LATERAL (
               SELECT EXISTS (
                   SELECT 1 FROM toc_nodes n
                   WHERE n.book_id = edition.book_id
                     AND n.depth = 0 AND n.source_id IS NOT NULL
               ) AS is_compilation
           ) compilation
           WHERE edition.book_id IS NOT NULL OR root.id = ANY($1)
           ORDER BY 5 NULLS FIRST, 2"#,
        &referenced,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

async fn fetch_parts(pool: &PgPool) -> Result<HashMap<Uuid, Vec<ReferenceGraphPart>>, AppError> {
    let rows = sqlx::query!(
        r#"SELECT book_id, slug, label
           FROM toc_nodes
           WHERE depth = 0 AND source_id IS NOT NULL
           ORDER BY book_id, sort_order"#,
    )
    .fetch_all(pool)
    .await?;

    let mut parts: HashMap<Uuid, Vec<ReferenceGraphPart>> = HashMap::new();
    for row in rows {
        parts
            .entry(row.book_id)
            .or_default()
            .push(ReferenceGraphPart {
                slug: row.slug,
                label: row.label,
            });
    }
    Ok(parts)
}

/// The graph titles works by their English edition, so passages are shown in
/// English too wherever an edition has them.
const SHOWN_LANGUAGE: &str = "en";

struct PassageRow {
    id: Uuid,
    direction: ReferenceDirection,
    resource_type: ResourceType,
    anchor_start_id: Option<Uuid>,
    anchor_end_id: Option<Uuid>,
    target_start_id: Option<Uuid>,
    target_end_id: Option<Uuid>,
    source_page_start: Option<i32>,
    source_page_end: Option<i32>,
    source_location_freeform: Option<String>,
    editor_note: Option<String>,
    total: i64,
}

pub async fn list_reference_passages(
    pool: &PgPool,
    query: &ReferencePassageQuery,
    limit: i64,
    offset: i64,
) -> Result<ReferencePassageListResponse, AppError> {
    let rows = sqlx::query_as!(
        PassageRow,
        r#"WITH RECURSIVE citing AS (
               SELECT $1::uuid AS source_id
               UNION ALL
               SELECT s.id FROM sources s JOIN citing c ON s.translation_of_id = c.source_id
           ),
           cited AS (
               SELECT $2::uuid AS source_id
               UNION ALL
               SELECT s.id FROM sources s JOIN cited c ON s.translation_of_id = c.source_id
           ),
           ends AS (
               SELECT r.id, r.direction, r.book_id, r.anchor_node_id, t.node_id AS other_node_id,
                      an.sort_order AS node_order,
                      anchor.sentence_number,
                      ab.source_id AS anchor_source,
                      COALESCE(tb.source_id, r.source_id) AS other_source
               FROM resources r
               JOIN books ab ON ab.id = r.book_id
               JOIN toc_nodes an ON an.id = r.anchor_node_id
               LEFT JOIN sentences anchor ON anchor.id = r.anchor_sentence_start_id
               LEFT JOIN sentences t ON t.id = r.target_sentence_start_id
               LEFT JOIN books tb ON tb.id = t.book_id
               WHERE r.review_status = 'approved' AND r.archived_at IS NULL
                 AND ($5::resource_type IS NULL OR r.resource_type = $5)
           ),
           directed AS (
               SELECT e.*,
                      CASE WHEN e.direction = 'refers_to'
                           THEN e.anchor_source ELSE e.other_source END AS citing_source,
                      CASE WHEN e.direction = 'refers_to'
                           THEN e.other_source ELSE e.anchor_source END AS cited_source,
                      CASE WHEN e.direction = 'refers_to'
                           THEN e.anchor_node_id ELSE e.other_node_id END AS citing_node,
                      CASE WHEN e.direction = 'refers_to'
                           THEN e.other_node_id ELSE e.anchor_node_id END AS cited_node
               FROM ends e
           )
           SELECT r.id,
                  r.direction AS "direction: ReferenceDirection",
                  r.resource_type AS "resource_type: ResourceType",
                  r.anchor_sentence_start_id AS anchor_start_id,
                  r.anchor_sentence_end_id AS anchor_end_id,
                  r.target_sentence_start_id AS target_start_id,
                  r.target_sentence_end_id AS target_end_id,
                  r.source_page_start,
                  r.source_page_end,
                  r.source_location_freeform,
                  r.editor_note,
                  COUNT(*) OVER () AS "total!"
           FROM directed e
           JOIN resources r ON r.id = e.id
           WHERE e.citing_source IN (SELECT source_id FROM citing)
             AND e.cited_source IN (SELECT source_id FROM cited)
             AND ($3::text IS NULL OR EXISTS (
                     SELECT 1 FROM toc_nodes n
                     JOIN toc_nodes part ON part.book_id = n.book_id AND part.slug = $3
                     WHERE n.id = e.citing_node AND n.path <@ part.path))
             AND ($4::text IS NULL OR EXISTS (
                     SELECT 1 FROM toc_nodes n
                     JOIN toc_nodes part ON part.book_id = n.book_id AND part.slug = $4
                     WHERE n.id = e.cited_node AND n.path <@ part.path))
           ORDER BY e.book_id, e.node_order, r.sentence_kind, e.sentence_number, r.id
           LIMIT $6 OFFSET $7"#,
        query.citing_work_id,
        query.cited_work_id,
        query.citing_part,
        query.cited_part,
        query.resource_type as Option<ResourceType>,
        limit,
        offset,
    )
    .fetch_all(pool)
    .await?;

    let range = |start: Option<Uuid>, end: Option<Uuid>| start.map(|s| (s, end.unwrap_or(s)));
    let (starts, ends): (Vec<Uuid>, Vec<Uuid>) = rows
        .iter()
        .flat_map(|r| {
            [
                range(r.anchor_start_id, r.anchor_end_id),
                range(r.target_start_id, r.target_end_id),
            ]
        })
        .flatten()
        .unzip();
    let shown = resolve_passages(pool, &starts, &ends, Some(SHOWN_LANGUAGE)).await?;
    let locators = fetch_locators(pool, shown.values().map(|s| &s.passage)).await?;
    let passage = |start, end| {
        let passage = &shown.get(&range(start, end)?)?.passage;
        Some(ReferencePassageEnd {
            locator: locators
                .get(&locator_key(passage))
                .cloned()
                .unwrap_or_else(|| sentence_locator(passage)),
            passage: passage.clone(),
        })
    };

    Ok(ReferencePassageListResponse {
        total: rows.first().map_or(0, |r| r.total),
        passages: rows
            .into_iter()
            .map(|r| {
                let anchor = passage(r.anchor_start_id, r.anchor_end_id);
                let target = passage(r.target_start_id, r.target_end_id);
                let (citing, cited) = match r.direction {
                    ReferenceDirection::RefersTo => (anchor, target),
                    ReferenceDirection::ReferencedBy => (target, anchor),
                };
                ReferencePassage {
                    id: r.id.to_string(),
                    resource_type: r.resource_type,
                    citing,
                    cited,
                    source_location: source_location(
                        r.source_page_start,
                        r.source_page_end,
                        r.source_location_freeform,
                    ),
                    editor_note: r.editor_note,
                }
            })
            .collect(),
    })
}

fn source_location(
    page_start: Option<i32>,
    page_end: Option<i32>,
    freeform: Option<String>,
) -> Option<String> {
    match (page_start, page_end) {
        (Some(start), Some(end)) if end != start => Some(format!("pp. {start}–{end}")),
        (Some(start), _) => Some(format!("p. {start}")),
        _ => freeform,
    }
}

type LocatorKey = (String, i32, i32);

fn locator_key(passage: &LinkedPassage) -> LocatorKey {
    let start = passage.sentence_start_number;
    (
        passage.book_slug.clone(),
        start,
        passage.sentence_end_number.unwrap_or(start),
    )
}

/// Chapter-and-verse or line locators, for editions numbered that way. Those
/// systems mark every verse or line, so the mark in force is found a sentence
/// or two back; page systems are too sparse for that and are left out.
async fn fetch_locators(
    pool: &PgPool,
    passages: impl Iterator<Item = &LinkedPassage>,
) -> Result<HashMap<LocatorKey, String>, AppError> {
    let mut slugs = Vec::new();
    let mut starts = Vec::new();
    let mut ends = Vec::new();
    for passage in passages.filter(|p| p.sentence_kind == SentenceKind::Body) {
        let (slug, start, end) = locator_key(passage);
        slugs.push(slug);
        starts.push(start);
        ends.push(end);
    }
    let rows = sqlx::query!(
        r#"SELECT p.slug AS "slug!", p.start_number AS "start_number!",
                  p.end_number AS "end_number!",
                  rs.cite_template AS "template!",
                  node.label AS node_label,
                  parent.label AS "parent_label?",
                  first.ref_value AS first_ref,
                  last.ref_value AS last_ref
           FROM unnest($1::text[], $2::int4[], $3::int4[])
                    AS p(slug, start_number, end_number)
           JOIN books b ON b.slug = p.slug
           JOIN reference_systems rs ON rs.book_id = b.id
                                    AND rs.slug IN ('verse', 'line')
                                    AND rs.cite_template IS NOT NULL
           JOIN LATERAL (
               SELECT pm.ref_value, s.node_id
               FROM sentences s
               JOIN page_markers pm ON pm.sentence_id = s.id AND pm.system_id = rs.id
               WHERE s.book_id = b.id AND s.block_id IS NOT NULL
                 AND s.sentence_number <= p.start_number
               ORDER BY s.sentence_number DESC, pm.sort_order
               LIMIT 1
           ) first ON true
           JOIN LATERAL (
               SELECT pm.ref_value
               FROM sentences s
               JOIN page_markers pm ON pm.sentence_id = s.id AND pm.system_id = rs.id
               WHERE s.book_id = b.id AND s.block_id IS NOT NULL
                 AND s.sentence_number <= p.end_number
               ORDER BY s.sentence_number DESC, pm.sort_order DESC
               LIMIT 1
           ) last ON true
           JOIN toc_nodes node ON node.id = first.node_id
           LEFT JOIN toc_nodes parent ON parent.id = node.parent_id"#,
        &slugs,
        &starts,
        &ends,
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| {
            let locator = r
                .template
                .replace("{parent}", r.parent_label.as_deref().unwrap_or_default())
                .replace("{self}", &r.node_label)
                .replace("{ref}", &ref_range(&r.first_ref, &r.last_ref))
                .trim()
                .to_string();
            ((r.slug, r.start_number, r.end_number), locator)
        })
        .collect())
}

/// `45:10–12` within a chapter, `45:24–46:2` across chapters.
fn ref_range(first: &str, last: &str) -> String {
    if first == last {
        return first.to_string();
    }
    let shortened = match (first.split_once(':'), last.split_once(':')) {
        (Some((a, _)), Some((b, verse))) if a == b => verse,
        _ => last,
    };
    format!("{first}–{shortened}")
}

fn sentence_locator(passage: &LinkedPassage) -> String {
    let prefix = match passage.sentence_kind {
        SentenceKind::Footnote => "fn. s.",
        _ => "s.",
    };
    let start = passage.sentence_start_number;
    let sentences = match passage.sentence_end_number {
        Some(end) => format!("{start}–{end}"),
        None => start.to_string(),
    };
    format!("{} · {prefix} {sentences}", passage.node_label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ref_ranges_repeat_the_chapter_only_when_it_changes() {
        assert_eq!(ref_range("45:10", "45:10"), "45:10");
        assert_eq!(ref_range("45:10", "45:12"), "45:10–12");
        assert_eq!(ref_range("45:24", "46:2"), "45:24–46:2");
        assert_eq!(ref_range("1000", "1004"), "1000–1004");
    }

    #[test]
    fn source_locations_prefer_pages() {
        let freeform = || Some("ch. 2".to_string());
        assert_eq!(
            source_location(Some(3), Some(5), freeform()).as_deref(),
            Some("pp. 3–5")
        );
        assert_eq!(
            source_location(Some(3), None, freeform()).as_deref(),
            Some("p. 3")
        );
        assert_eq!(
            source_location(None, None, freeform()).as_deref(),
            Some("ch. 2")
        );
    }
}
