use sqlx::PgPool;
use std::collections::HashMap;
use uuid::Uuid;

use crate::modules::corpus::reading::facsimile::db as facsimile;
use crate::modules::corpus::reading::nodes::models::{
    ContentBlockResponse, FootnoteResponse, FootnoteSentenceResponse, MarginNoteResponse,
    MarginNoteSentenceResponse, NodeDetail, PageMarkerResponse, SentenceResponse,
};
use crate::system::error::AppError;

struct NodeRow {
    id: Uuid,
    source_ref: String,
    slug: String,
    label: String,
    depth: i16,
    sort_order: i32,
    source_node_id: Option<Uuid>,
}

/// For a heading-only container (no block but its heading), the slug of the
/// first node with text inside it: the page its URL duplicates. `None` for a
/// node with text of its own, or an unknown one.
pub async fn canonical_slug(
    pool: &PgPool,
    book_slug: &str,
    node_slug: &str,
) -> Result<Option<String>, AppError> {
    let slug = sqlx::query_scalar!(
        r#"SELECT first_text.slug
           FROM toc_nodes tn
           JOIN books b ON b.id = tn.book_id
           CROSS JOIN LATERAL (
               SELECT d.slug FROM toc_nodes d
               WHERE d.book_id = tn.book_id
                 AND d.path <@ tn.path
                 AND d.sort_order > tn.sort_order
                 AND EXISTS(SELECT 1 FROM content_blocks cb
                            WHERE cb.node_id = d.id AND cb.block_type <> 'heading')
               ORDER BY d.sort_order
               LIMIT 1
           ) first_text
           WHERE b.slug = $1 AND tn.slug = $2
             AND NOT EXISTS(SELECT 1 FROM content_blocks cb
                            WHERE cb.node_id = tn.id AND cb.block_type <> 'heading')"#,
        book_slug,
        node_slug,
    )
    .fetch_optional(pool)
    .await?;
    Ok(slug)
}

/// Opening plain text of a node's content, for SEO excerpts: the first
/// few non-empty content blocks in position order. Returns `None` for
/// a node that exists but has no content blocks, `NotFound` when the
/// book/node pair is unknown.
pub async fn get_node_opening_text(
    pool: &PgPool,
    book_slug: &str,
    node_slug: &str,
) -> Result<Option<Vec<String>>, AppError> {
    let node_exists = sqlx::query_scalar!(
        r#"SELECT EXISTS(
               SELECT 1 FROM toc_nodes tn
               JOIN books b ON b.id = tn.book_id
               WHERE b.slug = $1 AND tn.slug = $2
           ) AS "exists!""#,
        book_slug,
        node_slug,
    )
    .fetch_one(pool)
    .await?;
    if !node_exists {
        return Err(AppError::NotFound(format!(
            "Node not found: {book_slug}/{node_slug}"
        )));
    }

    // Headings echo the node label and separators carry no prose —
    // neither makes a useful search snippet.
    let texts = sqlx::query_scalar!(
        r#"SELECT cb.text
           FROM content_blocks cb
           JOIN toc_nodes tn ON tn.id = cb.node_id
           JOIN books b ON b.id = tn.book_id
           WHERE b.slug = $1 AND tn.slug = $2 AND cb.text <> ''
             AND cb.block_type NOT IN ('heading', 'separator')
           ORDER BY cb.position
           LIMIT 3"#,
        book_slug,
        node_slug,
    )
    .fetch_all(pool)
    .await?;

    Ok(if texts.is_empty() { None } else { Some(texts) })
}

struct BlockRow {
    id: Uuid,
    position: i16,
    block_type: String,
    paragraph_number: Option<i32>,
    figure_number: Option<i32>,
    html: String,
    original_html: Option<String>,
}

struct SentenceRow {
    id: Uuid,
    block_id: Uuid,
    position: i16,
    sentence_number: Option<i32>,
    segment: Option<i16>,
    text: String,
    html: String,
    original_text: Option<String>,
    original_html: Option<String>,
    source_sentence_start_id: Option<Uuid>,
    source_sentence_end_id: Option<Uuid>,
}

struct MarkerRow {
    sentence_id: Uuid,
    system_slug: String,
    system_label: String,
    cite_template: Option<String>,
    margin_prefix: Option<String>,
    ref_value: String,
    sort_order: i32,
    char_offset: Option<i32>,
    storage_key: Option<String>,
}

struct FootnoteRow {
    id: Uuid,
    number: i32,
    anchor_sentence_id: Uuid,
}

struct FootnoteSentenceRow {
    id: Uuid,
    footnote_id: Uuid,
    position: i16,
    sentence_number: Option<i32>,
    text: String,
    html: String,
    original_text: Option<String>,
    original_html: Option<String>,
}

struct MarginNoteRow {
    id: Uuid,
    number: i32,
    anchor_sentence_id: Uuid,
}

