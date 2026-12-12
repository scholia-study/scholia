import { Paper } from "@mui/material";
import { Link } from "@tanstack/react-router";
import type { ArticleResponse } from "#/api/model";
import { EditorialLabelChips } from "./EditorialLabelChips";

interface ArticleCardProps {
    article: ArticleResponse;
    /**
     * Render the author name in the meta row. Default `true`. Set
     * `false` on contexts where the author is implicit (e.g. on the
     * user's own public profile page).
     */
    showAuthor?: boolean;
    /** The article is a blog post: link into `/blogs` instead. */
    blogPost?: boolean;
}

/**
 * Shared article preview card. Used in the public articles listing
 * and on the public user profile. Square-edged Paper with elevation
 * on hover; meta row holds author (optional) · date · topics.
 */
export function ArticleCard({
    article,
    showAuthor = true,
    blogPost = false,
}: ArticleCardProps) {
    const metaParts: Array<{ key: string; node: React.ReactNode }> = [];
    if (showAuthor) {
        metaParts.push({
            key: "author",
            node: <span>{article.author_display_name}</span>,
        });
    }
    if (article.published_at) {
        metaParts.push({
            key: "date",
            node: (
                <span>
                    {new Date(article.published_at).toLocaleDateString(
                        undefined,
                        { month: "long", day: "numeric", year: "numeric" },
                    )}
                </span>
            ),
        });
    }
    for (const t of article.topics) {
        metaParts.push({
            key: `topic-${t.id}`,
            node: <span>{t.name}</span>,
        });
    }

    return (
        <Link
            to={blogPost ? "/blogs/$slug" : "/articles/$slug"}
            params={{ slug: article.slug }}
            className="block group"
        >
            <Paper
                component="article"
                square
                elevation={2}
                sx={{
                    position: "relative",
                    px: 5,
                    py: 3.5,
                    transition: "box-shadow 0.15s",
                    "&:hover": {
                        boxShadow:
                            "3px 5px 10px -1px rgba(0,0,0,0.16), 2px 2px 3px 0 rgba(0,0,0,0.10)",
                    },
                }}
            >
                <span
                    aria-hidden
                    className="pointer-events-none absolute inset-1.5 border border-stone-200 transition-colors group-hover:border-amber-800/30"
                />
                <CornerFlourish className="top-1 left-1" />
                <CornerFlourish className="top-1 right-1 -scale-x-100" />
                <CornerFlourish className="bottom-1 left-1 -scale-y-100" />
                <CornerFlourish className="bottom-1 right-1 -scale-100" />
                <div className="flex items-start justify-between gap-x-4 gap-y-1 flex-wrap mb-1.5">
                    <h2 className="text-lg font-semibold text-stone-900">
                        {article.title}
                    </h2>
                    {article.labels.length > 0 && (
                        <div className="mt-0.5">
                            <EditorialLabelChips
                                labels={article.labels}
                                clickable={false}
                            />
                        </div>
                    )}
                </div>
                {article.description && (
                    <p className="text-sm text-stone-500 line-clamp-2">
                        {article.description}
                    </p>
                )}
                {metaParts.length > 0 && (
                    <>
                        <div
                            aria-hidden
                            className="flex items-center gap-2 my-3 text-amber-800/40"
                        >
                            <span className="h-px w-8 bg-current" />
                            <span className="size-1 rotate-45 bg-current" />
                            <span className="h-px w-8 bg-current" />
                        </div>
                        <div className="flex items-center gap-2 text-sm text-stone-400 flex-wrap tracking-wide [font-variant-caps:all-small-caps]">
                            {metaParts.map((part, i) => (
                                <span key={part.key} className="contents">
                                    {i > 0 ? <span>&middot;</span> : null}
                                    {part.node}
                                </span>
                            ))}
                        </div>
                    </>
                )}
            </Paper>
        </Link>
    );
}

/** Top-left corner piece of the card's inner frame; the other corners
 * mirror it. Its outer edges sit on the frame line. */
function CornerFlourish({ className }: { className: string }) {
    return (
        <svg
            aria-hidden="true"
            viewBox="0 0 32 32"
            className={`pointer-events-none absolute size-8 text-amber-800/55 transition-colors group-hover:text-amber-800/80 ${className}`}
            fill="none"
            stroke="currentColor"
            strokeWidth="1"
            strokeLinecap="round"
        >
            <path d="M2.5 30 V2.5 H30" strokeWidth="1.25" />
            <path d="M5.5 17 V5.5 H17" />
            <path d="M17 5.5 C23.5 5.5 26 9 23.5 11.5 C21.5 13.5 18.5 11.5 20 9.5 C20.8 8.5 22 9 21.8 10" />
            <path d="M5.5 17 C5.5 23.5 9 26 11.5 23.5 C13.5 21.5 11.5 18.5 9.5 20 C8.5 20.8 9 22 10 21.8" />
            <path
                d="M8.5 8.5 Q15.5 9.5 16.5 16.5 Q9.5 15.5 8.5 8.5 Z"
                fill="currentColor"
                fillOpacity="0.35"
            />
            <circle cx="19" cy="19" r="1.1" fill="currentColor" stroke="none" />
        </svg>
    );
}
