/**
 * The first end of a passage link being made ("Link from here"). Lives outside
 * React so it survives the reader moving between books, panes and routes; kept
 * in sessionStorage so a reload mid-link doesn't lose it.
 */
import { useSyncExternalStore } from "react";
import type { ReferenceDirection, SentenceKind } from "../../api/model";

export interface LinkEnd {
    bookSlug: string;
    bookTitle: string;
    start: number;
    end?: number;
    kind: SentenceKind;
    excerpt: string;
}

export interface PendingLink {
    from: LinkEnd;
    /** Seen from `from`: `refers_to` means `from` is the citing passage. */
    direction: ReferenceDirection;
}

const STORAGE_KEY = "scholia.pendingLink";
const listeners = new Set<() => void>();
let current: PendingLink | null = read();

function read(): PendingLink | null {
    if (typeof sessionStorage === "undefined") return null;
    try {
        const raw = sessionStorage.getItem(STORAGE_KEY);
        return raw ? (JSON.parse(raw) as PendingLink) : null;
    } catch {
        return null;
    }
}

export function setPendingLink(link: PendingLink | null) {
    current = link;
    if (typeof sessionStorage !== "undefined") {
        if (link) sessionStorage.setItem(STORAGE_KEY, JSON.stringify(link));
        else sessionStorage.removeItem(STORAGE_KEY);
    }
    for (const notify of listeners) notify();
}

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

export function usePendingLink(): PendingLink | null {
    return useSyncExternalStore(
        subscribe,
        () => current,
        () => null,
    );
}

export function sameLinkEnd(a: LinkEnd, b: LinkEnd): boolean {
    return (
        a.bookSlug === b.bookSlug &&
        a.kind === b.kind &&
        a.start === b.start &&
        (a.end ?? a.start) === (b.end ?? b.start)
    );
}

export function linkEndLabel(end: LinkEnd): string {
    const last = end.end ?? end.start;
    const span = last === end.start ? `${end.start}` : `${end.start}–${last}`;
    const prefix = end.kind === "footnote" ? "fn. s." : "s.";
    return `${end.bookTitle} · ${prefix} ${span}`;
}

/** Order a link's two ends as stored: the citing passage anchors the row. */
export function citingAndCited(
    link: PendingLink,
    other: LinkEnd,
): { citing: LinkEnd; cited: LinkEnd } {
    return link.direction === "refers_to"
        ? { citing: link.from, cited: other }
        : { citing: other, cited: link.from };
}