struct MarginNoteSentenceRow {
    id: Uuid,
    margin_note_id: Uuid,
    position: i16,
    sentence_number: Option<i32>,
    text: String,
    html: String,
    original_text: Option<String>,
    original_html: Option<String>,
}

/// Margin notes anchored to any of `sentence_ids`, grouped by anchor
/// sentence. Shared by the three node-content assembly paths (page window,
/// by-ids, single node) so the fetch + grouping cannot drift.
pub(crate) async fn margin_notes_by_anchor(
    pool: &PgPool,
    sentence_ids: &[Uuid],
    include_original: bool,
) -> Result<HashMap<Uuid, Vec<MarginNoteResponse>>, AppError> {
    if sentence_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let notes = sqlx::query_as!(
        MarginNoteRow,
        r#"SELECT id, number, anchor_sentence_id
           FROM margin_notes
           WHERE anchor_sentence_id = ANY($1)
           ORDER BY number"#,
        sentence_ids,
    )
    .fetch_all(pool)
    .await?;

    let note_ids: Vec<Uuid> = notes.iter().map(|n| n.id).collect();
    let note_sentences = if note_ids.is_empty() {
        vec![]
    } else {
        sqlx::query_as!(
            MarginNoteSentenceRow,
            r#"SELECT id, margin_note_id AS "margin_note_id!", position, sentence_number, text, html, original_text, original_html
               FROM sentences
               WHERE margin_note_id = ANY($1)
               ORDER BY margin_note_id, position"#,
            &note_ids,
        )
        .fetch_all(pool)
        .await?
    };

    let mut mn_sentence_map: HashMap<Uuid, Vec<MarginNoteSentenceResponse>> = HashMap::new();
    for ms in note_sentences {
        mn_sentence_map
            .entry(ms.margin_note_id)
            .or_default()
            .push(MarginNoteSentenceResponse {
                id: ms.id.to_string(),
                position: ms.position,
                sentence_number: ms.sentence_number,
                text: ms.text,
                html: ms.html,
                original_text: if include_original {
                    ms.original_text
                } else {
                    None
                },
                original_html: if include_original {
                    ms.original_html
                } else {
                    None
                },
            });
    }

    let mut map: HashMap<Uuid, Vec<MarginNoteResponse>> = HashMap::new();
    for n in notes {
        map.entry(n.anchor_sentence_id)
            .or_default()
            .push(MarginNoteResponse {
                id: n.id.to_string(),
                number: n.number,
                sentences: mn_sentence_map.remove(&n.id).unwrap_or_default(),
            });
    }
    Ok(map)
}

