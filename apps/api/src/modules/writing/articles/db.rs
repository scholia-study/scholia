use regex::Regex;
use sqlx::PgPool;
use std::collections::HashMap;
use uuid::Uuid;

use crate::modules::writing::articles::models::{
    ArticleDetailResponse, ArticleLimitsResponse, ArticleQuotingResponse, ArticleResponse,
    ArticleStatus, BatchSentenceResponseItem, CitationPart, EditorialLabelResponse, SentenceData,
    SourceContext, TopicAdminResponse, TopicResponse,
};
use crate::system::auth::permissions::{Permission, resolve_permissions};
use crate::system::error::{AppError, SqlxResultExt};
use crate::system::validation::{
    MAX_ARTICLE_DESCRIPTION, MAX_ARTICLE_MARKDOWN, MAX_ARTICLE_TITLE, check_max_len,
};

// Free tier defaults (applied when user lacks elevated permissions).
const FREE_ARTICLES_ACTIVE: i32 = 5;
const FREE_ARTICLES_ARCHIVE: i32 = 10;
// Paid / staff tier (granted by ArticlesLimit1000 / ArticlesArchiveLimit1000).
const PAID_ARTICLES_ACTIVE: i32 = 1000;
const PAID_ARTICLES_ARCHIVE: i32 = 1000;

/// Reject any input containing emoji or other extended pictographs.
/// Articles are meant for serious study; emoji are out of scope.
fn reject_emoji(field: &str, value: &str) -> Result<(), AppError> {
    static EMOJI_RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re =
        EMOJI_RE.get_or_init(|| Regex::new(r"\p{Extended_Pictographic}").expect("emoji regex"));
    if re.is_match(value) {
        return Err(AppError::BadRequest(format!(
            "Emoji and pictographic characters are not allowed in the article {field}."
        )));
    }
    Ok(())
}

struct ArticleRow {
    id: Uuid,
    title: String,
    slug: String,
    description: Option<String>,
    markdown: String,
    html: String,
    status: ArticleStatus,
    author_user_id: Uuid,
    author_display_name: String,
    author_handle: Option<String>,
    quoting_disabled: bool,
    blog_post: bool,
    published_at: Option<time::OffsetDateTime>,
    created_at: time::OffsetDateTime,
    updated_at: time::OffsetDateTime,
}

struct ArticleSummaryRow {
    id: Uuid,
    title: String,
    slug: String,
    description: Option<String>,
    status: ArticleStatus,
    author_user_id: Uuid,
    author_display_name: String,
    author_handle: Option<String>,
    published_at: Option<time::OffsetDateTime>,
    created_at: time::OffsetDateTime,
    updated_at: time::OffsetDateTime,
}

struct TopicRow {
    id: Uuid,
    name: String,
    slug: String,
}

struct ArticleTopicRow {
    article_id: Uuid,
    topic_id: Uuid,
    topic_name: String,
    topic_slug: String,
}

struct CountRow {
    active: Option<i64>,
    archived: Option<i64>,
}

pub(in crate::modules::writing) fn fmt_time(t: time::OffsetDateTime) -> String {
    t.format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_default()
}

/// Base slugs that would shadow static frontend routes under
/// `/articles/…` (the review page lives at `/articles/review/<id>`,
/// series pages under `/articles/series/…`).
/// Articles with these titles go straight to the suffixed form.
const RESERVED_SLUGS: &[&str] = &["review", "reviews", "by-id", "series"];

fn generate_slug(title: &str) -> String {
    let slug = slug::slugify(title);
    if RESERVED_SLUGS.contains(&slug.as_str()) {
        let suffix: u32 = rand::random::<u32>() % 999999;
        return format!("{slug}-{suffix:06}");
    }
    slug
}

/// Convenience for the single-author case. List endpoints batch via
/// `db::users::list_public_roles_for` directly; this just wraps that
/// call for one user.
async fn author_public_roles(pool: &PgPool, user_id: Uuid) -> Vec<String> {
    crate::modules::identity::list_public_roles_for(pool, &[user_id])
        .await
        .ok()
        .and_then(|m| m.get(&user_id).cloned())
        .unwrap_or_default()
}

/// Batch-hydrate summary rows (topics, labels, author roles) into
/// responses, preserving row order.
async fn hydrate_article_summaries(
    pool: &PgPool,
    rows: Vec<ArticleSummaryRow>,
) -> Result<Vec<ArticleResponse>, AppError> {
    let article_ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let topics_map = load_articles_topics(pool, &article_ids).await?;
    let labels_map =
        crate::modules::writing::articles::editorial_labels::list_for_articles(pool, &article_ids)
            .await?;
    let author_ids: Vec<Uuid> = rows.iter().map(|r| r.author_user_id).collect();
    let roles_map = crate::modules::identity::list_public_roles_for(pool, &author_ids)
        .await
        .unwrap_or_default();

    Ok(rows
        .into_iter()
        .map(|r| {
            let id = r.id;
            let author_id = r.author_user_id;
            article_response(
                r,
                topics_map.get(&id).cloned().unwrap_or_default(),
                labels_map.get(&id).cloned().unwrap_or_default(),
                roles_map.get(&author_id).cloned().unwrap_or_default(),
            )
        })
        .collect())
}

fn article_response(
    r: ArticleSummaryRow,
    topics: Vec<TopicResponse>,
    labels: Vec<EditorialLabelResponse>,
    public_roles: Vec<String>,
) -> ArticleResponse {
    ArticleResponse {
        id: r.id.to_string(),
        title: r.title,
        slug: r.slug,
        description: r.description,
        status: r.status,
        author_user_id: r.author_user_id.to_string(),
        author_display_name: r.author_display_name,
        author_handle: r.author_handle,
        author_public_roles: public_roles,
        topics,
        labels,
        pending_review_request_id: None,
        published_at: r.published_at.map(fmt_time),
        created_at: fmt_time(r.created_at),
        updated_at: fmt_time(r.updated_at),
    }
}

fn article_detail_response(
    r: ArticleRow,
    topics: Vec<TopicResponse>,
    labels: Vec<EditorialLabelResponse>,
    public_roles: Vec<String>,
) -> ArticleDetailResponse {
    ArticleDetailResponse {
        id: r.id.to_string(),
        title: r.title,
        slug: r.slug,
        description: r.description,
        markdown: r.markdown,
        html: r.html,
        status: r.status,
        author_user_id: r.author_user_id.to_string(),
        author_display_name: r.author_display_name,
        author_handle: r.author_handle,
        author_public_roles: public_roles,
        topics,
        labels,
        revoked_labels: Vec::new(),
        pending_review_request_id: None,
        latest_review_request_id: None,
        series: Vec::new(),
        quoting_disabled: r.quoting_disabled,
        blog_post: r.blog_post,
        published_at: r.published_at.map(fmt_time),
        created_at: fmt_time(r.created_at),
        updated_at: fmt_time(r.updated_at),
    }
}

/// A book quotation embed as the bibliography sees it.
#[derive(Debug, PartialEq)]
struct QuotationRef {
    book_slug: String,
    node_slug: Option<String>,
    layers: QuotedLayers,
}

/// Which layers of a translated book a quotation embed displays — the
/// directive's `mode`. `book` always names the translation, so its own
/// source is the translation and `translation_of_id` the original.
#[derive(Debug, Clone, Copy, PartialEq)]
enum QuotedLayers {
    Translation,
    Source,
    Both,
}

impl QuotedLayers {
    /// A missing or unknown mode renders as the translation in the
    /// editor, so it cites as one too.
    fn from_mode(mode: Option<&str>) -> Self {
        match mode {
            Some("source") => Self::Source,
            Some("source+translation") => Self::Both,
            _ => Self::Translation,
        }
    }

    /// The sources a quotation in this mode cites. A book with no
    /// original can only have been quoted as itself.
    fn cited_sources(self, book_source: Uuid, original: Option<Uuid>) -> Vec<Uuid> {
        match (self, original) {
            (Self::Source, Some(original)) => vec![original],
            (Self::Both, Some(original)) => vec![original, book_source],
            _ => vec![book_source],
        }
    }
}

/// Resolve each quoted passage to its enclosing sub-work source — the
/// deepest toc_node ancestor whose 'chapter' source carries its own
/// periodical imprint (essay collections, e.g. a Peirce paper). Same
/// ltree ancestor walk as `corpus::core::resolve_effective_source`, but
/// gated on the imprint: imprint-less chapter anchors (the per-Bible-book
/// sources) don't qualify, so Bible quotations keep citing the whole
/// translation. Unresolved quotations fall back to the book's
/// bibliographic source below.
/// Keyed by index into `refs`; a ref whose book is missing has no entry.
async fn resolve_cited_sources(pool: &PgPool, refs: &[QuotationRef]) -> HashMap<usize, Vec<Uuid>> {
    let mut cited_by_ref: HashMap<usize, Vec<Uuid>> = HashMap::new();
    let noded: Vec<(usize, &str, &str)> = refs
        .iter()
        .enumerate()
        .filter_map(|(i, r)| r.node_slug.as_deref().map(|n| (i, r.book_slug.as_str(), n)))
        .collect();
    if !noded.is_empty() {
        let book_slugs: Vec<&str> = noded.iter().map(|(_, b, _)| *b).collect();
        let node_slugs: Vec<&str> = noded.iter().map(|(_, _, n)| *n).collect();
        let rows: Vec<(i64, Uuid)> = sqlx::query_as(
            "SELECT DISTINCT ON (p.ord) p.ord, s.id
             FROM UNNEST($1::text[], $2::text[])
                 WITH ORDINALITY AS p(book_slug, node_slug, ord)
             JOIN books b ON b.slug = p.book_slug
             JOIN toc_nodes target ON target.book_id = b.id AND target.slug = p.node_slug
             JOIN toc_nodes anc ON anc.book_id = b.id AND anc.path @> target.path
             JOIN sources s ON s.id = anc.source_id
             WHERE s.source_type = 'chapter' AND s.journal_name IS NOT NULL
             ORDER BY p.ord, anc.depth DESC",
        )
        .bind(&book_slugs)
        .bind(&node_slugs)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
        for (ord, source_id) in rows {
            let pair_idx = noded[(ord - 1) as usize].0;
            cited_by_ref.insert(pair_idx, vec![source_id]);
        }
    }

    let fallback: Vec<(usize, &QuotationRef)> = refs
        .iter()
        .enumerate()
        .filter(|(i, _)| !cited_by_ref.contains_key(i))
        .collect();
    if !fallback.is_empty() {
        let book_slugs: Vec<&str> = fallback.iter().map(|(_, r)| r.book_slug.as_str()).collect();
        let rows: Vec<(String, Uuid, Option<Uuid>)> = sqlx::query_as(
            "SELECT b.slug, s.id, s.translation_of_id
             FROM books b
             JOIN sources s ON s.id = b.source_id
             WHERE b.slug = ANY($1)",
        )
        .bind(&book_slugs)
        .fetch_all(pool)
        .await
        .unwrap_or_default();
        let sources_by_slug: HashMap<String, (Uuid, Option<Uuid>)> = rows
            .into_iter()
            .map(|(slug, id, original)| (slug, (id, original)))
            .collect();

        for (i, r) in fallback {
            let Some(&(source_id, translation_of_id)) = sources_by_slug.get(&r.book_slug) else {
                continue;
            };
            cited_by_ref.insert(i, r.layers.cited_sources(source_id, translation_of_id));
        }
    }

    cited_by_ref
}

/// The Chicago author-date text ("Kant [1787] 2026") a quotation of this
/// passage cites in translation mode and in source mode, resolved exactly
/// as the article bibliography resolves its sources.
async fn passage_author_dates(
    pool: &PgPool,
    book_slug: &str,
    node_slug: &str,
) -> (Option<String>, Option<String>) {
    let refs: Vec<QuotationRef> = [QuotedLayers::Translation, QuotedLayers::Source]
        .into_iter()
        .map(|layers| QuotationRef {
            book_slug: book_slug.to_string(),
            node_slug: Some(node_slug.to_string()),
            layers,
        })
        .collect();
    let cited = resolve_cited_sources(pool, &refs).await;
    let ids: Vec<Uuid> = cited.values().flatten().copied().collect();
    if ids.is_empty() {
        return (None, None);
    }
    let source_data = fetch_citation_data(pool, &ids).await;
    let author_date = |i: usize| {
        cited.get(&i).map(|ids| {
            let entries: Vec<(String, String)> = ids
                .iter()
                .map(|id| (id.to_string(), String::new()))
                .collect();
            author_date_citation(&entries, &source_data)
        })
    };
    (author_date(0), author_date(1))
}

