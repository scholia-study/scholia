import type {
    ReferenceGraphResponse,
    ReferenceGraphWork,
    ResourceType,
} from "../../api/model";
import {
    accentFor,
    eraOf,
    GENRE_RAMPS,
    genreOf,
    type WorkGenre,
} from "../../genre";

export type ReferenceCounts = Record<ResourceType, number>;

/** A work, or one part of a compilation the reader has opened up. */
export interface ExplorerNode {
    id: string;
    workId: string;
    title: string;
    label: string;
    author?: string;
    year?: number;
    yearCirca: boolean;
    genre: WorkGenre;
    color: string;
    /** Absent for external sources, which have nothing to open. */
    bookSlug?: string;
    partSlug?: string;
    partOf?: string;
    external: boolean;
    expandable: boolean;
    /** References this node makes, and references made to it. */
    refersTo: number;
    referencedBy: number;
}

export interface ExplorerLink {
    id: string;
    citingId: string;
    citedId: string;
    counts: ReferenceCounts;
    total: number;
}

export interface ExplorerGraph {
    nodes: Map<string, ExplorerNode>;
    links: Map<string, ExplorerLink>;
}

export interface GraphOptions {
    /** Compilations shown as their parts instead of as one work. */
    expandedWorkIds: ReadonlySet<string>;
    showExternal: boolean;
}

export function nodeWeight(node: ExplorerNode): number {
    return node.refersTo + node.referencedBy;
}

function partId(workId: string, partSlug: string): string {
    return `${workId}/${partSlug}`;
}

function nodesFor(work: ReferenceGraphWork, expanded: boolean): ExplorerNode[] {
    const year = work.year ?? undefined;
    const bookSlug = work.book_slug ?? undefined;
    const external = !bookSlug;
    const base = {
        workId: work.work_id,
        author: work.author ?? undefined,
        year,
        yearCirca: work.year_circa,
        genre: genreOf(work.author ?? "", bookSlug),
        color: external
            ? GENRE_RAMPS.unclassified[eraOf(year)]
            : accentFor(work.author ?? "", year, bookSlug),
        bookSlug,
        external,
        refersTo: 0,
        referencedBy: 0,
    };
    if (!expanded) {
        return [
            {
                ...base,
                id: work.work_id,
                title: work.title,
                label: work.short_title ?? work.title,
                expandable: work.parts.length > 0,
            },
        ];
    }
    return work.parts.map((part) => ({
        ...base,
        id: partId(work.work_id, part.slug),
        title: part.label,
        label: part.label,
        partSlug: part.slug,
        partOf: work.title,
        expandable: false,
    }));
}

export function buildGraph(
    data: ReferenceGraphResponse,
    { expandedWorkIds, showExternal }: GraphOptions,
): ExplorerGraph {
    const nodes = new Map<string, ExplorerNode>();
    for (const work of data.works) {
        if (!showExternal && !work.book_slug) continue;
        for (const node of nodesFor(work, expandedWorkIds.has(work.work_id))) {
            nodes.set(node.id, node);
        }
    }

    const endId = (workId: string, part: string | null | undefined) =>
        part && expandedWorkIds.has(workId) ? partId(workId, part) : workId;

    const links = new Map<string, ExplorerLink>();
    for (const edge of data.edges) {
        const citing = nodes.get(endId(edge.citing_work_id, edge.citing_part));
        const cited = nodes.get(endId(edge.cited_work_id, edge.cited_part));
        if (!citing || !cited) continue;

        const id = `${citing.id}>${cited.id}`;
        let link = links.get(id);
        if (!link) {
            link = {
                id,
                citingId: citing.id,
                citedId: cited.id,
                counts: { verbatim: 0, paraphrase: 0, allusion: 0 },
                total: 0,
            };
            links.set(id, link);
        }
        link.counts[edge.resource_type] += edge.count;
        link.total += edge.count;
        citing.refersTo += edge.count;
        cited.referencedBy += edge.count;
    }
    return { nodes, links };
}

export function formatYear(node: ExplorerNode): string | null {
    if (node.year == null) return null;
    const year = node.year < 0 ? `${-node.year} BCE` : String(node.year);
    return node.yearCirca ? `c. ${year}` : year;
}
