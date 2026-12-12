import { Chip } from "@mui/material";
import type { QueryClient } from "@tanstack/react-query";
import { Link, notFound } from "@tanstack/react-router";
import type { Element } from "html-react-parser";
import {
    getGetPublishedArticleSuspenseQueryOptions,
    useGetPublishedArticleSuspense,
} from "../../../api/articles/articles";
import { FetchError } from "../../../api/fetcher";
import type { ArticleDetailResponse } from "../../../api/model";
import { useAuth } from "../../../hooks/useAuth";
import {
    ArticleQuotationCard,
    ArticleSentences,
    InlineQuotation,
    inlineQuotationPropsFromAttribs,
    QuotationCard,
    quotationCardPropsFromAttribs,
} from "../../quotation";
import {
    articleJsonLd,
    breadcrumbJsonLd,
    metaDescription,
    SEO_COPY,
    seoHead,
    stripHtml,
} from "../../seo";
import { SeriesPrevNext, SeriesStrip } from "../../series";
import { ArticleQuotingToggle } from "./ArticleQuotingToggle";
import { EditorialLabelChips } from "./EditorialLabelChips";
import { EditorialLabelManager } from "./EditorialLabelManager";

/** Primes the article query and returns the scalars `head()` needs.
 * Blog posts live only under `/blogs` and other articles only under
 * `/articles`: the wrong section is a 404, like a missing article. */
export async function loadPublishedArticle(
    queryClient: QueryClient,
    slug: string,
    blogPost: boolean,
) {
    let article: ArticleDetailResponse;
    try {
        const res = await queryClient.ensureQueryData(
            getGetPublishedArticleSuspenseQueryOptions(slug),
        );
        article = res.data;
    } catch (err) {
        if (err instanceof FetchError && err.status === 404) {
            throw notFound();
        }
        throw err;
    }
    if (article.blog_post !== blogPost) throw notFound();
    return {
        title: article.title,
        description: article.description
            ? metaDescription(article.description)
            : metaDescription(stripHtml(article.html)),
        archived: article.status === "archived",
        authorName: article.author_display_name,
        authorHandle: article.author_handle ?? null,
        publishedAt: article.published_at ?? null,
        updatedAt: article.updated_at,
    };
}

type PublishedArticleHeadData = Awaited<
    ReturnType<typeof loadPublishedArticle>
>;

export function publishedArticleHead(
    data: PublishedArticleHeadData,
    path: string,
    section: { name: string; path: string },
) {
    return seoHead({
        title: SEO_COPY.article.title(data.title),
        description: data.description,
        path,
        ogType: "article",
        noindex: data.archived,
        jsonLd: [
            articleJsonLd(
                {
                    title: data.title,
                    description: data.description,
                    authorName: data.authorName,
                    authorPath: data.authorHandle
                        ? `/users/${data.authorHandle}`
                        : null,
                    publishedAt: data.publishedAt,
                    updatedAt: data.updatedAt,
                },
                path,
            ),
            breadcrumbJsonLd([section, { name: data.title, path }]),
        ],
    });
}

function replaceEmbed(domNode: Element) {
    // Figure embeds never reach this callback — ArticleSentences renders
    // them itself so they participate in click-to-quote.

    // Article quotation embed (check first — "article-quotation-embed"
    // also matches "quotation-embed" via substring)
    if (domNode.attribs?.class?.includes("article-quotation-embed")) {
        const id = domNode.attribs["data-article-quotation-id"];
        if (id) {
            return <ArticleQuotationCard id={id} />;
        }
        return undefined;
    }

    // Book quotation embed
    if (domNode.attribs?.class?.includes("quotation-embed")) {
        return (
            <QuotationCard
                {...quotationCardPropsFromAttribs(domNode.attribs)}
            />
        );
    }

    if (domNode.attribs?.class?.split(/\s+/).includes("quotation-inline")) {
        return (
            <InlineQuotation
                {...inlineQuotationPropsFromAttribs(domNode.attribs)}
            />
        );
    }

    return undefined;
}

/**
 * A published article's page body, shared by `/articles/$slug` and
 * `/blogs/$slug`. Blog posts keep topic and label chips out of view
 * (or unclickable): those link into `/articles` filters, which never
 * list a blog post.
 */
