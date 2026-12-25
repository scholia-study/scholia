// The filters over the reference graph. Undated works are the ground the
// lineage chart stands on, so they always stay; a commentary stays for as long as
// it refers to a work that does.

import type {
    ReferenceGraphResponse,
    ReferenceGraphWork,
} from "../../api/model";
import { eraOf, genreOf } from "../../genre";
import {
    isFiltering,
    type LibraryFilter,
    optionsAmong,
    textMatcher,
} from "../library";
import type { ShelfFilter } from "./shelf";

const genreOfWork = (work: ReferenceGraphWork) =>
    genreOf(work.author ?? "", work.book_slug ?? undefined);

export function filterableWorks(
    data: ReferenceGraphResponse,
): ReferenceGraphWork[] {
    return data.works.filter((work) => work.book_slug && work.year != null);
}

export function filterReferences(
    data: ReferenceGraphResponse,
    filter: LibraryFilter,
): ReferenceGraphResponse {
    if (!isFiltering(filter)) return data;
    const matchesText = textMatcher(filter.query);
    const hidden = new Set(
        filterableWorks(data)
            .filter(
                (work) =>
                    (filter.genres.size > 0 &&
                        !filter.genres.has(genreOfWork(work))) ||
                    (filter.eras.size > 0 &&
                        !filter.eras.has(eraOf(work.year))) ||
                    !matchesText(work.author, work.title, work.short_title),
            )
            .map((work) => work.work_id),
    );
    const edges = data.edges.filter(
        (edge) =>
            !hidden.has(edge.citing_work_id) && !hidden.has(edge.cited_work_id),
    );
    const citingIds = new Set(edges.map((edge) => edge.citing_work_id));
    const works = data.works.filter((work) =>
        work.book_slug
            ? !hidden.has(work.work_id)
            : citingIds.has(work.work_id),
    );
    return { ...data, works, edges };
}

/** Leaves only the chosen commentaries; hosted works all stay. */
export function filterSources(
    data: ReferenceGraphResponse,
    chosen: ShelfFilter[],
): ReferenceGraphResponse {
    if (chosen.length === 0) return data;
    const works = data.works.filter(
        (work) =>
            work.book_slug ||
            chosen.some(
                ({ type, value }) =>
                    value === (type === "author" ? work.author : work.work_id),
            ),
    );
    const ids = new Set(works.map((work) => work.work_id));
    const edges = data.edges.filter(
        (edge) => ids.has(edge.citing_work_id) && ids.has(edge.cited_work_id),
    );
    return { ...data, works, edges };
}

export function referenceFilterOptions(data: ReferenceGraphResponse) {
    const works = filterableWorks(data);
    return optionsAmong(
        works.map(genreOfWork),
        works.map((work) => eraOf(work.year)),
    );
}
