import { Link } from "@tanstack/react-router";
import type { ArticleSeriesContext } from "../../../api/model";

/** "Part of ‹Series›" lines under an article's header. */
export function SeriesStrip({ series }: { series: ArticleSeriesContext[] }) {
    if (series.length === 0) return null;
    return (
        <div className="mb-8 space-y-1">
            {series.map((s) => (
                <p key={s.slug} className="text-sm text-stone-500">
                    Part of <SeriesLink series={s} />
                </p>
            ))}
        </div>
    );
}

export function SeriesLink({
    series,
    className = "text-stone-700 no-underline hover:underline",
}: {
    series: ArticleSeriesContext;
    className?: string;
}) {
    return series.kind === "blog" ? (
        <Link to="/blogs" className={className}>
            {series.name}
        </Link>
    ) : (
        <Link
            to="/articles/series/$slug"
            params={{ slug: series.slug }}
            className={className}
        >
            {series.name}
        </Link>
    );
}
