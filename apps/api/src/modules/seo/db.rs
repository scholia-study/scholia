use sqlx::PgPool;
use time::OffsetDateTime;

use crate::system::error::AppError;

pub struct SitemapEntry {
    pub slug: String,
    pub lastmod: OffsetDateTime,
}

/// One entry per book: slug + the latest change across the book row and
/// its TOC nodes. Drives the sitemap index.
pub async fn book_entries(pool: &PgPool) -> Result<Vec<SitemapEntry>, AppError> {
    let rows = sqlx::query_as!(
        SitemapEntry,
        r#"SELECT
               b.slug,
               GREATEST(b.updated_at, MAX(tn.updated_at)) AS "lastmod!"
           FROM books b
           LEFT JOIN toc_nodes tn ON tn.book_id = b.id
           GROUP BY b.id, b.slug, b.updated_at
           ORDER BY b.slug"#,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn book_lastmod(
    pool: &PgPool,
    book_slug: &str,
) -> Result<Option<OffsetDateTime>, AppError> {
    let row = sqlx::query_scalar!(
        r#"SELECT
               GREATEST(b.updated_at, MAX(tn.updated_at)) AS "lastmod!"
           FROM books b
           LEFT JOIN toc_nodes tn ON tn.book_id = b.id
           WHERE b.slug = $1
           GROUP BY b.id, b.updated_at"#,
        book_slug,
    )
    .fetch_optional(pool)
    .await?;
    Ok(row)
}

/// TOC nodes of a book that are canonical pages, in reading order: those with
/// a block other than their heading. A heading-only container renders as its
/// first child's page and declares that page canonical, so it is left out
/// (stricter than the TOC's `has_content`, which keeps it clickable).
pub async fn content_node_entries(
    pool: &PgPool,
    book_slug: &str,
) -> Result<Vec<SitemapEntry>, AppError> {
    let rows = sqlx::query_as!(
        SitemapEntry,
        r#"SELECT tn.slug, tn.updated_at AS "lastmod"
           FROM toc_nodes tn
           JOIN books b ON b.id = tn.book_id
           WHERE b.slug = $1
             AND EXISTS (SELECT 1 FROM content_blocks cb
                         WHERE cb.node_id = tn.id AND cb.block_type <> 'heading')
           ORDER BY tn.sort_order"#,
        book_slug,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// Published articles split by where they live: `/blogs/<slug>` for blog
/// posts, `/articles/<slug>` for everything else.
pub async fn published_article_entries(
    pool: &PgPool,
    blog_posts: bool,
) -> Result<Vec<SitemapEntry>, AppError> {
    let rows = sqlx::query_as!(
        SitemapEntry,
        r#"SELECT a.slug, GREATEST(a.updated_at, a.published_at) AS "lastmod!"
           FROM articles a
           WHERE a.status = 'published'
             AND article_is_blog_post(a.id) = $1
           ORDER BY a.published_at DESC"#,
        blog_posts,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// All article-series pages (the blog is `/blogs`, a static page).
/// `updated_at` is bumped on every membership change, so it doubles as a
/// faithful lastmod.
pub async fn series_entries(pool: &PgPool) -> Result<Vec<SitemapEntry>, AppError> {
    let rows = sqlx::query_as!(
        SitemapEntry,
        r#"SELECT slug, updated_at AS "lastmod"
           FROM series
           WHERE kind = 'series'
           ORDER BY slug"#,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// Profiles worth indexing: users with a handle and at least one
/// published non-blog article (the profile route noindexes everyone
/// else; blog posts are not listed on profiles).
pub async fn author_entries(pool: &PgPool) -> Result<Vec<SitemapEntry>, AppError> {
    let rows = sqlx::query_as!(
        SitemapEntry,
        r#"SELECT u.handle AS "slug!", u.updated_at AS "lastmod"
           FROM users u
           WHERE u.handle IS NOT NULL
             AND EXISTS (
                 SELECT 1 FROM articles a
                 WHERE a.user_id = u.id AND a.status = 'published'
                   AND NOT article_is_blog_post(a.id)
             )
           ORDER BY u.handle"#,
    )
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
