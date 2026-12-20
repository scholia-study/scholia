// Which external sources stand on the commentary shelf, and in what order.

import type { ExplorerGraph, ExplorerNode } from "./graph";

export type ShelfFilter =
    | { type: "author"; value: string; label: string; count: number }
    | { type: "source"; value: string; label: string; author?: string };

export interface ShelfEntry {
    node: ExplorerNode;
    /** References to the shelf's subject, or to anything when it has none. */
    count: number;
}

export function surnameOf(node: ExplorerNode): string {
    return node.author?.split(" ").at(-1) ?? node.label;
}

function sourcesIn(graph: ExplorerGraph): ExplorerNode[] {
    return [...graph.nodes.values()].filter((n) => n.external);
}

/** Authors first, then single sources, each in alphabetical order. */
export function shelfFilters(graph: ExplorerGraph): ShelfFilter[] {
    const sources = sourcesIn(graph);
    const authors = new Map<string, { surname: string; count: number }>();
    for (const node of sources) {
        if (!node.author) continue;
        const entry = authors.get(node.author);
        if (entry) entry.count++;
        else authors.set(node.author, { surname: surnameOf(node), count: 1 });
    }
    return [
        ...[...authors]
            .sort(([, a], [, b]) => a.surname.localeCompare(b.surname))
            .map(([author, { count }]) => ({
                type: "author" as const,
                value: author,
                label: author,
                count,
            })),
        ...sources
            .map((node) => ({
                type: "source" as const,
                value: node.id,
                label: node.title,
                author: node.author,
            }))
            .sort((a, b) => a.label.localeCompare(b.label)),
    ];
}

/**
 * With a subject, only the sources that refer to it, most references first.
 * Without one, every source in order of date. A source the reader has
 * selected stays on the shelf whatever the filters say.
 */
export function shelfEntries(
    graph: ExplorerGraph,
    {
        subjectId,
        filters,
        selectedId,
    }: {
        subjectId: string | null;
        filters: ShelfFilter[];
        selectedId?: string;
    },
): ShelfEntry[] {
    const passes = (node: ExplorerNode) =>
        filters.length === 0 ||
        node.id === selectedId ||
        filters.some((f) =>
            f.type === "author" ? f.value === node.author : f.value === node.id,
        );
    const entries = sourcesIn(graph)
        .filter(passes)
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
