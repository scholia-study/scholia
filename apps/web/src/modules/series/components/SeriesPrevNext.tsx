import { Link } from "@tanstack/react-router";
import type { ArticleSeriesContext, SeriesNeighbor } from "../../../api/model";
import { SeriesLink } from "./SeriesStrip";

/** Prev/next navigation after an article's body, one block per series
 * with at least one published neighbor. Direction follows series
 * position order (position 1 first). */
export function SeriesPrevNext({ series }: { series: ArticleSeriesContext[] }) {
    const withNeighbors = series.filter((s) => s.prev || s.next);
    if (withNeighbors.length === 0) return null;
    return (
        <div className="mt-12 space-y-6">
            {withNeighbors.map((s) => (
                <nav
                    key={s.slug}
                    aria-label={`More in ${s.name}`}
                    className="border-t border-stone-200 pt-4"
                >
                    <p className="text-xs uppercase tracking-wide text-stone-400 mb-2">
                        <SeriesLink
                            series={s}
                            className="text-stone-400 no-underline hover:text-stone-600 hover:underline"
                        />
                    </p>
                    <div className="flex justify-between gap-6 text-sm">
                        {s.prev ? (
                            <NeighborLink
                                kind={s.kind}
                                neighbor={s.prev}
                                className="text-stone-600 no-underline hover:underline"
                            >
                                ← {s.prev.title}
                            </NeighborLink>
                        ) : (
                            <span />
                        )}
                        {s.next ? (
                            <NeighborLink
                                kind={s.kind}
                                neighbor={s.next}
                                className="text-right text-stone-600 no-underline hover:underline"
                            >
                                {s.next.title} →
                            </NeighborLink>
                        ) : (
                            <span />
                        )}
                    </div>
                </nav>
            ))}
        </div>
    );
}

/** A blog post's neighbors are blog posts (blog membership is exclusive). */
function NeighborLink({
    kind,
    neighbor,
    className,
    children,
}: {
    kind: ArticleSeriesContext["kind"];
    neighbor: SeriesNeighbor;
    className: string;
    children: React.ReactNode;
}) {
    return (
        <Link
            to={kind === "blog" ? "/blogs/$slug" : "/articles/$slug"}
            params={{ slug: neighbor.slug }}
            className={className}
        >
            {children}
        </Link>
    );
}