export function PublishedArticle({ slug }: { slug: string }) {
    const { data: articleData } = useGetPublishedArticleSuspense(slug);
    const article = articleData.data;
    const blogPost = article.blog_post;
    const { hasPermission } = useAuth();
    const canManageLabels = hasPermission("article_labels_manage");
    const canManageQuoting = hasPermission("articles_quoting_manage");
    const showLabels =
        (article.labels.length > 0 || canManageLabels) &&
        article.status === "published";

    return (
        <div className="flex-1 bg-white">
            <div className="max-w-3xl mx-auto px-8 py-16">
                {/* Header */}
                <header className="mb-8">
                    <h1 className="text-3xl font-bold text-stone-900 mb-3">
                        {article.title}
                    </h1>
                    {(showLabels || canManageQuoting) && (
                        <div className="flex flex-wrap items-center gap-1.5 mb-3">
                            {showLabels && (
                                <>
                                    <EditorialLabelChips
                                        labels={article.labels}
                                        clickable={!blogPost}
                                    />
                                    {canManageLabels && (
                                        <EditorialLabelManager
                                            articleSlug={article.slug}
                                            appliedLabels={article.labels}
                                        />
                                    )}
                                </>
                            )}
                            {canManageQuoting && (
                                <ArticleQuotingToggle
                                    articleSlug={article.slug}
                                    quotingDisabled={article.quoting_disabled}
                                />
                            )}
                        </div>
                    )}
                    {article.description && (
                        <p className="text-lg text-stone-500 mb-4">
                            {article.description}
                        </p>
                    )}
                    <div className="flex items-center gap-2 text-sm text-stone-400 flex-wrap">
                        {article.author_handle ? (
                            <Link
                                to="/users/$handle"
                                params={{ handle: article.author_handle }}
                                className="text-stone-600 hover:underline no-underline"
                            >
                                {article.author_display_name}
                            </Link>
                        ) : (
                            <Link
                                to="/users/by-id/$id"
                                params={{ id: article.author_user_id }}
                                className="text-stone-600 hover:underline no-underline"
                            >
                                {article.author_display_name}
                            </Link>
                        )}
                        {article.published_at && (
                            <>
                                <span>&middot;</span>
                                <span>
                                    {new Date(
                                        article.published_at,
                                    ).toLocaleDateString(undefined, {
                                        month: "long",
                                        day: "numeric",
                                        year: "numeric",
                                    })}
                                </span>
                            </>
                        )}
                        {article.updated_at !== article.published_at && (
                            <>
                                <span>&middot;</span>
                                <span>
                                    Updated{" "}
                                    {new Date(
                                        article.updated_at,
                                    ).toLocaleDateString(undefined, {
                                        month: "long",
                                        day: "numeric",
                                        year: "numeric",
                                    })}
                                </span>
                            </>
                        )}
                    </div>
                    {!blogPost && article.topics.length > 0 && (
                        <div className="flex gap-1.5 mt-3">
                            {article.topics.map((t) => (
                                <Link
                                    key={t.id}
                                    to="/articles"
                                    search={{ topic_slug: t.slug }}
                                >
                                    <Chip
                                        label={t.name}
                                        size="small"
                                        variant="outlined"
                                        sx={{ fontSize: "0.75rem" }}
                                    />
                                </Link>
                            ))}
                        </div>
                    )}
                    {article.status === "archived" && (
                        <div className="mt-4 px-3 py-2 bg-stone-100 rounded text-sm text-stone-500">
                            This article has been archived by the author.
                        </div>
                    )}
                </header>

                <SeriesStrip series={article.series ?? []} />

                {/* Article body with clickable sentences */}
                <div className="prose prose-stone max-w-none">
                    <ArticleSentences
                        html={article.html}
                        articleId={article.id}
                        replaceEmbed={replaceEmbed}
                        disabled={
                            article.status === "archived" ||
                            article.quoting_disabled
                        }
                    />
                </div>

                <SeriesPrevNext series={article.series ?? []} />
            </div>
        </div>
    );
}
