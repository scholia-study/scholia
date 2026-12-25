// Which external sources stand on the commentary shelf, and in what order.

import type { ReferenceGraphWork } from "../../api/model";
import type { ExplorerGraph, ExplorerNode } from "./graph";

export type ShelfFilter =
    | { type: "author"; value: string; label: string; count: number }
    | { type: "source"; value: string; label: string; author?: string };

export interface ShelfEntry {
    node: ExplorerNode;
    /** References to the shelf's subject, or to anything when it has none. */
    count: number;
}

const lastWord = (name: string) => name.split(" ").at(-1) ?? name;

export function surnameOf(node: ExplorerNode): string {
    return node.author ? lastWord(node.author) : node.label;
}

function sourcesIn(graph: ExplorerGraph): ExplorerNode[] {
    return [...graph.nodes.values()].filter((n) => n.external);
}

/** Authors first, then single sources, each in alphabetical order. */
export function shelfFilters(works: ReferenceGraphWork[]): ShelfFilter[] {
    const sources = works.filter((work) => !work.book_slug);
    const authors = new Map<string, number>();
    for (const { author } of sources) {
        if (author) authors.set(author, (authors.get(author) ?? 0) + 1);
    }
    return [
        ...[...authors]
            .sort(([a], [b]) => lastWord(a).localeCompare(lastWord(b)))
            .map(([author, count]) => ({
                type: "author" as const,
                value: author,
                label: author,
                count,
            })),
        ...sources
            .map((work) => ({
                type: "source" as const,
                value: work.work_id,
                label: work.title,
                author: work.author ?? undefined,
            }))
            .sort((a, b) => a.label.localeCompare(b.label)),
    ];
}

/**
 * With a subject, only the sources that refer to it, most references first.
 * Without one, every source in order of date. A source the reader has
 * selected stays on the shelf either way.
 */
export function shelfEntries(
    graph: ExplorerGraph,
    {
        subjectId,
        selectedId,
    }: {
        subjectId: string | null;
        selectedId?: string;
    },
): ShelfEntry[] {
    const entries = sourcesIn(graph)
        .map((node) => ({
            node,
            count: subjectId
                ? (graph.links.get(`${node.id}>${subjectId}`)?.total ?? 0)
                : node.refersTo,
        }))
        .filter((e) => e.count > 0 || e.node.id === selectedId);
    const byYear = (a: ShelfEntry, b: ShelfEntry) =>
        (a.node.year ?? 0) - (b.node.year ?? 0);
    return entries.sort(
        subjectId ? (a, b) => b.count - a.count || byYear(a, b) : byYear,
    );
}
