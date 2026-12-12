import { Link } from "@tanstack/react-router";
import type { EditorialLabelResponse } from "#/api/model";

/**
 * Tone per label slug; any label not listed falls back to stone, so newly
 * seeded labels stay visible without a UI change.
 */
const LABEL_TONE: Record<string, string> = {
    featured: "border-amber-700/40 bg-amber-50/70 text-amber-800",
    "high-quality": "border-emerald-800/30 bg-emerald-50/60 text-emerald-900",
    imprimatur: "border-red-900/30 bg-red-50/60 text-red-900",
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
                    <span
                        className={`relative inline-flex items-center border px-2.5 py-px text-sm leading-snug tracking-wider [font-variant-caps:all-small-caps] ${LABEL_TONE[l.slug] ?? DEFAULT_TONE}`}
                    >
                        <TagCorner className="-top-px -left-px border-t border-l" />
                        <TagCorner className="-top-px -right-px border-t border-r" />
                        <TagCorner className="-bottom-px -left-px border-b border-l" />
                        <TagCorner className="-bottom-px -right-px border-b border-r" />
                        {l.name}
                    </span>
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

/** One corner bracket on a tag's frame, echoing the card's corner pieces. */
function TagCorner({ className }: { className: string }) {
    return (
        <span
            aria-hidden="true"
            className={`pointer-events-none absolute size-2 border-current ${className}`}
        />
    );
}