pub async fn get_node_content(
    pool: &PgPool,
    book_slug: &str,
    node_slug: &str,
    include_original: bool,
) -> Result<NodeDetail, AppError> {
    let node = sqlx::query_as!(
        NodeRow,
        r#"SELECT tn.id, tn.source_ref, tn.slug, tn.label, tn.depth, tn.sort_order, tn.source_node_id
           FROM toc_nodes tn
           JOIN books b ON b.id = tn.book_id
           WHERE b.slug = $1 AND tn.slug = $2"#,
        book_slug,
        node_slug,
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound(format!("Node not found: {node_slug}")))?;

    let blocks = sqlx::query_as!(
        BlockRow,
        r#"SELECT id, position, block_type::TEXT AS "block_type!", paragraph_number, figure_number, html, original_html
           FROM content_blocks
           WHERE node_id = $1
           ORDER BY position"#,
        node.id,
    )
    .fetch_all(pool)
    .await?;

    let sentences = sqlx::query_as!(
        SentenceRow,
        r#"SELECT id, block_id AS "block_id!", position, sentence_number, segment, text, html, original_text, original_html,
                  source_sentence_start_id, source_sentence_end_id
           FROM sentences
           WHERE node_id = $1 AND block_id IS NOT NULL
           ORDER BY block_id, position"#,
        node.id,
    )
    .fetch_all(pool)
    .await?;

    let markers = sqlx::query_as!(
        MarkerRow,
        r#"SELECT pm.sentence_id, rs.slug AS system_slug, rs.label AS system_label, rs.cite_template, rs.margin_prefix, pm.ref_value, pm.sort_order, pm.char_offset,
                  fp.storage_key AS "storage_key?"
           FROM page_markers pm
           JOIN reference_systems rs ON rs.id = pm.system_id
           JOIN sentences s ON s.id = pm.sentence_id
           LEFT JOIN facsimile_pages fp
               ON fp.reference_system_id = pm.system_id
               AND fp.ref_value = pm.ref_value
           WHERE s.node_id = $1
           ORDER BY pm.sort_order"#,
        node.id,
    )
    .fetch_all(pool)
    .await?;

    // Fetch footnotes + margin notes anchored to sentences in this node
    let anchor_sentence_ids: Vec<Uuid> = sentences.iter().map(|s| s.id).collect();
    let mut margin_note_map =
        margin_notes_by_anchor(pool, &anchor_sentence_ids, include_original).await?;

    let footnotes = if anchor_sentence_ids.is_empty() {
        vec![]
    } else {
        sqlx::query_as!(
            FootnoteRow,
            r#"SELECT id, number, anchor_sentence_id
               FROM footnotes
               WHERE anchor_sentence_id = ANY($1)
               ORDER BY number"#,
            &anchor_sentence_ids,
        )
        .fetch_all(pool)
        .await?
    };

    let footnote_ids: Vec<Uuid> = footnotes.iter().map(|f| f.id).collect();

    let footnote_sentences = if footnote_ids.is_empty() {
        vec![]
    } else {
        sqlx::query_as!(
            FootnoteSentenceRow,
            r#"SELECT id, footnote_id AS "footnote_id!", position, sentence_number, text, html, original_text, original_html
               FROM sentences
               WHERE footnote_id = ANY($1)
               ORDER BY footnote_id, position"#,
            &footnote_ids,
        )
        .fetch_all(pool)
        .await?
    };

    // Group footnote sentences by footnote_id
    let mut fn_sentence_map: std::collections::HashMap<Uuid, Vec<FootnoteSentenceResponse>> =
        std::collections::HashMap::new();
    for fs in footnote_sentences {
        fn_sentence_map
            .entry(fs.footnote_id)
            .or_default()
            .push(FootnoteSentenceResponse {
                id: fs.id.to_string(),
                position: fs.position,
                sentence_number: fs.sentence_number,
                text: fs.text,
                html: fs.html,
                original_text: if include_original {
                    fs.original_text
                } else {
                    None
                },
                original_html: if include_original {
                    fs.original_html
                } else {
                    None
                },
            });
    }

    // Group footnotes by anchor_sentence_id
    let mut footnote_map: std::collections::HashMap<Uuid, Vec<FootnoteResponse>> =
        std::collections::HashMap::new();
    for f in footnotes {
        footnote_map
            .entry(f.anchor_sentence_id)
            .or_default()
            .push(FootnoteResponse {
                id: f.id.to_string(),
                number: f.number,
                sentences: fn_sentence_map.remove(&f.id).unwrap_or_default(),
            });
    }

    // Group markers by sentence_id
    let mut marker_map: std::collections::HashMap<Uuid, Vec<PageMarkerResponse>> =
        std::collections::HashMap::new();
    for m in markers {
        marker_map
            .entry(m.sentence_id)
            .or_default()
            .push(PageMarkerResponse {
                system_slug: m.system_slug,
                system_label: m.system_label,
                cite_template: m.cite_template,
                margin_prefix: m.margin_prefix,
                ref_value: m.ref_value,
                sort_order: m.sort_order,
                char_offset: m.char_offset,
                image_url: m.storage_key.as_deref().and_then(facsimile::resolve_url),
            });
    }

    // Group sentences by block_id
    let mut sentence_map: std::collections::HashMap<Uuid, Vec<SentenceResponse>> =
        std::collections::HashMap::new();
    for s in sentences {
        sentence_map
            .entry(s.block_id)
            .or_default()
            .push(SentenceResponse {
                id: s.id.to_string(),
                position: s.position,
                sentence_number: s.sentence_number,
                figure_number: None,
                segment: s.segment,
                text: s.text,
                html: s.html,
                original_text: if include_original {
                    s.original_text
                } else {
                    None
                },
                original_html: if include_original {
                    s.original_html
                } else {
                    None
                },
                source_sentence_start_id: s.source_sentence_start_id.map(|id| id.to_string()),
                source_sentence_end_id: s.source_sentence_end_id.map(|id| id.to_string()),
                page_markers: marker_map.remove(&s.id).unwrap_or_default(),
                footnotes: footnote_map.remove(&s.id).unwrap_or_default(),
                margin_notes: margin_note_map.remove(&s.id).unwrap_or_default(),
            });
    }

    let blocks = blocks
        .into_iter()
        .map(|b| {
            let mut sentences = sentence_map.remove(&b.id).unwrap_or_default();
            // A figure carries its number on the block; copy it onto the
            // anchor sentence so the reader can key selection as `fig{N}`.
            if let Some(fig) = b.figure_number {
                for s in &mut sentences {
                    s.figure_number = Some(fig);
                }
            }
            ContentBlockResponse {
                id: b.id.to_string(),
                position: b.position,
                block_type: b.block_type,
                paragraph_number: b.paragraph_number,
                figure_number: b.figure_number,
                html: b.html,
                original_html: if include_original {
                    b.original_html
                } else {
                    None
                },
                sentences,
            }
        })
        .collect();

    Ok(NodeDetail {
        id: node.id.to_string(),
        source_ref: node.source_ref,
        slug: node.slug,
        label: node.label,
        depth: node.depth,
        sort_order: node.sort_order,
        source_node_id: node.source_node_id.map(|id| id.to_string()),
        blocks,
    })
}
