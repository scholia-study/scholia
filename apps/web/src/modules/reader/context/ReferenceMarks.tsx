import { useQueries } from "@tanstack/react-query";
import { createContext, type ReactNode, useContext, useMemo } from "react";
import type {
    ReferenceDirection,
    ReferenceMarksResponse,
    SentenceKind,
} from "../../../api/model";
import {
    getListReferenceMarksQueryOptions,
    useListReferenceMarks,
} from "../../../api/resources/resources";
import { useAuth } from "../../../hooks/useAuth";
import { useIsCompanionSentence } from "./companion";
import { useReaderPreferences } from "./ReaderPreferences";

/** Sentence number → how many references it has, in both directions. */
export type ReferenceCounts = ReadonlyMap<number, number>;

interface ReferenceMarks {
    body: ReferenceCounts;
    footnote: ReferenceCounts;
}

const NO_MARKS: ReferenceMarks = { body: new Map(), footnote: new Map() };

const ReferenceMarksContext = createContext({
    primary: NO_MARKS,
    companion: NO_MARKS,
});

export function collectMarks(
    responses: (ReferenceMarksResponse | undefined)[],
): ReferenceMarks {
    const body = new Map<number, number>();
    const footnote = new Map<number, number>();
    const addAll = (target: Map<number, number>, ranges: number[][]) => {
        for (const [first, last, referencedBy, refersTo] of ranges) {
            for (let n = first; n <= last; n++)
                target.set(n, referencedBy + refersTo);
        }
    };
    for (const response of responses) {
        if (!response) continue;
        addAll(body, response.body);
        addAll(footnote, response.footnote);
    }
    return { body, footnote };
}

const combineMarks = (
    results: { data?: { data: ReferenceMarksResponse } }[],
): ReferenceMarks => collectMarks(results.map((r) => r.data?.data));

/** Fetches the marks of each section, or of the whole book when `sections`
 *  is undefined. Marks appear as each answer arrives. */
function useBookMarks(
    bookSlug: string | undefined,
    sections: string[] | undefined,
): ReferenceMarks {
    const { showReferences } = useReaderPreferences();
    const { isAuthenticated } = useAuth();
    const enabled = showReferences && isAuthenticated && !!bookSlug;
    const marks = useQueries({
        queries: (sections ?? [undefined]).map((node) =>
            getListReferenceMarksQueryOptions(
                bookSlug ?? "",
                node ? { node } : undefined,
                { query: { enabled } },
            ),
        ),
        combine: combineMarks,
    });
    // A disabled query still hands out what it has cached.
    return enabled ? marks : NO_MARKS;
}

export function ReferenceMarksProvider({
    bookSlug,
    sections,
    companionSlug,
    children,
}: {
    bookSlug: string;
    sections?: string[];
    companionSlug?: string;
    children: ReactNode;
}) {
    const primary = useBookMarks(bookSlug, sections);
    const companion = useBookMarks(companionSlug, undefined);
    const value = useMemo(() => ({ primary, companion }), [primary, companion]);
    return (
        <ReferenceMarksContext.Provider value={value}>
            {children}
        </ReferenceMarksContext.Provider>
    );
}

/** The marks of the edition a rendered body sentence belongs to. */
export function useReferenceMarks(bodySentenceId: string): ReferenceMarks {
    const { primary, companion } = useContext(ReferenceMarksContext);
    return useIsCompanionSentence(bodySentenceId) ? companion : primary;
}

export type DirectionCounts = Record<ReferenceDirection, number>;

export function countsFor(
    marks: ReferenceMarksResponse,
    kind: "body" | "footnote",
    sentenceNumber: number,
): DirectionCounts {
    const range = marks[kind].find(
        ([first, last]) => first <= sentenceNumber && sentenceNumber <= last,
    );
    return { referenced_by: range?.[2] ?? 0, refers_to: range?.[3] ?? 0 };
}

/** False only when the marks say that the passage has no references. */
export function mayHaveReferences(counts: DirectionCounts | undefined) {
    return !counts || counts.referenced_by + counts.refers_to > 0;
}

/**
 * A single sentence's counts as the underlines know them, or undefined when
 * they don't: marks off or not loaded yet, or a range, where one reference can
 * cover several sentences. Shares its query with `ReferenceMarksProvider`, so it
 * adds no request, and stays current when the text has moved elsewhere.
 *
 * `section` is the one the sentence is in, for a book loaded section by
 * section; null when it isn't known.
 */
export function useKnownCounts(
    bookSlug: string,
    section: string | null | undefined,
    range: { start: number; end: number; kind: SentenceKind } | null,
): DirectionCounts | undefined {
    const { showReferences } = useReaderPreferences();
    const { isAuthenticated } = useAuth();
    const enabled = showReferences && isAuthenticated && section !== null;
    const { data, isFetching } = useListReferenceMarks(
        bookSlug,
        section ? { node: section } : undefined,
        { query: { enabled } },
    );
    const marks = data?.data;
    if (!enabled || !marks) return undefined;
    if (!range || range.start !== range.end || range.kind === "figure")
        return undefined;
    const counts = countsFor(marks, range.kind, range.start);
    // A reference was just added or removed: don't trust an old zero.
    if (isFetching && !mayHaveReferences(counts)) return undefined;
    return counts;
}
