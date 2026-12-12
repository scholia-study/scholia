import { Link } from "@tanstack/react-router";
import type { EditorialLabelResponse } from "#/api/model";
import { OrnateTag } from "#/components/OrnateTag";

/**
 * Tone per label slug; any label not listed falls back to stone, so newly
 * seeded labels stay visible without a UI change.
 */
const LABEL_TONE: Record<string, string> = {
    featured: "border-amber-700/40 bg-amber-50/70 text-amber-800",
    "high-quality":
        "border-emerald-800/30 bg-emerald-50/60 text-emerald-900 dark:border-emerald-400/30 dark:bg-emerald-950/40 dark:text-emerald-300",
    imprimatur:
        "border-red-900/30 bg-red-50/60 text-red-900 dark:border-red-400/30 dark:bg-red-950/40 dark:text-red-300",
};
const DEFAULT_TONE = "border-stone-400/50 bg-stone-50 text-stone-600";

interface EditorialLabelChipsProps {
    labels: EditorialLabelResponse[];
    /**
     * When true, each label links to `/articles?label_slug=<slug>` so readers
     * can drill into the filtered listing.
     */
    clickable?: boolean;
}

/** Renders the editorial-label row for an article. Returns null on empty. */
export function EditorialLabelChips({
    labels,
    clickable = true,
}: EditorialLabelChipsProps) {
    if (labels.length === 0) return null;
    return (
        <div className="flex flex-wrap items-center gap-1.5">
            {labels.map((l) => {
                const tag = (
                    <OrnateTag tone={LABEL_TONE[l.slug] ?? DEFAULT_TONE}>
                        {l.name}
                    </OrnateTag>
                );
                if (!clickable) {
                    return <span key={l.id}>{tag}</span>;
                }
                return (
                    <Link
                        key={l.id}
                        to="/articles"
                        search={{ label_slug: l.slug }}
                        className="transition-opacity hover:opacity-75"
                    >
                        {tag}
                    </Link>
                );
            })}
        </div>
    );
}
