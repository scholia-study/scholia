use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::writing::reference_marks::models::ReferenceMarksResponse;
use crate::system::error::AppError;

/// How many references the reader's panel lists for each sentence, by
/// direction: the book-wide counterpart of `list_resources` and
/// `list_article_references`, whose visibility rules it must keep to.
///
/// `ends` holds every passage a reference touches: where it is anchored, the
/// far end of a passage link, and what published articles quote. Those on
/// this book count on their own sentence range; those on a sibling edition reach
/// it through canonical passages (ADR 0008). Pending rows stay on the edition
/// they were submitted to.
///
/// `located` starts from the work's sentences, not from `ends`, so references to
/// other works cost no sentence lookup. It relies on
/// `idx_sentences_book_reading` to leave the wide table rows unread.
pub async fn list_reference_marks(
    pool: &PgPool,
    book_id: Uuid,
    node_slug: Option<&str>,
    viewer_id: Uuid,
) -> Result<ReferenceMarksResponse, AppError> {
    if let Some(slug) = node_slug {
        sqlx::query_scalar!(
            "SELECT id FROM toc_nodes WHERE book_id = $1 AND slug = $2",
            book_id,
            slug,
        )
        .fetch_optional(pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Node not found: {slug}")))?;
    }

    let rows = sqlx::query!(
        r#"WITH target AS (
               SELECT COALESCE(src.translation_of_id, src.id) AS work_root
               FROM books b
               JOIN sources src ON src.id = b.source_id
               WHERE b.id = $1
           ),
           editions AS MATERIALIZED (
               SELECT b.id
               FROM books b
               JOIN sources src ON src.id = b.source_id
               WHERE COALESCE(src.translation_of_id, src.id) = (SELECT work_root FROM target)
           ),
           scope AS MATERIALIZED (
               SELECT n.id
               FROM toc_nodes n
               WHERE n.book_id = $1
                 AND ($2::text IS NULL
                      OR n.path <@ (SELECT p.path FROM toc_nodes p
                                    WHERE p.book_id = $1 AND p.slug = $2))
           ),
           visible_resources AS MATERIALIZED (
               SELECT id, direction, review_status,
                      anchor_sentence_start_id, anchor_sentence_end_id,
                      target_sentence_start_id, target_sentence_end_id
               FROM resources
               WHERE archived_at IS NULL
                 AND (review_status = 'approved'
                      OR (submitted_by = $3 AND review_status = 'pending'))
           ),
           ends AS MATERIALIZED (
               SELECT id AS ref_id, direction,
                      anchor_sentence_start_id AS start_id,
                      anchor_sentence_end_id AS end_id,
                      review_status = 'approved' AS projects
               FROM visible_resources
               UNION ALL
               SELECT id, 'referenced_by'::reference_direction,
                      target_sentence_start_id, target_sentence_end_id,
                      review_status = 'approved'
               FROM visible_resources
               WHERE target_sentence_start_id IS NOT NULL
               UNION ALL
               SELECT apr.article_id, 'referenced_by'::reference_direction,
                      apr.anchor_sentence_start_id, apr.anchor_sentence_end_id, true
               FROM article_passage_references apr
               JOIN articles a ON a.id = apr.article_id
               WHERE a.status IN ('published', 'archived')
           ),
           located AS MATERIALIZED (
               SELECT e.ref_id, e.direction, e.projects, ss.book_id,
                      ss.footnote_id IS NOT NULL AS in_footnote,
                      ss.margin_note_id IS NOT NULL AS in_margin,
                      ss.sentence_number AS first_number,
                      COALESCE(se.sentence_number, ss.sentence_number) AS last_number,
                      ss.canonical_passage_id AS first_passage,
                      se.canonical_passage_id AS last_passage
               FROM editions
               JOIN sentences ss ON ss.book_id = editions.id
               JOIN ends e ON e.start_id = ss.id
               LEFT JOIN sentences se ON se.id = e.end_id
           ),
           own AS MATERIALIZED (
               SELECT DISTINCT ref_id, direction, in_footnote,
                      generate_series(first_number, last_number) AS number
               FROM located
               WHERE book_id = $1
                 AND NOT in_margin
           ),
           projected AS MATERIALIZED (
               SELECT DISTINCT l.ref_id, l.direction, cps.work_root, cps.sentence_kind,
                      generate_series(cps.ordinal,
                                      COALESCE(cpe.ordinal, cps.ordinal)) AS ordinal
               FROM located l
               JOIN canonical_passages cps ON cps.id = l.first_passage
               LEFT JOIN canonical_passages cpe ON cpe.id = l.last_passage
               WHERE l.projects
                 AND l.book_id <> $1
                 AND cps.work_root = (SELECT work_root FROM target)
           ),
           shown AS MATERIALIZED (
               SELECT s.sentence_number, s.canonical_passage_id,
                      s.footnote_id IS NOT NULL AS in_footnote
               FROM sentences s
               WHERE s.book_id = $1
                 AND s.sentence_number IS NOT NULL
                 AND s.margin_note_id IS NULL
                 AND s.node_id IN (SELECT id FROM scope)
           ),
           hits AS (
               SELECT s.in_footnote, s.sentence_number AS number,
                      own.ref_id, own.direction
               FROM own
               JOIN shown s ON s.sentence_number = own.number
                           AND s.in_footnote = own.in_footnote
               UNION
               SELECT s.in_footnote, s.sentence_number, p.ref_id, p.direction
               FROM projected p
               JOIN canonical_passages cp ON cp.work_root = p.work_root
                                         AND cp.sentence_kind = p.sentence_kind
                                         AND cp.ordinal = p.ordinal
               JOIN shown s ON s.canonical_passage_id = cp.id
           )
           SELECT in_footnote AS "in_footnote!",
                  number AS "number!",
                  (COUNT(*) FILTER (WHERE direction = 'referenced_by'))::int
                      AS "referenced_by!",
                  (COUNT(*) FILTER (WHERE direction = 'refers_to'))::int
                      AS "refers_to!"
           FROM hits
           GROUP BY in_footnote, number
           ORDER BY in_footnote, number"#,
        book_id,
        node_slug,
        viewer_id,
    )
    .fetch_all(pool)
    .await?;

    let mut marks = ReferenceMarksResponse::default();
    for row in rows {
        let ranges = if row.in_footnote {
            &mut marks.footnote
        } else {
            &mut marks.body
        };
        push_sentence(ranges, row.number, row.referenced_by, row.refers_to);
    }
    Ok(marks)
}

/// Extend the last range when `number` follows it directly with the same
/// counts, else start one.
fn push_sentence(ranges: &mut Vec<[i32; 4]>, number: i32, referenced_by: i32, refers_to: i32) {
    match ranges.last_mut() {
        Some([_, last, by, to])
            if *last + 1 == number && *by == referenced_by && *to == refers_to =>
        {
            *last = number
        }
        _ => ranges.push([number, number, referenced_by, refers_to]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_consecutive_sentences_with_equal_counts() {
        let mut ranges = Vec::new();
        for (number, by, to) in [(3, 1, 0), (4, 1, 0), (5, 2, 0), (6, 0, 2), (9, 0, 2)] {
            push_sentence(&mut ranges, number, by, to);
        }
        assert_eq!(
            ranges,
            vec![[3, 4, 1, 0], [5, 5, 2, 0], [6, 6, 0, 2], [9, 9, 0, 2]]
        );
    }
}
