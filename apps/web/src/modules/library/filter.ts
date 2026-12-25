// One filter over the library, read by the shelf and the catalogue alike.
// An author's works are filtered one by one; a work shown under its own
// heading (a compilation such as the Bible) stands or falls whole.

import type { LibraryGroup, LibraryWork } from "../../api/model";
import { type Era, eraOf, genreOf, type WorkGenre } from "../../genre";

export interface LibraryFilter {
    query: string;
    genres: ReadonlySet<WorkGenre>;
    eras: ReadonlySet<Era>;
}

export const NO_FILTER: LibraryFilter = {
    query: "",
    genres: new Set(),
    eras: new Set(),
};

export function isFiltering(filter: LibraryFilter): boolean {
    return (
        filter.query.trim() !== "" ||
        filter.genres.size > 0 ||
        filter.eras.size > 0
    );
}

/** Case and accents fall away, so "hegel" finds Hegel and "phanomenologie" Phänomenologie. */
function fold(text: string): string {
    return text.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase();
}

/** Finds every word of the query somewhere among the fields. */
export function textMatcher(query: string) {
    const terms = fold(query).split(/\s+/).filter(Boolean);
    return (...fields: (string | null | undefined)[]) => {
        const haystack = fold(fields.filter(Boolean).join(" "));
        return terms.every((term) => haystack.includes(term));
    };
}

function workEra(work: LibraryWork): Era | null {
    return work.publication_year == null ? null : eraOf(work.publication_year);
}

export function filterLibrary(
    groups: LibraryGroup[],
    filter: LibraryFilter,
): LibraryGroup[] {
    if (!isFiltering(filter)) return groups;
    const matchesText = textMatcher(filter.query);

    return groups.flatMap((group) => {
        if (filter.genres.size > 0) {
            if (!filter.genres.has(genreOf(group.primary_label))) return [];
        }

        if (group.primary_kind === "self") {
            // Undated as a whole: a compilation's parts carry the years of
            // their translations, not of the work.
            if (filter.eras.size > 0) return [];
            const found = matchesText(
                group.primary_label,
                ...group.books.map((work) => work.title),
                ...group.book_pills.map((pill) => pill.label),
            );
            return found ? [group] : [];
        }

        const books = group.books.filter((work) => {
            const era = workEra(work);
            if (filter.eras.size > 0 && (!era || !filter.eras.has(era))) {
                return false;
            }
            return matchesText(
                group.primary_label,
                work.title,
                work.short_title,
                ...work.co_authors,
            );
        });
        return books.length > 0 ? [{ ...group, books }] : [];
    });
}

export interface FilterOptions {
    genres: WorkGenre[];
    eras: Era[];
}

/** The genres and eras the library holds, in display order. */
export function filterOptions(groups: LibraryGroup[]): FilterOptions {
    return optionsAmong(
        groups.map((g) => genreOf(g.primary_label)),
        groups
            .filter((g) => g.primary_kind !== "self")
            .flatMap((g) => g.books.map(workEra))
            .filter((era): era is Era => era != null),
    );
}

/** Each genre and era once, in display order. */
export function optionsAmong(genres: WorkGenre[], eras: Era[]): FilterOptions {
    return {
        genres: GENRE_ORDER.filter((genre) => genres.includes(genre)),
        eras: ERA_ORDER.filter((era) => eras.includes(era)),
    };
}

const GENRE_ORDER: WorkGenre[] = [
    "philosophy",
    "poetry",
    "drama",
    "science",
    "mathematics",
    "scripture",
    "unclassified",
];

const ERA_ORDER: Era[] = [
    "ancient",
    "medieval",
    "earlyModern",
    "modern",
    "lateModern",
];

export const GENRE_LABELS: Record<WorkGenre, string> = {
    philosophy: "Philosophy",
    poetry: "Poetry",
    drama: "Drama",
    science: "Science",
    mathematics: "Mathematics",
    scripture: "Scripture",
    unclassified: "Other",
};

/** The bounds `eraOf` draws. */
export const ERA_LABELS: Record<Era, string> = {
    ancient: "Antiquity",
    medieval: "Middle Ages",
    earlyModern: "1450–1800",
    modern: "1800–1850",
    lateModern: "1850–",
};
