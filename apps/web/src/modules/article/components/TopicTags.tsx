import { Link } from "@tanstack/react-router";
import type { TopicResponse } from "#/api/model";

/** An article's topics as plain tags, each linking to the filtered list. */
export function TopicTags({ topics }: { topics: TopicResponse[] }) {
    if (topics.length === 0) return null;
    return (
        <div className="flex flex-wrap gap-1.5">
            {topics.map((t) => (
                <Link
                    key={t.id}
                    to="/articles"
                    search={{ topic_slug: t.slug }}
                    className="border border-stone-300 px-2 py-px text-sm leading-snug tracking-wider text-stone-500 [font-variant-caps:all-small-caps] transition-colors hover:border-stone-500 hover:text-stone-800"
                >
                    {t.name}
                </Link>
            ))}
        </div>
    );
}