/// Encodes a quotation directive's attrs as `data-quotation-*`
/// attributes and records its bibliography ref. Shared by the block
/// `::quotation` and inline `:quote` embeds.
fn quotation_data_attrs(attrs_str: &str, quotation_refs: &mut Vec<QuotationRef>) -> String {
    // Extract book + node slugs and the display mode for the
    // bibliography. The node lets essay collections resolve the
    // quotation to the exact sub-work cited; the mode decides whether
    // the translation, the original, or both were quoted.
    let book_re = Regex::new(r#"book="([^"]*)""#).expect("Invalid book regex");
    let node_re = Regex::new(r#"node="([^"]*)""#).expect("Invalid node regex");
    let mode_re = Regex::new(r#"mode="([^"]*)""#).expect("Invalid mode regex");
    if let Some(book_cap) = book_re.captures(attrs_str) {
        let quotation_ref = QuotationRef {
            book_slug: book_cap[1].to_string(),
            node_slug: node_re.captures(attrs_str).map(|c| c[1].to_string()),
            layers: QuotedLayers::from_mode(
                mode_re
                    .captures(attrs_str)
                    .and_then(|c| c.get(1))
                    .map(|m| m.as_str()),
            ),
        };
        if !quotation_refs.contains(&quotation_ref) {
            quotation_refs.push(quotation_ref);
        }
    }

    let attr_re = Regex::new(r#"(\w+)="([^"]*)""#).expect("Invalid attr regex");
    let mut data_attrs = String::new();
    for attr_cap in attr_re.captures_iter(attrs_str) {
        let key = &attr_cap[1];
        let val = &attr_cap[2];
        data_attrs.push_str(&format!(r#" data-quotation-{key}="{val}""#));
    }

    let num_re = Regex::new(r#"(\w+)=(\d+)"#).expect("Invalid num regex");
    for num_cap in num_re.captures_iter(attrs_str) {
        let key = &num_cap[1];
        let val = &num_cap[2];
        if !data_attrs.contains(&format!("data-quotation-{key}=")) {
            data_attrs.push_str(&format!(r#" data-quotation-{key}="{val}""#));
        }
    }
    data_attrs
}

/// Render article markdown to HTML, converting quotation directives to placeholder divs.
///
/// `frontend_url` is the public base URL of the site (e.g.
/// "https://scholia.app"); used to build retrieval URLs for user-article
/// bibliography entries.
pub async fn render_article_markdown(pool: &PgPool, frontend_url: &str, markdown: &str) -> String {
    // Pre-process: extract ::quotation{...} directives and replace with
    // placeholders. The pattern is shared with the passage-reference
    // index so the two can't drift on what counts as a quotation embed.
    let directive_re =
        crate::modules::writing::article_passage_references::db::quotation_directive_regex();

    let mut placeholder_map: Vec<String> = Vec::new();
    let mut quotation_refs: Vec<QuotationRef> = Vec::new();
    let processed = directive_re.replace_all(markdown, |caps: &regex::Captures| {
        let idx = placeholder_map.len();
        placeholder_map.push(quotation_data_attrs(&caps[1], &mut quotation_refs));
        format!("\n<!--QUOTATION_PLACEHOLDER_{idx}-->\n")
    });

    // Private-use delimiters rather than an HTML comment: a comment
    // opening a line starts a CommonMark HTML block, which would emit a
    // paragraph that begins with an inline quote as raw, unparsed text.
    let mut inline_placeholder_map: Vec<String> = Vec::new();
    let processed =
        crate::modules::writing::article_passage_references::db::inline_quotation_directive_regex()
            .replace_all(&processed, |caps: &regex::Captures| {
                let idx = inline_placeholder_map.len();
                inline_placeholder_map.push(quotation_data_attrs(&caps[1], &mut quotation_refs));
                format!("\u{E000}INLINE_QUOTATION_{idx}\u{E001}")
            });

    // Pre-process: extract ::article-quotation{...} directives.
    // mdast-util-directive serializes `id="xxx"` as the shorthand `#xxx`,
    // so accept both forms.
    let article_q_re =
        Regex::new(r#"::article-quotation\{([^}]+)\}"#).expect("Invalid article-quotation regex");
    let id_shorthand_re = Regex::new(r#"#([^\s}]+)"#).expect("Invalid id shorthand regex");
    let id_attr_re = Regex::new(r#"id="([^"]+)""#).expect("Invalid id attr regex");
    let mut article_q_placeholder_map: Vec<String> = Vec::new();
    let mut article_quotation_ids: Vec<Uuid> = Vec::new();
    let processed = article_q_re.replace_all(&processed, |caps: &regex::Captures| {
        let attrs_str = &caps[1];
        let idx = article_q_placeholder_map.len();

        let attr_re = Regex::new(r#"(\w+)="([^"]*)""#).expect("Invalid attr regex");
        let mut data_attrs = String::new();
        for attr_cap in attr_re.captures_iter(attrs_str) {
            let key = &attr_cap[1];
            let val = &attr_cap[2];
            data_attrs.push_str(&format!(r#" data-article-quotation-{key}="{val}""#));
        }
        if !data_attrs.contains("data-article-quotation-id=")
            && let Some(id_cap) = id_shorthand_re.captures(attrs_str)
        {
            let val = &id_cap[1];
            data_attrs.push_str(&format!(r#" data-article-quotation-id="{val}""#));
        }

        // Collect the quotation id for the bibliography. Accept both the
        // `#xxx` shorthand and the `id="xxx"` long form.
        let id_str = id_attr_re
            .captures(attrs_str)
            .map(|c| c[1].to_string())
            .or_else(|| {
                id_shorthand_re
                    .captures(attrs_str)
                    .map(|c| c[1].to_string())
            });

        if let Some(s) = id_str
            && let Ok(uuid) = Uuid::parse_str(&s)
            && !article_quotation_ids.contains(&uuid)
        {
            article_quotation_ids.push(uuid);
        }

        article_q_placeholder_map.push(data_attrs);
        format!("\n<!--ARTICLE_QUOTATION_PLACEHOLDER_{idx}-->\n")
    });

    // Pre-process: extract :cite{sources="..."} directives
    let cite_re =
        Regex::new(r#":cite\{[^}]*?sources="([^"]+)"[^}]*?\}"#).expect("Invalid cite regex");

    // Collect all citation entries: Vec<(placeholder_index, Vec<(source_id, pages)>)>
    let mut citation_map: Vec<Vec<(String, String)>> = Vec::new();
    let mut all_source_ids: Vec<Uuid> = Vec::new();

    let processed = cite_re.replace_all(&processed, |caps: &regex::Captures| {
        let sources_str = &caps[1];
        let idx = citation_map.len();
        let mut entries = Vec::new();

        for entry in sources_str.split(',') {
            let parts: Vec<&str> = entry.splitn(2, ':').collect();
            let source_id = parts[0].trim().to_string();
            let pages = parts.get(1).unwrap_or(&"").trim().to_string();
            if let Ok(uuid) = Uuid::parse_str(&source_id) {
                all_source_ids.push(uuid);
            }
            entries.push((source_id, pages));
        }

        citation_map.push(entries);
        format!("<!--CITATION_PLACEHOLDER_{idx}-->")
    });

    // Pre-process: extract ::figure{...} directives. A directive whose src
    // is not an uploaded article image under /media/ is dropped outright —
    // the directive is the only sanctioned image path.
    let figure_re = Regex::new(r#"::figure\{([^}]*)\}"#).expect("Invalid figure regex");
    let mut figure_placeholder_map: Vec<String> = Vec::new();
    let processed =
        figure_re.replace_all(
            &processed,
            |caps: &regex::Captures| match figure_directive_data_attrs(&caps[1]) {
                Some(data_attrs) => {
                    let idx = figure_placeholder_map.len();
                    figure_placeholder_map.push(data_attrs);
                    format!("\n<!--FIGURE_PLACEHOLDER_{idx}-->\n")
                }
                None => String::new(),
            },
        );

    let cited_by_ref = resolve_cited_sources(pool, &quotation_refs).await;
    for i in 0..quotation_refs.len() {
        for &id in cited_by_ref.get(&i).into_iter().flatten() {
            if !all_source_ids.contains(&id) {
                all_source_ids.push(id);
            }
        }
    }

    // Batch fetch source + person data for all citations and quotations
    let source_data = if !all_source_ids.is_empty() {
        fetch_citation_data(pool, &all_source_ids).await
    } else {
        HashMap::new()
    };

    // Batch fetch article-quotation snapshot data (for user-article bib entries)
    let article_quotation_data = if !article_quotation_ids.is_empty() {
        fetch_article_quotation_citation_data(pool, &article_quotation_ids).await
    } else {
        HashMap::new()
    };

    // Run pulldown-cmark on the cleaned markdown
    let parser = pulldown_cmark::Parser::new(&processed);
    let mut html_output = String::new();
    pulldown_cmark::html::push_html(&mut html_output, parser);

    // Post-process: replace quotation placeholder comments with actual divs
    for (idx, data_attrs) in placeholder_map.iter().enumerate() {
        let placeholder = format!("<!--QUOTATION_PLACEHOLDER_{idx}-->");
        let replacement = format!(r#"<div class="quotation-embed"{data_attrs}></div>"#);
        html_output = html_output.replace(&placeholder, &replacement);
    }

    for (idx, data_attrs) in inline_placeholder_map.iter().enumerate() {
        let placeholder = format!("\u{E000}INLINE_QUOTATION_{idx}\u{E001}");
        let replacement = format!(r#"<span class="quotation-inline"{data_attrs}></span>"#);
        html_output = html_output.replace(&placeholder, &replacement);
    }

    // Post-process: replace article quotation placeholder comments with actual divs
    for (idx, data_attrs) in article_q_placeholder_map.iter().enumerate() {
        let placeholder = format!("<!--ARTICLE_QUOTATION_PLACEHOLDER_{idx}-->");
        let replacement = format!(r#"<div class="article-quotation-embed"{data_attrs}></div>"#);
        html_output = html_output.replace(&placeholder, &replacement);
    }

    // Post-process: replace figure placeholder comments with actual divs
    for (idx, data_attrs) in figure_placeholder_map.iter().enumerate() {
        let placeholder = format!("<!--FIGURE_PLACEHOLDER_{idx}-->");
        let replacement = format!(r#"<div class="figure-embed"{data_attrs}></div>"#);
        html_output = html_output.replace(&placeholder, &replacement);
    }

    // Post-process: replace citation placeholders with inline spans
    // Seed bibliography with all collected source IDs (quotations + citations)
    let mut bibliography_sources: Vec<Uuid> = all_source_ids
        .iter()
        .copied()
        .collect::<std::collections::HashSet<_>>()
        .into_iter()
        .collect();
    for (idx, entries) in citation_map.iter().enumerate() {
        let placeholder = format!("<!--CITATION_PLACEHOLDER_{idx}-->");
        let inline_text = format_inline_citation(entries, &source_data);
        let replacement = format!(r#"<span class="citation">{inline_text}</span>"#);
        html_output = html_output.replace(&placeholder, &replacement);

        // Track unique sources for bibliography
        for (id_str, _) in entries {
            if let Ok(uuid) = Uuid::parse_str(id_str)
                && !bibliography_sources.contains(&uuid)
            {
                bibliography_sources.push(uuid);
            }
        }
    }

    // Build the unified bibliography list. Two heterogeneous entry types —
    // book/source citations and user-article snapshot citations — are
    // collected as a tagged enum so each can be formatted in its own style.
    //
    // Sources with neither authors nor a publication year are bibliographic
    // *roots* — abstract groupings like the canonical "The Bible" that the
    // import structure uses to link translations together. They aren't
    // independently citable and shouldn't appear as standalone bibliography
    // entries. The editor coerces embeds of root-backed translations to
    // translation mode, but a hand-written `mode="source"` could still
    // reach one, so they are filtered here.
    let mut bib_entries: Vec<BibEntry> = Vec::new();
    for id in &bibliography_sources {
        if let Some(data) = source_data.get(id) {
            if data.authors.is_empty() && data.publication_year.is_none() {
                continue;
            }
            bib_entries.push(BibEntry::Source(data.clone()));
        }
    }
    for id in &article_quotation_ids {
        if let Some(data) = article_quotation_data.get(id) {
            bib_entries.push(BibEntry::Article(data.clone()));
        }
    }

    if !bib_entries.is_empty() {
        html_output.push_str("\n<section class=\"bibliography\">\n<h2>Bibliography</h2>\n<ul>\n");
        let mut rendered: Vec<(String, String)> = bib_entries
            .iter()
            .map(|e| (e.sort_key(), e.render(frontend_url)))
            .collect();
        rendered.sort_by(|a, b| a.0.cmp(&b.0));
        for (_key, entry) in rendered {
            html_output.push_str(&format!("<li>{entry}</li>\n"));
        }
        html_output.push_str("</ul>\n</section>\n");
    }

    // Final chokepoint: strip any raw HTML the author embedded in their
    // markdown (pulldown-cmark passes it through verbatim) while preserving
    // the embed/citation/bibliography markup built above. The frontend
    // renders this with a non-sanitizing parser, so it must be safe here.
    crate::system::sanitize::clean_article_html(&html_output)
}

/// Whether `src` is exactly an uploaded article-image key under `/media/`
/// (the form the upload endpoint mints). Shared by the figure directive
/// renderer and figure-quotation validation.
pub fn is_uploaded_figure_src(src: &str) -> bool {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^/media/articles/[A-Za-z0-9-]+/[a-f0-9]{16}\.webp$")
            .expect("Invalid figure src regex")
    })
    .is_match(src)
}

/// Turn a `::figure{…}` attribute string into the `data-figure-*` attribute
/// list for the embed div. Returns `None` — drop the directive — unless `src`
/// is exactly an uploaded article image key under `/media/`. Only the known
/// attribute keys are carried through; values can't escape their attribute
/// because the directive regexes capture within `"…"`.
fn figure_directive_data_attrs(attrs_str: &str) -> Option<String> {
    let src_attr_re = Regex::new(r#"src="([^"]*)""#).expect("Invalid src attr regex");
    let src = src_attr_re.captures(attrs_str)?;
    if !is_uploaded_figure_src(&src[1]) {
        return None;
    }

    const KEYS: [&str; 5] = ["src", "alt", "caption", "width", "height"];
    let attr_re = Regex::new(r#"(\w+)="([^"]*)""#).expect("Invalid attr regex");
    let num_re = Regex::new(r#"(\w+)=(\d+)"#).expect("Invalid num regex");

    let mut data_attrs = String::new();
    for cap in attr_re.captures_iter(attrs_str) {
        let key = &cap[1];
        let val = &cap[2];
        if KEYS.contains(&key) {
            data_attrs.push_str(&format!(r#" data-figure-{key}="{val}""#));
        }
    }
    // mdast-util-directive may serialize numeric attributes unquoted.
    for cap in num_re.captures_iter(attrs_str) {
        let key = &cap[1];
        let val = &cap[2];
        if KEYS.contains(&key) && !data_attrs.contains(&format!("data-figure-{key}=")) {
            data_attrs.push_str(&format!(r#" data-figure-{key}="{val}""#));
        }
    }
    Some(data_attrs)
}

#[derive(Clone)]
struct CitationSourceData {
    title: String,
    publication_year: Option<i16>,
    original_year: Option<i16>,
    /// `original_year` is an estimate, not an imprint date — ancient works
    /// are dated by scholarly consensus. Renders Chicago's "ca." prefix.
    original_year_circa: bool,
    publisher: Option<String>,
    publication_place: Option<String>,
    edition: Option<String>,
    /// Set on periodical sub-works (essay-collection chapters): the entry
    /// renders in Chicago's journal-article form instead of the book form.
    journal_name: Option<String>,
    volume: Option<String>,
    /// The persons occupying Chicago's author slot, sorted by position:
    /// the authors, or (per Chicago's author-less rule) the editors, then
    /// the translators. Empty only when the source has none of the three.
    authors: Vec<String>,
    author_sort_names: Vec<String>,
    /// Bibliography-only role marker when non-authors fill the slot:
    /// "ed." / "eds." / "trans.". Text citations never carry it.
    author_slot_suffix: Option<String>,
}

/// Render an `original_year` for a citation. Negative values are BCE —
/// the column stays a sortable integer so library ordering works, and the
/// era is applied only at the point of display. An estimated date takes
/// Chicago's "ca." prefix.
///
/// Positive years render bare, as they always have (`1787`), so no era is
/// asserted for works whose imprint year speaks for itself. A first-century
/// CE text would therefore print ambiguously; nothing in the corpus has one.
fn format_original_year(year: i16, circa: bool) -> String {
    // `unsigned_abs` rather than `abs`: i16::MIN has no positive counterpart.
    let dated = if year < 0 {
        format!("{} BCE", year.unsigned_abs())
    } else {
        year.to_string()
    };
    if circa { format!("ca. {dated}") } else { dated }
}

impl CitationSourceData {
    /// True when the source is a reprint in the Chicago sense: the edition
    /// presented (`original_year`) predates the printing consulted
    /// (`publication_year`) — e.g. the 1787 Kritik read in the 1911
    /// Akademie-Ausgabe. Equal or missing years use the plain form.
    fn is_reprint(&self) -> bool {
        matches!(
            (self.original_year, self.publication_year),
            (Some(o), Some(p)) if o != p
        )
    }
}

/// Snapshot of a user article, used to build a bibliography entry.
/// All fields are read from the `article_quotations` snapshot row except
/// `article_id`, which determines whether we render a retrieval URL.
#[derive(Clone)]
struct ArticleCitationData {
    article_id: Option<Uuid>,
    article_title: String,
    author_display_name: String,
    author_sort_name: Option<String>,
    publication_year: Option<i32>,
}

/// A single bibliography entry. Books and citations from `sources` flow
/// through `Source`; quotations from user-generated articles flow through
/// `Article`.
enum BibEntry {
    Source(CitationSourceData),
    Article(ArticleCitationData),
}

impl BibEntry {
    fn sort_key(&self) -> String {
        match self {
            BibEntry::Source(d) => d
                .author_sort_names
                .first()
                .cloned()
                .unwrap_or_else(|| "Unknown".to_string()),
            BibEntry::Article(d) => d
                .author_sort_name
                .clone()
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| last_name(&d.author_display_name)),
        }
    }

    fn render(&self, frontend_url: &str) -> String {
        match self {
            BibEntry::Source(d) => format_bibliography_entry(d),
            BibEntry::Article(d) => format_article_bibliography_entry(d, frontend_url),
        }
    }
}

async fn fetch_citation_data(
    pool: &PgPool,
    source_ids: &[Uuid],
) -> HashMap<Uuid, CitationSourceData> {
    let mut map = HashMap::new();

    struct SourceRow {
        id: Uuid,
        title: String,
        publication_year: Option<i16>,
        original_year: Option<i16>,
        original_year_circa: bool,
        publisher: Option<String>,
        publication_place: Option<String>,
        edition: Option<String>,
        journal_name: Option<String>,
        volume: Option<String>,
    }

    let sources: Vec<SourceRow> = sqlx::query_as!(
        SourceRow,
        r#"SELECT id, title, publication_year, original_year, original_year_circa, publisher, publication_place, edition, journal_name, volume
           FROM sources WHERE id = ANY($1)"#,
        source_ids,
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    for s in &sources {
        map.insert(
            s.id,
            CitationSourceData {
                title: s.title.clone(),
                publication_year: s.publication_year,
                original_year: s.original_year,
                original_year_circa: s.original_year_circa,
                publisher: s.publisher.clone(),
                publication_place: s.publication_place.clone(),
                edition: s.edition.clone(),
                journal_name: s.journal_name.clone(),
                volume: s.volume.clone(),
                authors: Vec::new(),
                author_sort_names: Vec::new(),
                author_slot_suffix: None,
            },
        );
    }

    struct PersonRow {
        source_id: Uuid,
        name: String,
        sort_name: Option<String>,
        role: String,
    }

    let persons: Vec<PersonRow> = sqlx::query_as!(
        PersonRow,
        r#"SELECT sp.source_id, p.name, p.sort_name, sp.role::TEXT AS "role!"
           FROM source_persons sp
           JOIN persons p ON p.id = sp.person_id
           WHERE sp.source_id = ANY($1)
             AND sp.role IN ('author', 'editor', 'translator')
           ORDER BY sp.position"#,
        source_ids,
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    // Group by (source, role), then fill each source's author slot per
    // Chicago's author-less rule: authors, else editors, else translators.
    let mut by_role: HashMap<(Uuid, String), Vec<(String, String)>> = HashMap::new();
    for p in persons {
        let sort_name = p.sort_name.unwrap_or_else(|| {
            p.name
                .split_whitespace()
                .last()
                .unwrap_or(&p.name)
                .to_string()
        });
        by_role
            .entry((p.source_id, p.role))
            .or_default()
            .push((p.name, sort_name));
    }
    for (id, data) in map.iter_mut() {
        let (slot, suffix) = ["author", "editor", "translator"]
            .into_iter()
            .find_map(|role| {
                let list = by_role.remove(&(*id, role.to_string()))?;
                let suffix = match role {
                    "editor" if list.len() == 1 => Some("ed."),
                    "editor" => Some("eds."),
                    "translator" => Some("trans."),
                    _ => None,
                };
                Some((list, suffix))
            })
            .unwrap_or_default();
        for (name, sort_name) in slot {
            data.authors.push(name);
            data.author_sort_names.push(sort_name);
        }
        data.author_slot_suffix = suffix.map(str::to_string);
    }

    map
}

/// Format inline citation: (LastName Year, Pages; ...)
fn format_inline_citation(
    entries: &[(String, String)],
    source_data: &HashMap<Uuid, CitationSourceData>,
) -> String {
    format!("({})", author_date_citation(entries, source_data))
}

/// The body of a Chicago author-date in-text citation, without the
/// parentheses: "Kant 1781, A51; Hegel 1807".
fn author_date_citation(
    entries: &[(String, String)],
    source_data: &HashMap<Uuid, CitationSourceData>,
) -> String {
    let parts: Vec<String> = entries
        .iter()
        .map(|(id_str, pages)| {
            let uuid = Uuid::parse_str(id_str).ok();
            let data = uuid.and_then(|id| source_data.get(&id));

            // Surnames come from the curated sort_name ("Di Giovanni,
            // George" → "Di Giovanni") so particle surnames survive;
            // fetch falls back to the final name token when unset.
            let sn = |d: &CitationSourceData, i: usize| surname(&d.author_sort_names[i]);
            let author_part = match data {
                Some(d) if d.author_sort_names.is_empty() => "Unknown".to_string(),
                Some(d) if d.author_sort_names.len() == 1 => sn(d, 0),
                Some(d) if d.author_sort_names.len() == 2 => {
                    format!("{} and {}", sn(d, 0), sn(d, 1))
                }
                Some(d) => format!("{} et al.", sn(d, 0)),
                None => "Unknown".to_string(),
            };

            // Reprints cite as "[original] reprint" (Chicago: brackets in
            // text citations, parens in the reference list).
            let year = match data {
                Some(d) if d.is_reprint() => format!(
                    "[{}] {}",
                    format_original_year(d.original_year.unwrap(), d.original_year_circa),
                    d.publication_year.unwrap()
                ),
                _ => data
                    .and_then(|d| d.publication_year)
                    .map(|y| y.to_string())
                    .unwrap_or_else(|| "n.d.".to_string()),
            };

            if pages.is_empty() {
                format!("{author_part} {year}")
            } else {
                format!("{author_part} {year}, {pages}")
            }
        })
        .collect();

    parts.join("; ")
}

/// Format a bibliography entry in Chicago author-date style.
///
/// Two structural variants:
///   - With a filled author slot: "Last, First. Year. *Title*.
///     Edition. Place: Publisher." When editors or translators fill the
///     slot (no authors), their role marker follows the names:
///     "Di Giovanni, George, ed. 2010. *Title*…"
///   - Anonymous (no contributors at all): "*Title*. Year. Place:
///     Publisher." — Chicago leads with the title rather than printing
///     an "Unknown" placeholder.
///
/// Reprints (original_year differing from publication_year) use
/// Chicago's "(Original) Reprint" year form: "Kant, Immanuel. (1787)
/// 1911. …" — matching the "[1787] 1911" key in text citations.
///
/// The facts-of-publication segment degrades with the data: both →
/// "Place: Publisher.", publisher alone → "Publisher.", place alone →
/// "Place.", neither → omitted.
///
/// `year` may legitimately be "n.d." for undated works; we avoid the
/// double-period artifact ("n.d..") by treating any year-string ending
/// in `.` as already terminated.
fn format_bibliography_entry(data: &CitationSourceData) -> String {
    let year_token = if data.is_reprint() {
        format!(
            "({}) {}",
            format_original_year(data.original_year.unwrap(), data.original_year_circa),
            data.publication_year.unwrap()
        )
    } else {
        data.publication_year
            .map(|y| y.to_string())
            .unwrap_or_else(|| "n.d.".to_string())
    };
    let year_terminated = if year_token.ends_with('.') {
        year_token.clone()
    } else {
        format!("{year_token}.")
    };

    let title = &data.title;
    // Chicago places the edition statement right after the title:
    // "*Title*. 2nd ed. Place: Publisher."
    let edition = data.edition.as_deref().unwrap_or("").trim();
    let edition_suffix = if edition.is_empty() {
        String::new()
    } else {
        format!(" {edition}.")
    };
    let publisher = data.publisher.as_deref().unwrap_or("").trim();
    let place = data.publication_place.as_deref().unwrap_or("").trim();
    let publication_suffix = match (place.is_empty(), publisher.is_empty()) {
        (false, false) => format!(" {place}: {publisher}."),
        (true, false) => format!(" {publisher}."),
        (false, true) => format!(" {place}."),
        (true, true) => String::new(),
    };

    // Chicago's journal-article form: quoted title, italicized journal,
    // volume — no publisher/place/edition apparatus.
    let journal_part = data
        .journal_name
        .as_deref()
        .map(str::trim)
        .filter(|j| !j.is_empty())
        .map(|journal| {
            let volume = data.volume.as_deref().unwrap_or("").trim();
            if volume.is_empty() {
                format!("<em>{journal}</em>.")
            } else {
                format!("<em>{journal}</em> {volume}.")
            }
        });

    if data.author_sort_names.is_empty() {
        // Anonymous: lead with the title.
        if let Some(journal_part) = &journal_part {
            return format!("\u{201c}{title}.\u{201d} {year_terminated} {journal_part}");
        }
        return format!("<em>{title}</em>. {year_terminated}{edition_suffix}{publication_suffix}");
    }

    let author_part = if data.author_sort_names.len() == 1 {
        data.author_sort_names[0].clone()
    } else {
        let first = &data.author_sort_names[0];
        let rest: Vec<&str> = data.authors[1..].iter().map(|s| s.as_str()).collect();
        if rest.len() == 1 {
            format!("{first}, and {}", rest[0])
        } else {
            format!(
                "{first}, {}, and {}",
                rest[..rest.len() - 1].join(", "),
                rest.last().unwrap()
            )
        }
    };

    if let Some(journal_part) = &journal_part {
        return match data.author_slot_suffix.as_deref() {
            Some(suffix) => format!(
                "{author_part}, {suffix} {year_terminated} \u{201c}{title}.\u{201d} {journal_part}"
            ),
            None => {
                format!("{author_part}. {year_terminated} \u{201c}{title}.\u{201d} {journal_part}")
            }
        };
    }

    match data.author_slot_suffix.as_deref() {
        Some(suffix) => format!(
            "{author_part}, {suffix} {year_terminated} <em>{title}</em>.{edition_suffix}{publication_suffix}"
        ),
        None => format!(
            "{author_part}. {year_terminated} <em>{title}</em>.{edition_suffix}{publication_suffix}"
        ),
    }
}

/// Extract last name from a full name
fn last_name(name: &str) -> String {
    name.split_whitespace().last().unwrap_or(name).to_string()
}

/// Surname from a curated sort_name: the segment before the comma
/// ("Di Giovanni, George" → "Di Giovanni"). A comma-less sort_name is
/// already just a surname.
fn surname(sort_name: &str) -> String {
    sort_name
        .split(',')
        .next()
        .unwrap_or(sort_name)
        .trim()
        .to_string()
}

/// Batch fetch snapshot data for the given article-quotation ids. Reads
/// only the snapshot fields (`article_title`, `author_display_name`,
/// `author_sort_name`, `source_published_at`) so deleted source articles
/// still resolve.
async fn fetch_article_quotation_citation_data(
    pool: &PgPool,
    ids: &[Uuid],
) -> HashMap<Uuid, ArticleCitationData> {
    struct Row {
        id: Uuid,
        article_id: Option<Uuid>,
        article_title: String,
        author_display_name: String,
        author_sort_name: Option<String>,
        source_published_at: Option<time::OffsetDateTime>,
    }
    let rows: Vec<Row> = sqlx::query_as!(
        Row,
        r#"SELECT id, article_id, article_title,
                  author_display_name, author_sort_name,
                  source_published_at
           FROM article_quotations
           WHERE id = ANY($1)"#,
        ids,
    )
    .fetch_all(pool)
    .await
    .unwrap_or_default();

    rows.into_iter()
        .map(|r| {
            (
                r.id,
                ArticleCitationData {
                    article_id: r.article_id,
                    article_title: r.article_title,
                    author_display_name: r.author_display_name,
                    author_sort_name: r.author_sort_name,
                    publication_year: r.source_published_at.map(|t| t.year()),
                },
            )
        })
        .collect()
}

/// Chicago author-date entry for a user-generated article. Uses quoted
/// title (not italics) and appends the platform name + retrieval URL when
/// the source article still exists; deleted articles get a "(no longer
/// available)" suffix and no URL.
///
/// Example, surviving article:
///   Niklas, Filip. 2026. "On Footnotes." Scholia. https://scholia.app/articles/by-id/abc-123.
///
/// Example, deleted article:
///   Niklas, Filip. 2026. "On Footnotes." Scholia (no longer available).
fn format_article_bibliography_entry(data: &ArticleCitationData, frontend_url: &str) -> String {
    let author_part = if let Some(s) = data.author_sort_name.as_deref().filter(|s| !s.is_empty()) {
        s.to_string()
    } else {
        // Fall back to display_name flipped on whitespace, mirroring the
        // book-side fallback.
        let dn = &data.author_display_name;
        let tokens: Vec<&str> = dn.split_whitespace().collect();
        match tokens.as_slice() {
            [] => "Unknown".to_string(),
            [single] => (*single).to_string(),
            [rest @ .., last] => format!("{last}, {}", rest.join(" ")),
        }
    };

    let year = data
        .publication_year
        .map(|y| y.to_string())
        .unwrap_or_else(|| "n.d.".to_string());

    let title = &data.article_title;
    let trimmed_url = frontend_url.trim_end_matches('/');

    match data.article_id {
        Some(id) => format!(
            r#"{author_part}. {year}. "{title}." Scholia. {trimmed_url}/articles/by-id/{id}."#
        ),
        None => format!(r#"{author_part}. {year}. "{title}." Scholia (no longer available)."#),
    }
}

pub async fn create_article(
    pool: &PgPool,
    user_id: Uuid,
    title: &str,
) -> Result<ArticleDetailResponse, AppError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(AppError::BadRequest("Title cannot be empty".into()));
    }
    check_max_len("Title", title, MAX_ARTICLE_TITLE)?;
    reject_emoji("title", title)?;

    let base_slug = generate_slug(title);

    // Try the base slug first, then with random suffix on collision
    let mut slug = base_slug.clone();
    let mut attempts = 0;
    let row = loop {
        let result = sqlx::query_as!(
            ArticleRow,
            r#"INSERT INTO articles (user_id, title, slug)
               VALUES ($1, $2, $3)
               RETURNING
                   id, title, slug, description, markdown, html,
                   status AS "status: ArticleStatus",
                   $1 AS "author_user_id!",
                   (SELECT display_name FROM users WHERE id = $1) AS "author_display_name!",
                   (SELECT handle FROM users WHERE id = $1) AS "author_handle?",
                   quoting_disabled,
                   false AS "blog_post!",
                   published_at, created_at, updated_at"#,
            user_id,
            title,
            slug,
        )
        .fetch_one(pool)
        .await;

        match result {
            Ok(row) => break row,
            Err(sqlx::Error::Database(e)) if e.is_unique_violation() && attempts < 5 => {
                attempts += 1;
                let suffix: u32 = rand::random::<u32>() % 999999;
                slug = format!("{base_slug}-{suffix:06}");
            }
            Err(e) => return Err(e.into()),
        }
    };

    let public_roles = author_public_roles(pool, row.author_user_id).await;
    Ok(article_detail_response(row, vec![], vec![], public_roles))
}

pub async fn get_user_article_by_slug(
    pool: &PgPool,
    slug: &str,
    user_id: Uuid,
) -> Result<ArticleDetailResponse, AppError> {
    let row = sqlx::query_as!(
        ArticleRow,
        r#"SELECT a.id, a.title, a.slug, a.description, a.markdown, a.html,
                  a.status AS "status: ArticleStatus",
                  u.id AS "author_user_id!",
                  u.display_name AS "author_display_name!",
                  u.handle AS "author_handle?",
                  a.quoting_disabled,
                  article_is_blog_post(a.id) AS "blog_post!",
                  a.published_at, a.created_at, a.updated_at
           FROM articles a
           JOIN users u ON u.id = a.user_id
           WHERE a.slug = $1 AND a.user_id = $2"#,
        slug,
        user_id,
    )
    .fetch_one(pool)
    .await
    .on_missing(|| AppError::NotFound("Article not found".into()))?;

    let topics = load_article_topics(pool, row.id).await?;
    let labels =
        crate::modules::writing::articles::editorial_labels::list_for_article(pool, row.id).await?;
    let public_roles = author_public_roles(pool, row.author_user_id).await;
    Ok(article_detail_response(row, topics, labels, public_roles))
}

pub async fn get_published_article_by_slug(
    pool: &PgPool,
    slug: &str,
) -> Result<ArticleDetailResponse, AppError> {
    let row = sqlx::query_as!(
        ArticleRow,
        r#"SELECT a.id, a.title, a.slug, a.description, a.markdown, a.html,
                  a.status AS "status: ArticleStatus",
                  u.id AS "author_user_id!",
                  u.display_name AS "author_display_name!",
                  u.handle AS "author_handle?",
                  a.quoting_disabled,
                  article_is_blog_post(a.id) AS "blog_post!",
                  a.published_at, a.created_at, a.updated_at
           FROM articles a
           JOIN users u ON u.id = a.user_id
           WHERE a.slug = $1 AND a.status IN ('published', 'archived')"#,
        slug,
    )
    .fetch_one(pool)
    .await
    .on_missing(|| AppError::NotFound("Article not found".into()))?;

    let topics = load_article_topics(pool, row.id).await?;
    let labels =
        crate::modules::writing::articles::editorial_labels::list_for_article(pool, row.id).await?;
    let public_roles = author_public_roles(pool, row.author_user_id).await;
    let series =
        crate::modules::writing::series::db::list_article_series_contexts(pool, row.id).await?;
    let mut article = article_detail_response(row, topics, labels, public_roles);
    article.series = series;
    Ok(article)
}

pub async fn get_article_by_id(pool: &PgPool, id: Uuid) -> Result<ArticleDetailResponse, AppError> {
    let row = sqlx::query_as!(
        ArticleRow,
        r#"SELECT a.id, a.title, a.slug, a.description, a.markdown, a.html,
                  a.status AS "status: ArticleStatus",
                  u.id AS "author_user_id!",
                  u.display_name AS "author_display_name!",
                  u.handle AS "author_handle?",
                  a.quoting_disabled,
                  article_is_blog_post(a.id) AS "blog_post!",
                  a.published_at, a.created_at, a.updated_at
           FROM articles a
           JOIN users u ON u.id = a.user_id
           WHERE a.id = $1 AND a.status IN ('published', 'archived')"#,
        id,
    )
    .fetch_one(pool)
    .await
    .on_missing(|| AppError::NotFound("Article not found".into()))?;

    let topics = load_article_topics(pool, row.id).await?;
    let labels =
        crate::modules::writing::articles::editorial_labels::list_for_article(pool, row.id).await?;
    let public_roles = author_public_roles(pool, row.author_user_id).await;
    let series =
        crate::modules::writing::series::db::list_article_series_contexts(pool, row.id).await?;
    let mut article = article_detail_response(row, topics, labels, public_roles);
    article.series = series;
    Ok(article)
}

pub async fn list_user_articles(
    pool: &PgPool,
    user_id: Uuid,
    status_filter: Option<&str>,
) -> Result<Vec<ArticleResponse>, AppError> {
    let rows = sqlx::query_as!(
        ArticleSummaryRow,
        r#"SELECT a.id, a.title, a.slug, a.description,
                  a.status AS "status: ArticleStatus",
                  u.id AS "author_user_id!",
                  u.display_name AS "author_display_name!",
                  u.handle AS "author_handle?",
                  a.published_at, a.created_at, a.updated_at
           FROM articles a
           JOIN users u ON u.id = a.user_id
           WHERE a.user_id = $1
             AND ($2::TEXT IS NULL OR a.status::TEXT = $2)
           ORDER BY a.updated_at DESC"#,
        user_id,
        status_filter,
    )
    .fetch_all(pool)
    .await?;

    hydrate_article_summaries(pool, rows).await
}

/// Escape LIKE metacharacters and wrap in `%…%` for a contains-match.
fn like_pattern(search: &str) -> String {
    let escaped = search
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

pub async fn list_published_articles(
    pool: &PgPool,
    topic_slug: Option<&str>,
    label_slug: Option<&str>,
    q: Option<&str>,
    author: Option<&str>,
    page: i32,
    per_page: i32,
) -> Result<(Vec<ArticleResponse>, i64), AppError> {
    let offset = (page - 1).max(0) as i64 * per_page as i64;
    let limit = per_page as i64;
    let q_pattern = q.map(like_pattern);
    let author_pattern = author.map(like_pattern);

    let total = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!"
           FROM articles a
           JOIN users u ON u.id = a.user_id
           WHERE a.status = 'published'
             AND NOT article_is_blog_post(a.id)
             AND ($1::TEXT IS NULL OR EXISTS (
                 SELECT 1 FROM article_topics at2
                 JOIN topics t ON t.id = at2.topic_id
                 WHERE at2.article_id = a.id AND t.slug = $1
             ))
             AND ($2::TEXT IS NULL OR EXISTS (
                 SELECT 1 FROM article_editorial_labels ael
                 JOIN editorial_labels el ON el.id = ael.label_id
                 WHERE ael.article_id = a.id AND el.slug = $2
             ))
             AND ($3::TEXT IS NULL OR a.title ILIKE $3)
             AND ($4::TEXT IS NULL
                  OR u.display_name ILIKE $4
                  OR u.handle ILIKE $4)"#,
        topic_slug,
        label_slug,
        q_pattern.as_deref(),
        author_pattern.as_deref(),
    )
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as!(
        ArticleSummaryRow,
        r#"SELECT a.id, a.title, a.slug, a.description,
                  a.status AS "status: ArticleStatus",
                  u.id AS "author_user_id!",
                  u.display_name AS "author_display_name!",
                  u.handle AS "author_handle?",
                  a.published_at, a.created_at, a.updated_at
           FROM articles a
           JOIN users u ON u.id = a.user_id
           WHERE a.status = 'published'
             AND NOT article_is_blog_post(a.id)
             AND ($1::TEXT IS NULL OR EXISTS (
                 SELECT 1 FROM article_topics at2
                 JOIN topics t ON t.id = at2.topic_id
                 WHERE at2.article_id = a.id AND t.slug = $1
             ))
             AND ($2::TEXT IS NULL OR EXISTS (
                 SELECT 1 FROM article_editorial_labels ael
                 JOIN editorial_labels el ON el.id = ael.label_id
                 WHERE ael.article_id = a.id AND el.slug = $2
             ))
             AND ($3::TEXT IS NULL OR a.title ILIKE $3)
             AND ($4::TEXT IS NULL
                  OR u.display_name ILIKE $4
                  OR u.handle ILIKE $4)
           ORDER BY a.published_at DESC NULLS LAST
           LIMIT $5 OFFSET $6"#,
        topic_slug,
        label_slug,
        q_pattern.as_deref(),
        author_pattern.as_deref(),
        limit,
        offset,
    )
    .fetch_all(pool)
    .await?;

    let articles = hydrate_article_summaries(pool, rows).await?;
    Ok((articles, total))
}

/// One page of a series' published members, position-ascending. The
/// series pages read through this; the manage drawer uses
/// `series::db::list_series_members` (all statuses) instead.
pub(in crate::modules::writing) async fn list_published_articles_in_series(
    pool: &PgPool,
    series_id: Uuid,
    page: i32,
    per_page: i32,
) -> Result<(Vec<ArticleResponse>, i64), AppError> {
    let offset = (page - 1).max(0) as i64 * per_page as i64;
    let limit = per_page as i64;

    let total = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!"
           FROM series_articles sa
           JOIN articles a ON a.id = sa.article_id
           WHERE sa.series_id = $1 AND a.status = 'published'"#,
        series_id,
    )
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as!(
        ArticleSummaryRow,
        r#"SELECT a.id, a.title, a.slug, a.description,
                  a.status AS "status: ArticleStatus",
                  u.id AS "author_user_id!",
                  u.display_name AS "author_display_name!",
                  u.handle AS "author_handle?",
                  a.published_at, a.created_at, a.updated_at
           FROM series_articles sa
           JOIN articles a ON a.id = sa.article_id
           JOIN users u ON u.id = a.user_id
           WHERE sa.series_id = $1 AND a.status = 'published'
           ORDER BY sa.position
           LIMIT $2 OFFSET $3"#,
        series_id,
        limit,
        offset,
    )
    .fetch_all(pool)
    .await?;

    let articles = hydrate_article_summaries(pool, rows).await?;
    Ok((articles, total))
}

/// Published articles by a single author, newest first. Used by the
/// public profile page.
pub async fn list_published_articles_by_author(
    pool: &PgPool,
    author_id: Uuid,
    page: i32,
    per_page: i32,
) -> Result<(Vec<ArticleResponse>, i64), AppError> {
    let offset = (page - 1).max(0) as i64 * per_page as i64;
    let limit = per_page as i64;

    let total = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!"
           FROM articles a
           WHERE a.user_id = $1 AND a.status = 'published'
             AND NOT article_is_blog_post(a.id)"#,
        author_id,
    )
    .fetch_one(pool)
    .await?;

    let rows = sqlx::query_as!(
        ArticleSummaryRow,
        r#"SELECT a.id, a.title, a.slug, a.description,
                  a.status AS "status: ArticleStatus",
                  u.id AS "author_user_id!",
                  u.display_name AS "author_display_name!",
                  u.handle AS "author_handle?",
                  a.published_at, a.created_at, a.updated_at
           FROM articles a
           JOIN users u ON u.id = a.user_id
           WHERE a.user_id = $1 AND a.status = 'published'
             AND NOT article_is_blog_post(a.id)
           ORDER BY a.published_at DESC NULLS LAST
           LIMIT $2 OFFSET $3"#,
        author_id,
        limit,
        offset,
    )
    .fetch_all(pool)
    .await?;

    let article_ids: Vec<Uuid> = rows.iter().map(|r| r.id).collect();
    let topics_map = load_articles_topics(pool, &article_ids).await?;
    let labels_map =
        crate::modules::writing::articles::editorial_labels::list_for_articles(pool, &article_ids)
            .await?;
    let public_roles = author_public_roles(pool, author_id).await;

    let articles = rows
        .into_iter()
        .map(|r| {
            let id = r.id;
            article_response(
                r,
                topics_map.get(&id).cloned().unwrap_or_default(),
                labels_map.get(&id).cloned().unwrap_or_default(),
                public_roles.clone(),
            )
        })
        .collect();

    Ok((articles, total))
}

pub struct ArticleUpdate<'a> {
    pub title: Option<&'a str>,
    pub markdown: Option<&'a str>,
    pub description: Option<&'a str>,
    pub topic_ids: Option<&'a [String]>,
}

pub async fn update_article(
    pool: &PgPool,
    frontend_url: &str,
    slug: &str,
    user_id: Uuid,
    roles: &[String],
    patch: ArticleUpdate<'_>,
) -> Result<ArticleDetailResponse, AppError> {
    let ArticleUpdate {
        title,
        markdown,
        description,
        topic_ids,
    } = patch;

    // Fetch article and verify ownership
    let row = sqlx::query!(
        r#"SELECT id, status AS "status: ArticleStatus" FROM articles
           WHERE slug = $1 AND user_id = $2"#,
        slug,
        user_id,
    )
    .fetch_one(pool)
    .await
    .on_missing(|| AppError::NotFound("Article not found".into()))?;

    if row.status == ArticleStatus::Archived {
        return Err(AppError::BadRequest(
            "Archived articles cannot be edited".into(),
        ));
    }
    let article_id = row.id;

    if !user_can_edit_article(pool, user_id, article_id, roles).await? {
        return Err(AppError::Forbidden(
            "Upgrade your account to edit more articles".into(),
        ));
    }

    // Update title and regenerate slug if title changed
    if let Some(title) = title {
        let title = title.trim();
        if title.is_empty() {
            return Err(AppError::BadRequest("Title cannot be empty".into()));
        }
        check_max_len("Title", title, MAX_ARTICLE_TITLE)?;
        reject_emoji("title", title)?;
        let new_slug = generate_slug(title);

        // Try base slug, then with suffix on collision
        let mut final_slug = new_slug.clone();
        let mut attempts = 0;
        loop {
            let result = sqlx::query!(
                r#"UPDATE articles SET title = $2, slug = $3, updated_at = now()
                   WHERE id = $1"#,
                article_id,
                title,
                final_slug,
            )
            .execute(pool)
            .await;

            match result {
                Ok(_) => break,
                Err(sqlx::Error::Database(e)) if e.is_unique_violation() && attempts < 5 => {
                    attempts += 1;
                    let suffix: u32 = rand::random::<u32>() % 999999;
                    final_slug = format!("{new_slug}-{suffix:06}");
                }
                Err(e) => return Err(e.into()),
            }
        }
    }

    // Update markdown and re-render HTML. Edits revoke any applied
    // labels marked `revokes_on_edit` (e.g. "High Quality") — the chip
    // must always reflect content an editor actually saw.
    let mut revoked: Vec<EditorialLabelResponse> = Vec::new();
    if let Some(md) = markdown {
        check_max_len("Article body", md, MAX_ARTICLE_MARKDOWN)?;
        reject_emoji("article body", md)?;
        let html = render_article_markdown(pool, frontend_url, md).await;
        sqlx::query!(
            r#"UPDATE articles SET markdown = $2, html = $3, updated_at = now()
               WHERE id = $1"#,
            article_id,
            md,
            html,
        )
        .execute(pool)
        .await?;
        revoked =
            crate::modules::writing::articles::editorial_labels::revoke_on_edit(pool, article_id)
                .await?;
        crate::modules::writing::article_passage_references::db::sync_article_passage_references(
            pool, article_id, md,
        )
        .await?;
    }

    // Update description
    if let Some(desc) = description {
        check_max_len("Description", desc, MAX_ARTICLE_DESCRIPTION)?;
        reject_emoji("description", desc)?;
        sqlx::query!(
            r#"UPDATE articles SET description = $2, updated_at = now()
               WHERE id = $1"#,
            article_id,
            desc,
        )
        .execute(pool)
        .await?;
    }

    // Update topics
    if let Some(ids) = topic_ids {
        set_article_topics(pool, article_id, ids).await?;
    }

    // Return updated article
    let new_slug = sqlx::query_scalar!(r#"SELECT slug FROM articles WHERE id = $1"#, article_id,)
        .fetch_one(pool)
        .await?;

    let mut response = get_user_article_by_slug(pool, &new_slug, user_id).await?;
    response.revoked_labels = revoked;
    Ok(response)
}

pub async fn publish_article(
    pool: &PgPool,
    slug: &str,
    user_id: Uuid,
    roles: &[String],
) -> Result<(), AppError> {
    let row = sqlx::query!(
        r#"SELECT id, status AS "status: ArticleStatus" FROM articles
           WHERE slug = $1 AND user_id = $2"#,
        slug,
        user_id,
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Article not found".into()))?;

    if row.status != ArticleStatus::Draft {
        return Err(AppError::BadRequest(
            "Article is not in draft status".into(),
        ));
    }

    if !user_can_edit_article(pool, user_id, row.id, roles).await? {
        return Err(AppError::Forbidden(
            "Upgrade your account to edit more articles".into(),
        ));
    }

    sqlx::query!(
        r#"UPDATE articles
           SET status = 'published',
               published_at = COALESCE(published_at, now()),
               updated_at = now()
           WHERE id = $1"#,
        row.id,
    )
    .execute(pool)
    .await?;

    // Belt-and-braces for drafts whose last save predates the
    // passage-reference index: every save syncs, but publish is the
    // moment the rows become publicly visible.
    let markdown = sqlx::query_scalar!(r#"SELECT markdown FROM articles WHERE id = $1"#, row.id)
        .fetch_one(pool)
        .await?;
    crate::modules::writing::article_passage_references::db::sync_article_passage_references(
        pool, row.id, &markdown,
    )
    .await?;

    Ok(())
}

/// Publish a draft by id, skipping the author-side quota check — the
/// editor-approval path (`article_reviews`), where an editor publishes on
/// the author's behalf. Idempotent: already-published articles no-op.
pub async fn publish_article_by_id(pool: &PgPool, article_id: Uuid) -> Result<(), AppError> {
    let result = sqlx::query!(
        r#"UPDATE articles
           SET status = 'published',
               published_at = COALESCE(published_at, now()),
               updated_at = now()
           WHERE id = $1 AND status = 'draft'"#,
        article_id,
    )
    .execute(pool)
    .await?;

    if result.rows_affected() > 0 {
        let markdown =
            sqlx::query_scalar!(r#"SELECT markdown FROM articles WHERE id = $1"#, article_id)
                .fetch_one(pool)
                .await?;
        crate::modules::writing::article_passage_references::db::sync_article_passage_references(
            pool, article_id, &markdown,
        )
        .await?;
    }

    Ok(())
}

/// Archive a published article, returning its id so the caller can
/// clean up dependents (e.g. withdraw a pending review request).
pub async fn archive_article(pool: &PgPool, slug: &str, user_id: Uuid) -> Result<Uuid, AppError> {
    let id = sqlx::query_scalar!(
        r#"UPDATE articles SET status = 'archived', updated_at = now()
           WHERE slug = $1 AND user_id = $2 AND status = 'published'
           RETURNING id"#,
        slug,
        user_id,
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Article not found or not in published status".into()))?;
    Ok(id)
}

/// Flip the reader's sentence-selection layer on one article. Admin
/// action, so it is not scoped to an owner. Applies to any article
/// regardless of status — a draft flipped now keeps the setting when it
/// publishes. Existing quotations are snapshots and are left alone.
pub async fn set_article_quoting(
    pool: &PgPool,
    slug: &str,
    quoting_disabled: bool,
) -> Result<ArticleQuotingResponse, AppError> {
    let row = sqlx::query!(
        // Deliberately leaves `updated_at` alone: this is site chrome,
        // not an edit to the article, and it feeds the public "updated"
        // date and the article JSON-LD.
        r#"UPDATE articles SET quoting_disabled = $2
           WHERE slug = $1
           RETURNING slug, quoting_disabled"#,
        slug,
        quoting_disabled,
    )
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Article not found".into()))?;

    Ok(ArticleQuotingResponse {
        slug: row.slug,
        quoting_disabled: row.quoting_disabled,
    })
}

/// Returns the IDs of the N oldest non-archived articles for a user,
/// ordered by `created_at ASC`. Used to determine which articles remain
/// editable for users without elevated article-limit permissions.
pub async fn list_oldest_active_article_ids(
    pool: &PgPool,
    user_id: Uuid,
    limit: i32,
) -> Result<Vec<Uuid>, AppError> {
    let rows = sqlx::query_scalar!(
        r#"SELECT id FROM articles
           WHERE user_id = $1 AND status != 'archived'
           ORDER BY created_at ASC
           LIMIT $2"#,
        user_id,
        limit as i64,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// Returns true if the user may edit the given article given their roles.
/// Users with ArticlesLimit1000 may edit any non-archived article they own;
/// otherwise only their oldest FREE_ARTICLES_ACTIVE active articles are editable.
/// Whether the article is a blog post (served at `/blogs/<slug>`).
pub(in crate::modules::writing) async fn is_blog_post(
    pool: &PgPool,
    article_id: Uuid,
) -> Result<bool, AppError> {
    let blog_post = sqlx::query_scalar!(
        r#"SELECT article_is_blog_post($1) AS "blog_post!""#,
        article_id,
    )
    .fetch_one(pool)
    .await?;
    Ok(blog_post)
}

pub async fn user_can_edit_article(
    pool: &PgPool,
    user_id: Uuid,
    article_id: Uuid,
    roles: &[String],
) -> Result<bool, AppError> {
    if resolve_permissions(roles).contains(&Permission::ArticlesLimit1000) {
        return Ok(true);
    }
    let editable = list_oldest_active_article_ids(pool, user_id, FREE_ARTICLES_ACTIVE).await?;
    Ok(editable.contains(&article_id))
}

/// Returns (current_active, current_archived) counts.
pub async fn get_user_article_counts(pool: &PgPool, user_id: Uuid) -> Result<(i64, i64), AppError> {
    let row = sqlx::query_as!(
        CountRow,
        r#"SELECT
               COUNT(*) FILTER (WHERE status != 'archived') AS "active?",
               COUNT(*) FILTER (WHERE status = 'archived')  AS "archived?"
           FROM articles
           WHERE user_id = $1"#,
        user_id,
    )
    .fetch_one(pool)
    .await?;

    Ok((row.active.unwrap_or(0), row.archived.unwrap_or(0)))
}

/// Derive article limits from the user's resolved permissions.
pub fn get_article_limits(roles: &[String]) -> (i32, i32) {
    let perms = resolve_permissions(roles);
    let max_active = if perms.contains(&Permission::ArticlesLimit1000) {
        PAID_ARTICLES_ACTIVE
    } else {
        FREE_ARTICLES_ACTIVE
    };
    let max_archive = if perms.contains(&Permission::ArticlesArchiveLimit1000) {
        PAID_ARTICLES_ARCHIVE
    } else {
        FREE_ARTICLES_ARCHIVE
    };
    (max_active, max_archive)
}

pub async fn get_article_limits_response(
    pool: &PgPool,
    user_id: Uuid,
    roles: &[String],
) -> Result<ArticleLimitsResponse, AppError> {
    let (current_active, current_archive) = get_user_article_counts(pool, user_id).await?;
    let (max_active, max_archive) = get_article_limits(roles);
    Ok(ArticleLimitsResponse {
        max_active,
        current_active,
        max_archive,
        current_archive,
    })
}

pub async fn admin_list_topics(pool: &PgPool) -> Result<Vec<TopicAdminResponse>, AppError> {
    struct Row {
        id: Uuid,
        name: String,
        slug: String,
        article_count: i64,
    }
    let rows = sqlx::query_as!(
        Row,
        r#"SELECT t.id, t.name, t.slug,
                  COUNT(at.article_id) AS "article_count!"
           FROM topics t
           LEFT JOIN article_topics at ON at.topic_id = t.id
           GROUP BY t.id, t.name, t.slug
           ORDER BY t.name"#,
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| TopicAdminResponse {
            id: r.id.to_string(),
            name: r.name,
            slug: r.slug,
            article_count: r.article_count,
        })
        .collect())
}

pub async fn create_topic(pool: &PgPool, name: &str) -> Result<TopicAdminResponse, AppError> {
    let slug = generate_slug(name);
    let exists = sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM topics WHERE name = $1 OR slug = $2) AS "exists!""#,
        name,
        slug,
    )
    .fetch_one(pool)
    .await?;
    if exists {
        return Err(AppError::BadRequest(
            "A topic with this name already exists".into(),
        ));
    }

    let id: Uuid = sqlx::query_scalar!(
        r#"INSERT INTO topics (name, slug) VALUES ($1, $2) RETURNING id"#,
        name,
        slug,
    )
    .fetch_one(pool)
    .await?;

    Ok(TopicAdminResponse {
        id: id.to_string(),
        name: name.to_string(),
        slug,
        article_count: 0,
    })
}

/// Renames the display name; the slug is immutable (it lives in shared
/// article-filter URLs).
pub async fn rename_topic(
    pool: &PgPool,
    topic_id: Uuid,
    name: &str,
) -> Result<TopicAdminResponse, AppError> {
    let taken = sqlx::query_scalar!(
        r#"SELECT EXISTS(SELECT 1 FROM topics WHERE name = $1 AND id <> $2) AS "taken!""#,
        name,
        topic_id,
    )
    .fetch_one(pool)
    .await?;
    if taken {
        return Err(AppError::BadRequest(
            "A topic with this name already exists".into(),
        ));
    }

    let updated = sqlx::query!(
        r#"UPDATE topics SET name = $2, updated_at = now() WHERE id = $1"#,
        topic_id,
        name,
    )
    .execute(pool)
    .await?
    .rows_affected();
    if updated == 0 {
        return Err(AppError::NotFound("Topic not found".into()));
    }

    let row = sqlx::query!(
        r#"SELECT t.slug,
                  (SELECT COUNT(*) FROM article_topics at WHERE at.topic_id = t.id) AS "article_count!"
           FROM topics t WHERE t.id = $1"#,
        topic_id,
    )
    .fetch_one(pool)
    .await?;

    Ok(TopicAdminResponse {
        id: topic_id.to_string(),
        name: name.to_string(),
        slug: row.slug,
        article_count: row.article_count,
    })
}

pub async fn delete_topic(pool: &PgPool, topic_id: Uuid) -> Result<(), AppError> {
    let in_use = sqlx::query_scalar!(
        r#"SELECT COUNT(*) AS "count!" FROM article_topics WHERE topic_id = $1"#,
        topic_id,
    )
    .fetch_one(pool)
    .await?;
    if in_use > 0 {
        return Err(AppError::BadRequest(format!(
            "Topic is used by {in_use} article(s); remove it from them first"
        )));
    }

    let deleted = sqlx::query!(r#"DELETE FROM topics WHERE id = $1"#, topic_id)
        .execute(pool)
        .await?
        .rows_affected();
    if deleted == 0 {
        return Err(AppError::NotFound("Topic not found".into()));
    }
    Ok(())
}

pub async fn list_topics(pool: &PgPool) -> Result<Vec<TopicResponse>, AppError> {
    let rows = sqlx::query_as!(
        TopicRow,
        r#"SELECT id, name, slug FROM topics ORDER BY name"#,
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| TopicResponse {
            id: r.id.to_string(),
            name: r.name,
            slug: r.slug,
        })
        .collect())
}

async fn load_article_topics(
    pool: &PgPool,
    article_id: Uuid,
) -> Result<Vec<TopicResponse>, AppError> {
    let rows = sqlx::query_as!(
        TopicRow,
        r#"SELECT t.id, t.name, t.slug
           FROM topics t
           JOIN article_topics at2 ON at2.topic_id = t.id
           WHERE at2.article_id = $1
           ORDER BY t.name"#,
        article_id,
    )
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| TopicResponse {
            id: r.id.to_string(),
            name: r.name,
            slug: r.slug,
        })
        .collect())
}

async fn load_articles_topics(
    pool: &PgPool,
    article_ids: &[Uuid],
) -> Result<HashMap<Uuid, Vec<TopicResponse>>, AppError> {
    if article_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let rows = sqlx::query_as!(
        ArticleTopicRow,
        r#"SELECT at2.article_id, t.id AS topic_id, t.name AS topic_name, t.slug AS topic_slug
           FROM article_topics at2
           JOIN topics t ON t.id = at2.topic_id
           WHERE at2.article_id = ANY($1)
           ORDER BY t.name"#,
        article_ids,
    )
    .fetch_all(pool)
    .await?;

    let mut map: HashMap<Uuid, Vec<TopicResponse>> = HashMap::new();
    for r in rows {
        map.entry(r.article_id).or_default().push(TopicResponse {
            id: r.topic_id.to_string(),
            name: r.topic_name,
            slug: r.topic_slug,
        });
    }

    Ok(map)
}

async fn set_article_topics(
    pool: &PgPool,
    article_id: Uuid,
    topic_ids: &[String],
) -> Result<(), AppError> {
    if topic_ids.len() > 5 {
        return Err(AppError::BadRequest("Maximum 5 topics per article".into()));
    }

    // Parse every id before touching the table: a bad id must not wipe the
    // article's existing topics and then fail.
    let parsed: Vec<Uuid> = topic_ids
        .iter()
        .map(|s| {
            Uuid::parse_str(s).map_err(|_| AppError::BadRequest(format!("Invalid topic ID: {s}")))
        })
        .collect::<Result<_, _>>()?;

    // Replace the topic set atomically, so a failed insert (e.g. a nonexistent
    // topic id) rolls back the delete instead of leaving the article empty.
    let mut tx = pool.begin().await?;
    sqlx::query!(
        r#"DELETE FROM article_topics WHERE article_id = $1"#,
        article_id,
    )
    .execute(&mut *tx)
    .await?;

    for topic_id in parsed {
        sqlx::query!(
            r#"INSERT INTO article_topics (article_id, topic_id) VALUES ($1, $2)
               ON CONFLICT DO NOTHING"#,
            article_id,
            topic_id,
        )
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;
    Ok(())
}

struct SentenceRow {
    id: Uuid,
    sentence_number: Option<i32>,
    html: String,
    original_html: Option<String>,
    speech_id: Option<Uuid>,
    speaker_html: Option<String>,
    speaker_original_html: Option<String>,
}

/// The sentence span a batch request addresses. Numbers and ids are two ways
/// of naming the same range: `start_id` takes precedence, and carries
/// quotations anchored on unnumbered sentences (figure captions, headings).
pub struct SentenceRange {
    pub start_number: i32,
    pub end_number: Option<i32>,
    pub start_id: Option<Uuid>,
    pub end_id: Option<Uuid>,
    pub kind: crate::modules::corpus::SentenceKind,
}

pub async fn batch_get_sentences(
    pool: &PgPool,
    book_slug: &str,
    node_slug: &str,
    range: &SentenceRange,
) -> Result<BatchSentenceResponseItem, AppError> {
    let start_number = range.start_number;
    let end = range.end_number.unwrap_or(start_number);
    let is_body = range.kind == crate::modules::corpus::SentenceKind::Body;

    struct BookNodeRow {
        book_title: String,
        language: String,
        node_label: String,
        parent_node_label: Option<String>,
    }

    let context = sqlx::query_as!(
        BookNodeRow,
        r#"SELECT COALESCE(s.title_display, s.title) AS "book_title!",
                  b.language AS "language!",
                  n.label AS "node_label!",
                  pn.label AS "parent_node_label?"
           FROM books b
           JOIN sources s ON s.id = b.source_id
           JOIN toc_nodes n ON n.book_id = b.id AND n.slug = $2
           LEFT JOIN toc_nodes pn ON pn.id = n.parent_id
           WHERE b.slug = $1"#,
        book_slug,
        node_slug,
    )
    .fetch_one(pool)
    .await
    .on_missing(|| AppError::NotFound("Book or node not found".into()))?;

    // Document position of a block-hosted sentence (node sort → block
    // position → sentence position): the ordering key for id-addressed
    // ranges and for page-marker resolution.
    #[derive(Clone, Copy, PartialEq, PartialOrd)]
    struct DocPos {
        n_ord: i32,
        b_pos: i32,
        s_pos: i32,
    }
    async fn pos_by_id(
        pool: &PgPool,
        book_slug: &str,
        id: Uuid,
    ) -> Result<Option<DocPos>, AppError> {
        Ok(sqlx::query_as!(
            DocPos,
            r#"SELECT tn.sort_order AS "n_ord!", cb.position::INT4 AS "b_pos!",
                      s.position::INT4 AS "s_pos!"
               FROM sentences s
               JOIN books b ON b.id = s.book_id
               JOIN content_blocks cb ON cb.id = s.block_id
               JOIN toc_nodes tn ON tn.id = s.node_id
               WHERE b.slug = $1 AND s.id = $2"#,
            book_slug,
            id,
        )
        .fetch_optional(pool)
        .await?)
    }
    async fn pos_by_number(
        pool: &PgPool,
        book_slug: &str,
        number: i32,
    ) -> Result<Option<DocPos>, AppError> {
        Ok(sqlx::query_as!(
            DocPos,
            r#"SELECT tn.sort_order AS "n_ord!", cb.position::INT4 AS "b_pos!",
                      s.position::INT4 AS "s_pos!"
               FROM sentences s
               JOIN books b ON b.id = s.book_id
               JOIN content_blocks cb ON cb.id = s.block_id
               JOIN toc_nodes tn ON tn.id = s.node_id
               WHERE b.slug = $1 AND s.sentence_number = $2"#,
            book_slug,
            number,
        )
        .fetch_optional(pool)
        .await?)
    }
    fn ord_key(p: &DocPos) -> (i32, i32, i32) {
        (p.n_ord, p.b_pos, p.s_pos)
    }

    let mut figure_html: Option<String> = None;
    let mut figure_original_html: Option<String> = None;
    let mut figure_number: Option<i32> = None;

    // Three addressing modes: sentence-id ranges (quotations anchored on
    // unnumbered sentences — figure captions, headings), body
    // sentence-number ranges, footnote sentence-number ranges.
    let (rows, start_pos, end_pos) = if let Some(sid) = range.start_id {
        let spos = pos_by_id(pool, book_slug, sid)
            .await?
            .ok_or_else(|| AppError::NotFound("Quoted sentence not found".into()))?;
        let (epos, eid) = match range.end_id.filter(|e| *e != sid) {
            Some(eid) => (
                pos_by_id(pool, book_slug, eid)
                    .await?
                    .ok_or_else(|| AppError::NotFound("Quoted sentence not found".into()))?,
                eid,
            ),
            None => (spos, sid),
        };
        let (lo, hi, first_sid) = if ord_key(&epos) < ord_key(&spos) {
            (epos, spos, eid)
        } else {
            (spos, epos, sid)
        };
        let rows = sqlx::query_as!(
            SentenceRow,
            r#"SELECT s.id AS "id!",
                      s.sentence_number AS "sentence_number?",
                      s.html AS "html!",
                      COALESCE(s.original_html, src.html) AS original_html,
                      spk.speech_id AS "speech_id?",
                      spk.speaker_html AS "speaker_html?",
                      spk.speaker_original_html AS "speaker_original_html?"
               FROM sentences s
               JOIN books b ON b.id = s.book_id
               JOIN content_blocks cb ON cb.id = s.block_id
               JOIN toc_nodes tn ON tn.id = s.node_id
               LEFT JOIN sentences src ON src.id = s.source_sentence_start_id
               LEFT JOIN LATERAL (
                   SELECT sb.id AS speech_id, sb.block_type,
                          ss.html AS speaker_html,
                          COALESCE(ss.original_html, ssrc.html) AS speaker_original_html
                   FROM content_blocks sb
                   JOIN sentences ss ON ss.block_id = sb.id AND ss.position = 0
                   LEFT JOIN sentences ssrc ON ssrc.id = ss.source_sentence_start_id
                   WHERE sb.node_id = cb.node_id
                     AND sb.position <= cb.position
                     AND sb.block_type IN ('speaker', 'heading')
                   ORDER BY sb.position DESC
                   LIMIT 1
               ) spk ON spk.block_type = 'speaker'
               WHERE b.slug = $1
                 AND (tn.sort_order, cb.position::INT4, s.position::INT4)
                     >= ($2::INT4, $3::INT4, $4::INT4)
                 AND (tn.sort_order, cb.position::INT4, s.position::INT4)
                     <= ($5::INT4, $6::INT4, $7::INT4)
               ORDER BY tn.sort_order, cb.position, s.position"#,
            book_slug,
            lo.n_ord,
            lo.b_pos,
            lo.s_pos,
            hi.n_ord,
            hi.b_pos,
            hi.s_pos,
        )
        .fetch_all(pool)
        .await?;

        // A quotation anchored on a figure's caption stands for the whole
        // figure (the reader treats the figure as one quotable unit), so
        // the embed gets the block's verbatim <figure> markup to render.
        struct FigureRow {
            block_type: String,
            html: String,
            original_html: Option<String>,
            figure_number: Option<i32>,
        }
        let block = sqlx::query_as!(
            FigureRow,
            r#"SELECT cb.block_type::TEXT AS "block_type!", cb.html AS "html!", cb.original_html,
                      cb.figure_number
               FROM sentences s
               JOIN content_blocks cb ON cb.id = s.block_id
               WHERE s.id = $1"#,
            first_sid,
        )
        .fetch_optional(pool)
        .await?;
        if let Some(b) = block
            && b.block_type == "figure"
        {
            figure_html = Some(b.html);
            figure_original_html = b.original_html;
            figure_number = b.figure_number;
        }
        (rows, Some(lo), Some(hi))
    } else if is_body {
        let rows = sqlx::query_as!(
            SentenceRow,
            r#"SELECT s.id AS "id!",
                      s.sentence_number AS "sentence_number?",
                      s.html AS "html!",
                      COALESCE(s.original_html, src.html) AS original_html,
                      spk.speech_id AS "speech_id?",
                      spk.speaker_html AS "speaker_html?",
                      spk.speaker_original_html AS "speaker_original_html?"
               FROM sentences s
               JOIN books b ON b.id = s.book_id
               JOIN content_blocks cb ON cb.id = s.block_id
               LEFT JOIN sentences src ON src.id = s.source_sentence_start_id
               LEFT JOIN LATERAL (
                   SELECT sb.id AS speech_id, sb.block_type,
                          ss.html AS speaker_html,
                          COALESCE(ss.original_html, ssrc.html) AS speaker_original_html
                   FROM content_blocks sb
                   JOIN sentences ss ON ss.block_id = sb.id AND ss.position = 0
                   LEFT JOIN sentences ssrc ON ssrc.id = ss.source_sentence_start_id
                   WHERE sb.node_id = cb.node_id
                     AND sb.position <= cb.position
                     AND sb.block_type IN ('speaker', 'heading')
                   ORDER BY sb.position DESC
                   LIMIT 1
               ) spk ON spk.block_type = 'speaker'
               WHERE b.slug = $1
                 AND s.sentence_number >= $2
                 AND s.sentence_number <= $3
               ORDER BY s.sentence_number"#,
            book_slug,
            start_number,
            end,
        )
        .fetch_all(pool)
        .await?;
        let sp = pos_by_number(pool, book_slug, start_number).await?;
        let ep = pos_by_number(pool, book_slug, end).await?;
        (rows, sp, ep)
    } else {
        let rows = sqlx::query_as!(
            SentenceRow,
            r#"SELECT s.id AS "id!",
                      s.sentence_number AS "sentence_number?",
                      s.html AS "html!",
                      COALESCE(s.original_html, src.html) AS original_html,
                      NULL::UUID AS "speech_id?",
                      NULL::TEXT AS "speaker_html?",
                      NULL::TEXT AS "speaker_original_html?"
               FROM sentences s
               JOIN books b ON b.id = s.book_id
               LEFT JOIN sentences src ON src.id = s.source_sentence_start_id
               WHERE b.slug = $1
                 AND s.sentence_number >= $2
                 AND s.sentence_number <= $3
                 AND s.footnote_id IS NOT NULL
               ORDER BY s.sentence_number"#,
            book_slug,
            start_number,
            end,
        )
        .fetch_all(pool)
        .await?;
        (rows, None, None)
    };

    // Citation parts: each default-citation system (cite_priority NOT NULL),
    // ordered by priority. Empty for books with no default system
    // (Kant EN/Shakespeare) → sentence fallback.
    let mut citation: Vec<CitationPart> = Vec::new();
    if let (Some(sp), Some(ep)) = (start_pos, end_pos) {
        // A page marker marks where a page *begins*, so the page a sentence
        // sits on is the last marker at-or-before it in document order —
        // not a marker inside the quoted range, which sparse-marker books
        // (one marker per page of prose, sometimes on a heading with no
        // sentence_number) rarely contain. first_ref = page in force at
        // the range start, last_ref = at the range end.
        //
        // A marker partway through the opening sentence is not yet in force
        // where the quotation starts, so it counts only when nothing but
        // numbering or punctuation precedes it. Likewise a marker after the
        // last word of the closing sentence belongs to the text that follows.
        // A book whose first marker falls in that sentence has nothing earlier
        // to cite and takes that one.
        struct CitePartRow {
            template: String,
            inline_template: Option<String>,
            first_ref: String,
            last_ref: String,
        }
        let part_rows = sqlx::query_as!(
            CitePartRow,
            r#"WITH marks AS (
                   SELECT pm.system_id, pm.ref_value, pm.sort_order AS m_ord,
                          tn.sort_order AS n_ord, cb.position::INT4 AS b_pos,
                          s.position::INT4 AS s_pos,
                          btrim(left(s.text, COALESCE(pm.char_offset, 0)),
                                ' §0123456789.,:()[]⟨⟩„“”‚‘’«»—–') = ''
                              AS opens_sentence,
                          btrim(substr(s.text, COALESCE(pm.char_offset, 0) + 1),
                                ' .,:;?!…·()[]⟨⟩"„“”‚‘’«»—–') = ''
                              AS closes_sentence
                   FROM page_markers pm
                   JOIN sentences s ON s.id = pm.sentence_id
                   JOIN books b ON b.id = s.book_id
                   JOIN content_blocks cb ON cb.id = s.block_id
                   JOIN toc_nodes tn ON tn.id = s.node_id
                   WHERE b.slug = $1
               )
               SELECT rs.cite_template AS "template!",
                      rs.inline_cite_template AS inline_template,
                      f.ref_value AS "first_ref!",
                      l.ref_value AS "last_ref!"
               FROM reference_systems rs
               JOIN LATERAL (
                   SELECT m.ref_value FROM marks m
                   WHERE m.system_id = rs.id
                     AND (m.n_ord, m.b_pos, m.s_pos) <= ($2::INT4, $3::INT4, $4::INT4)
                   ORDER BY (m.opens_sentence
                             OR (m.n_ord, m.b_pos, m.s_pos)
                                < ($2::INT4, $3::INT4, $4::INT4)) DESC,
                            m.n_ord DESC, m.b_pos DESC, m.s_pos DESC,
                            CASE WHEN m.opens_sentence
                                      OR (m.n_ord, m.b_pos, m.s_pos)
                                         < ($2::INT4, $3::INT4, $4::INT4)
                                 THEN -m.m_ord ELSE m.m_ord END
                   LIMIT 1
               ) f ON true
               JOIN LATERAL (
                   SELECT m.ref_value FROM marks m
                   WHERE m.system_id = rs.id
                     AND (m.n_ord, m.b_pos, m.s_pos) <= ($5::INT4, $6::INT4, $7::INT4)
                   ORDER BY (m.closes_sentence AND NOT m.opens_sentence
                             AND (m.n_ord, m.b_pos, m.s_pos)
                                 = ($5::INT4, $6::INT4, $7::INT4)),
                            m.n_ord DESC, m.b_pos DESC, m.s_pos DESC, m.m_ord DESC
                   LIMIT 1
               ) l ON true
               WHERE rs.cite_priority IS NOT NULL
                 AND rs.cite_template IS NOT NULL
               ORDER BY rs.cite_priority"#,
            book_slug,
            sp.n_ord,
            sp.b_pos,
            sp.s_pos,
            ep.n_ord,
            ep.b_pos,
            ep.s_pos,
        )
        .fetch_all(pool)
        .await?;
        for r in part_rows {
            let last_ref = (r.last_ref != r.first_ref).then_some(r.last_ref);
            citation.push(CitationPart {
                template: r.template,
                inline_template: r.inline_template,
                first_ref: r.first_ref,
                last_ref,
            });
        }
    } else if !is_body {
        // Footnote quotations: footnote sentences have no block position, so
        // keep the in-range marker scan (markers inside long footnotes).
        struct CiteRow {
            slug: String,
            template: String,
            inline_template: Option<String>,
            ref_value: String,
        }
        let cite_rows = sqlx::query_as!(
            CiteRow,
            r#"SELECT rs.slug AS "slug!",
                      rs.cite_template AS "template!",
                      rs.inline_cite_template AS inline_template,
                      pm.ref_value AS "ref_value!"
               FROM sentences s
               JOIN books b ON b.id = s.book_id
               JOIN page_markers pm ON pm.sentence_id = s.id
               JOIN reference_systems rs ON rs.id = pm.system_id
               WHERE b.slug = $1
                 AND s.sentence_number >= $2
                 AND s.sentence_number <= $3
                 AND s.footnote_id IS NOT NULL
                 AND rs.cite_priority IS NOT NULL
                 AND rs.cite_template IS NOT NULL
               ORDER BY rs.cite_priority, s.sentence_number, pm.sort_order"#,
            book_slug,
            start_number,
            end,
        )
        .fetch_all(pool)
        .await?;
        // Fold per system (rows grouped by priority then sentence order):
        // the first row of a system gives first_ref, the last gives last_ref.
        let mut current_slug: Option<String> = None;
        for r in cite_rows {
            if current_slug.as_deref() == Some(r.slug.as_str()) {
                let part = citation.last_mut().expect("part exists for current slug");
                if r.ref_value != part.first_ref {
                    part.last_ref = Some(r.ref_value);
                }
            } else {
                current_slug = Some(r.slug);
                citation.push(CitationPart {
                    template: r.template,
                    inline_template: r.inline_template,
                    first_ref: r.ref_value,
                    last_ref: None,
                });
            }
        }
    }

    // Fetch source book/node context if sentences link to a source
    struct SourceRow {
        book_slug: String,
        book_title: String,
        node_slug: String,
        node_label: String,
        language: String,
    }
    let source_context = if let Some(sid) = range.start_id {
        sqlx::query_as!(
            SourceRow,
            r#"SELECT b.slug AS "book_slug!", COALESCE(bs.title_display, bs.title) AS "book_title!",
                      n.slug AS "node_slug!", n.label AS "node_label!",
                      b.language AS "language!"
               FROM sentences s
               JOIN sentences src ON src.id = s.source_sentence_start_id
               JOIN books b ON b.id = src.book_id
               JOIN sources bs ON bs.id = b.source_id
               JOIN toc_nodes n ON n.id = src.node_id
               WHERE s.id = $1
               LIMIT 1"#,
            sid,
        )
        .fetch_optional(pool)
        .await?
        .map(|r| SourceContext {
            book_slug: r.book_slug,
            book_title: r.book_title,
            node_slug: r.node_slug,
            node_label: r.node_label,
            language: r.language,
        })
    } else {
        sqlx::query_as!(
            SourceRow,
            r#"SELECT b.slug AS "book_slug!", COALESCE(bs.title_display, bs.title) AS "book_title!",
                      n.slug AS "node_slug!", n.label AS "node_label!",
                      b.language AS "language!"
               FROM sentences s
               JOIN books cur ON cur.id = s.book_id
               JOIN sentences src ON src.id = s.source_sentence_start_id
               JOIN books b ON b.id = src.book_id
               JOIN sources bs ON bs.id = b.source_id
               JOIN toc_nodes n ON n.id = src.node_id
               WHERE cur.slug = $1
                 AND s.sentence_number >= $2
                 AND s.sentence_number <= $3
               LIMIT 1"#,
            book_slug,
            start_number,
            end,
        )
        .fetch_optional(pool)
        .await?
        .map(|r| SourceContext {
            book_slug: r.book_slug,
            book_title: r.book_title,
            node_slug: r.node_slug,
            node_label: r.node_label,
            language: r.language,
        })
    };

    let (author_date, source_author_date) = passage_author_dates(pool, book_slug, node_slug).await;

    Ok(BatchSentenceResponseItem {
        author_date,
        source_author_date,
        book_slug: book_slug.to_string(),
        book_title: context.book_title,
        language: context.language,
        node_slug: node_slug.to_string(),
        node_label: context.node_label,
        parent_node_label: context.parent_node_label,
        source: source_context,
        citation,
        figure_html,
        figure_original_html,
        figure_number,
        sentences: rows
            .into_iter()
            .map(|r| SentenceData {
                id: r.id.to_string(),
                sentence_number: r.sentence_number.unwrap_or(0),
                html: r.html,
                original_html: r.original_html,
                speech_id: r.speech_id.map(|id| id.to_string()),
                speaker_html: r.speaker_html,
                speaker_original_html: r.speaker_original_html,
            })
            .collect(),
    })
}

#[cfg(test)]
mod bibliography_tests {
    use super::*;

    fn entry(
        place: Option<&str>,
        publisher: Option<&str>,
        sort_names: Vec<&str>,
    ) -> CitationSourceData {
        CitationSourceData {
            title: "Kritik der reinen Vernunft".to_string(),
            publication_year: Some(1911),
            original_year: None,
            original_year_circa: false,
            publisher: publisher.map(String::from),
            publication_place: place.map(String::from),
            edition: None,
            journal_name: None,
            volume: None,
            authors: vec!["Immanuel Kant".to_string()],
            author_sort_names: sort_names.into_iter().map(String::from).collect(),
            author_slot_suffix: None,
        }
    }

    #[test]
    fn place_and_publisher() {
        let e = entry(Some("Berlin"), Some("Georg Reimer"), vec!["Kant, Immanuel"]);
        assert_eq!(
            format_bibliography_entry(&e),
            "Kant, Immanuel. 1911. <em>Kritik der reinen Vernunft</em>. Berlin: Georg Reimer."
        );
    }

    #[test]
    fn publisher_only() {
        let e = entry(None, Some("Georg Reimer"), vec!["Kant, Immanuel"]);
        assert_eq!(
            format_bibliography_entry(&e),
            "Kant, Immanuel. 1911. <em>Kritik der reinen Vernunft</em>. Georg Reimer."
        );
    }

    #[test]
    fn place_only() {
        let e = entry(Some("Berlin"), None, vec!["Kant, Immanuel"]);
        assert_eq!(
            format_bibliography_entry(&e),
            "Kant, Immanuel. 1911. <em>Kritik der reinen Vernunft</em>. Berlin."
        );
    }

    #[test]
    fn neither_place_nor_publisher() {
        let e = entry(None, None, vec!["Kant, Immanuel"]);
        assert_eq!(
            format_bibliography_entry(&e),
            "Kant, Immanuel. 1911. <em>Kritik der reinen Vernunft</em>."
        );
    }

    #[test]
    fn anonymous_with_place_and_publisher() {
        let mut e = entry(Some("Berlin"), Some("Georg Reimer"), vec![]);
        e.authors.clear();
        assert_eq!(
            format_bibliography_entry(&e),
            "<em>Kritik der reinen Vernunft</em>. 1911. Berlin: Georg Reimer."
        );
    }

    #[test]
    fn reprint_year_form() {
        let mut e = entry(Some("Berlin"), Some("Georg Reimer"), vec!["Kant, Immanuel"]);
        e.original_year = Some(1787);
        assert_eq!(
            format_bibliography_entry(&e),
            "Kant, Immanuel. (1787) 1911. <em>Kritik der reinen Vernunft</em>. Berlin: Georg Reimer."
        );
    }

    #[test]
    fn bce_original_year_renders_era_not_a_negative() {
        // The column is a sortable integer, so the era exists only at the
        // point of display. Printing the raw i16 would give "(-375) 1905".
        let mut e = entry(Some("Oxford"), Some("Clarendon Press"), vec!["Plato"]);
        e.original_year = Some(-375);
        e.original_year_circa = true;
        assert_eq!(
            format_bibliography_entry(&e),
            "Plato. (ca. 375 BCE) 1911. <em>Kritik der reinen Vernunft</em>. Oxford: Clarendon Press."
        );
    }

    #[test]
    fn circa_is_independent_of_era() {
        assert_eq!(format_original_year(-375, true), "ca. 375 BCE");
        assert_eq!(format_original_year(-375, false), "375 BCE");
        assert_eq!(format_original_year(1787, true), "ca. 1787");
        assert_eq!(format_original_year(1787, false), "1787");
    }

    #[test]
    fn equal_original_year_uses_plain_form() {
        let mut e = entry(Some("Berlin"), Some("Georg Reimer"), vec!["Kant, Immanuel"]);
        e.original_year = Some(1911);
        assert_eq!(
            format_bibliography_entry(&e),
            "Kant, Immanuel. 1911. <em>Kritik der reinen Vernunft</em>. Berlin: Georg Reimer."
        );
    }

    fn journal_entry() -> CitationSourceData {
        CitationSourceData {
            title: "The Fixation of Belief".to_string(),
            publication_year: Some(1877),
            original_year: None,
            original_year_circa: false,
            publisher: None,
            publication_place: None,
            edition: None,
            journal_name: Some("Popular Science Monthly".to_string()),
            volume: Some("12".to_string()),
            authors: vec!["Charles Sanders Peirce".to_string()],
            author_sort_names: vec!["Peirce, Charles Sanders".to_string()],
            author_slot_suffix: None,
        }
    }

    #[test]
    fn journal_article_form() {
        assert_eq!(
            format_bibliography_entry(&journal_entry()),
            "Peirce, Charles Sanders. 1877. \u{201c}The Fixation of Belief.\u{201d} <em>Popular Science Monthly</em> 12."
        );
    }

    #[test]
    fn journal_article_without_volume() {
        let mut e = journal_entry();
        e.volume = None;
        assert_eq!(
            format_bibliography_entry(&e),
            "Peirce, Charles Sanders. 1877. \u{201c}The Fixation of Belief.\u{201d} <em>Popular Science Monthly</em>."
        );
    }

    #[test]
    fn anonymous_journal_article_leads_with_title() {
        let mut e = journal_entry();
        e.authors.clear();
        e.author_sort_names.clear();
        assert_eq!(
            format_bibliography_entry(&e),
            "\u{201c}The Fixation of Belief.\u{201d} 1877. <em>Popular Science Monthly</em> 12."
        );
    }

    #[test]
    fn journal_article_omits_publisher_apparatus() {
        let mut e = journal_entry();
        e.publisher = Some("Scholia Sodalitas".to_string());
        e.publication_place = Some("Oslo".to_string());
        e.edition = Some("2nd ed.".to_string());
        assert_eq!(
            format_bibliography_entry(&e),
            "Peirce, Charles Sanders. 1877. \u{201c}The Fixation of Belief.\u{201d} <em>Popular Science Monthly</em> 12."
        );
    }

    #[test]
    fn blank_journal_name_falls_back_to_book_form() {
        let mut e = journal_entry();
        e.journal_name = Some("  ".to_string());
        assert_eq!(
            format_bibliography_entry(&e),
            "Peirce, Charles Sanders. 1877. <em>The Fixation of Belief</em>."
        );
    }

    #[test]
    fn inline_citation_reprint_form() {
        let id = Uuid::nil();
        let mut map = HashMap::new();
        let mut e = entry(None, None, vec!["Kant, Immanuel"]);
        e.original_year = Some(1787);
        map.insert(id, e);

        let entries = vec![(id.to_string(), "B 132".to_string())];
        assert_eq!(
            format_inline_citation(&entries, &map),
            "(Kant [1787] 1911, B 132)"
        );
    }

    #[test]
    fn inline_citation_plain_form() {
        let id = Uuid::nil();
        let mut map = HashMap::new();
        map.insert(id, entry(None, None, vec!["Kant, Immanuel"]));

        let entries = vec![(id.to_string(), String::new())];
        assert_eq!(format_inline_citation(&entries, &map), "(Kant 1911)");
    }

    #[test]
    fn author_date_citation_has_no_parentheses() {
        let id = Uuid::nil();
        let mut map = HashMap::new();
        let mut e = entry(None, None, vec!["Kant, Immanuel"]);
        e.original_year = Some(1787);
        map.insert(id, e);

        let entries = vec![(id.to_string(), String::new())];
        assert_eq!(author_date_citation(&entries, &map), "Kant [1787] 1911");
    }

    fn slot_entry(names: &[(&str, &str)], suffix: Option<&str>) -> CitationSourceData {
        CitationSourceData {
            title: "The Science of Logic".to_string(),
            publication_year: Some(2010),
            original_year: None,
            original_year_circa: false,
            publisher: Some("Cambridge University Press".to_string()),
            publication_place: Some("Cambridge".to_string()),
            edition: None,
            journal_name: None,
            volume: None,
            authors: names.iter().map(|(n, _)| n.to_string()).collect(),
            author_sort_names: names.iter().map(|(_, s)| s.to_string()).collect(),
            author_slot_suffix: suffix.map(String::from),
        }
    }

    #[test]
    fn editor_fills_author_slot_with_ed_marker() {
        let e = slot_entry(
            &[("George Di Giovanni", "Di Giovanni, George")],
            Some("ed."),
        );
        assert_eq!(
            format_bibliography_entry(&e),
            "Di Giovanni, George, ed. 2010. <em>The Science of Logic</em>. Cambridge: Cambridge University Press."
        );
    }

    #[test]
    fn two_editors_use_eds_marker() {
        let e = slot_entry(
            &[
                ("George Di Giovanni", "Di Giovanni, George"),
                ("Henry Allison", "Allison, Henry"),
            ],
            Some("eds."),
        );
        assert_eq!(
            format_bibliography_entry(&e),
            "Di Giovanni, George, and Henry Allison, eds. 2010. <em>The Science of Logic</em>. Cambridge: Cambridge University Press."
        );
    }

    #[test]
    fn translator_fills_author_slot_with_trans_marker() {
        let e = slot_entry(
            &[("George Di Giovanni", "Di Giovanni, George")],
            Some("trans."),
        );
        assert_eq!(
            format_bibliography_entry(&e),
            "Di Giovanni, George, trans. 2010. <em>The Science of Logic</em>. Cambridge: Cambridge University Press."
        );
    }

    #[test]
    fn edition_renders_after_title() {
        let mut e = entry(Some("Berlin"), Some("Georg Reimer"), vec!["Kant, Immanuel"]);
        e.original_year = Some(1787);
        e.edition = Some("2. Auflage (B)".to_string());
        assert_eq!(
            format_bibliography_entry(&e),
            "Kant, Immanuel. (1787) 1911. <em>Kritik der reinen Vernunft</em>. 2. Auflage (B). Berlin: Georg Reimer."
        );
    }

    #[test]
    fn scholia_translation_form() {
        let e = CitationSourceData {
            title: "Critique of Pure Reason".to_string(),
            publication_year: Some(2026),
            original_year: Some(1787),
            original_year_circa: false,
            publisher: Some("Scholia Sodalitas".to_string()),
            publication_place: None,
            edition: None,
            journal_name: None,
            volume: None,
            authors: vec!["Immanuel Kant".to_string()],
            author_sort_names: vec!["Kant, Immanuel".to_string()],
            author_slot_suffix: None,
        };
        assert_eq!(
            format_bibliography_entry(&e),
            "Kant, Immanuel. (1787) 2026. <em>Critique of Pure Reason</em>. Scholia Sodalitas."
        );
    }

    #[test]
    fn inline_citation_slot_fallback_has_no_role_marker() {
        let id = Uuid::nil();
        let mut map = HashMap::new();
        map.insert(
            id,
            slot_entry(
                &[("George Di Giovanni", "Di Giovanni, George")],
                Some("ed."),
            ),
        );

        let entries = vec![(id.to_string(), "94".to_string())];
        // Inline surnames come from sort_name, so particle surnames
        // ("Di Giovanni") survive intact.
        assert_eq!(
            format_inline_citation(&entries, &map),
            "(Di Giovanni 2010, 94)"
        );
    }
}

#[cfg(test)]
mod quoted_layers_tests {
    use super::*;

    fn ids() -> (Uuid, Uuid) {
        (Uuid::from_u128(1), Uuid::from_u128(2))
    }

    #[test]
    fn quotation_data_attrs_encodes_attrs_and_records_ref() {
        let mut refs = Vec::new();
        let attrs = quotation_data_attrs(
            r#"book="kjv" node="john-1" mode="source" start=3 end=4"#,
            &mut refs,
        );
        assert_eq!(
            attrs,
            r#" data-quotation-book="kjv" data-quotation-node="john-1" data-quotation-mode="source" data-quotation-start="3" data-quotation-end="4""#
        );
        assert_eq!(
            refs,
            vec![QuotationRef {
                book_slug: "kjv".into(),
                node_slug: Some("john-1".into()),
                layers: QuotedLayers::Source,
            }]
        );
    }

    #[test]
    fn quotation_data_attrs_dedupes_refs() {
        let mut refs = Vec::new();
        quotation_data_attrs(r#"book="kjv" start=1"#, &mut refs);
        quotation_data_attrs(r#"book="kjv" start=2"#, &mut refs);
        assert_eq!(refs.len(), 1);
    }

    #[test]
    fn inline_quote_directive_becomes_one_ref_and_placeholder() {
        let re = crate::modules::writing::article_passage_references::db::inline_quotation_directive_regex();
        let md = r#"As :quote{book="kjv" start=1 mode="source"} says, and ::quotation{book="kjv" start=2}."#;
        let caps: Vec<_> = re.captures_iter(md).collect();
        assert_eq!(caps.len(), 1);
        let mut refs = Vec::new();
        quotation_data_attrs(&caps[0][1], &mut refs);
        assert_eq!(refs[0].layers, QuotedLayers::Source);
    }

    #[test]
    fn mode_parsing_defaults_to_translation() {
        assert_eq!(QuotedLayers::from_mode(None), QuotedLayers::Translation);
        assert_eq!(
            QuotedLayers::from_mode(Some("bogus")),
            QuotedLayers::Translation
        );
        assert_eq!(
            QuotedLayers::from_mode(Some("translation")),
            QuotedLayers::Translation
        );
        assert_eq!(
            QuotedLayers::from_mode(Some("source")),
            QuotedLayers::Source
        );
        assert_eq!(
            QuotedLayers::from_mode(Some("source+translation")),
            QuotedLayers::Both
        );
    }

    #[test]
    fn translation_mode_cites_only_the_translation() {
        let (translation, original) = ids();
        assert_eq!(
            QuotedLayers::Translation.cited_sources(translation, Some(original)),
            vec![translation]
        );
    }

    #[test]
    fn source_mode_cites_only_the_original() {
        let (translation, original) = ids();
        assert_eq!(
            QuotedLayers::Source.cited_sources(translation, Some(original)),
            vec![original]
        );
    }

    #[test]
    fn both_mode_cites_both() {
        let (translation, original) = ids();
        assert_eq!(
            QuotedLayers::Both.cited_sources(translation, Some(original)),
            vec![original, translation]
        );
    }

    #[test]
    fn untranslated_book_cites_itself_in_every_mode() {
        let (book, _) = ids();
        for layers in [
            QuotedLayers::Translation,
            QuotedLayers::Source,
            QuotedLayers::Both,
        ] {
            assert_eq!(layers.cited_sources(book, None), vec![book]);
        }
    }
}

#[cfg(test)]
mod figure_directive_tests {
    use super::figure_directive_data_attrs;

    const VALID_SRC: &str =
        "/media/articles/0a1b2c3d-4e5f-6071-8293-a4b5c6d7e8f9/0123456789abcdef.webp";

    #[test]
    fn valid_directive_yields_data_attrs() {
        let attrs = format!(
            r#"src="{VALID_SRC}" alt="A diagram" caption="Fig. 1" width="800" height="600""#
        );
        let out = figure_directive_data_attrs(&attrs).expect("valid src accepted");
        assert!(out.contains(&format!(r#"data-figure-src="{VALID_SRC}""#)));
        assert!(out.contains(r#"data-figure-alt="A diagram""#));
        assert!(out.contains(r#"data-figure-caption="Fig. 1""#));
        assert!(out.contains(r#"data-figure-width="800""#));
        assert!(out.contains(r#"data-figure-height="600""#));
    }

    #[test]
    fn unquoted_numeric_attrs_accepted() {
        let attrs = format!(r#"src="{VALID_SRC}" width=800 height=600"#);
        let out = figure_directive_data_attrs(&attrs).expect("valid src accepted");
        assert!(out.contains(r#"data-figure-width="800""#));
        assert!(out.contains(r#"data-figure-height="600""#));
    }

    #[test]
    fn external_src_dropped() {
        assert!(figure_directive_data_attrs(r#"src="https://evil.example/x.webp""#).is_none());
    }

    #[test]
    fn traversal_src_dropped() {
        assert!(
            figure_directive_data_attrs(
                r#"src="/media/articles/../secrets/0123456789abcdef.webp""#
            )
            .is_none()
        );
        assert!(
            figure_directive_data_attrs(r#"src="/media/articles/u/0123456789abcdef.webp.svg""#)
                .is_none()
        );
    }

    #[test]
    fn missing_src_dropped() {
        assert!(figure_directive_data_attrs(r#"alt="x" caption="y""#).is_none());
    }

    #[test]
    fn unknown_keys_ignored() {
        let attrs = format!(r#"src="{VALID_SRC}" onclick="alert(1)""#);
        let out = figure_directive_data_attrs(&attrs).expect("valid src accepted");
        assert!(!out.contains("onclick"));
        assert!(!out.contains("alert"));
    }
}
