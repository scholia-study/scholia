-- Separates the blog from article series. A blog-kind series lives at
-- /blogs, and its members drop out of every /articles surface (landing
-- list, series directory, author profiles). There is exactly one blog,
-- so a partial unique index guards that.

CREATE TYPE series_kind AS ENUM ('series', 'blog');

ALTER TABLE series ADD COLUMN kind series_kind NOT NULL DEFAULT 'series';

CREATE UNIQUE INDEX idx_series_single_blog ON series (kind) WHERE kind = 'blog';

UPDATE series SET kind = 'blog' WHERE slug = 'scholia-blog';

-- Blog membership decides an article's home (/blogs vs /articles); one
-- definition for every query that filters or links by it.
CREATE FUNCTION article_is_blog_post(article UUID) RETURNS BOOLEAN
LANGUAGE sql STABLE AS $$
    SELECT EXISTS (
        SELECT 1 FROM series_articles sa
        JOIN series s ON s.id = sa.series_id
        WHERE sa.article_id = article AND s.kind = 'blog'
    )
$$;
