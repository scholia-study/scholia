import { Paper } from "@mui/material";
import {
    keepPreviousData,
    useQuery,
    useSuspenseInfiniteQuery,
} from "@tanstack/react-query";
import {
    forwardRef,
    useEffect,
    useImperativeHandle,
    useLayoutEffect,
    useMemo,
    useRef,
    useState,
} from "react";
import type { NodeDetail, SentenceResponse } from "../../../api/model";
import { getNodePage } from "../../../api/nodes/nodes";
import { ReferenceMarksProvider } from "../context/ReferenceMarks";
import { rangeCopyText } from "../copyText";
import { deepLinkScrollKey, parseRangeKey } from "../keys";
import { getNodePageSuspenseQueryOptions } from "../nodePageQuery";
import type { MarginSettings } from "./BlockRenderer";
import { Block, MARGIN_NOTES_SLUG } from "./BlockRenderer";
import { InterleavedNodeRenderer } from "./InterleavedNodeRenderer";

const PLACEHOLDER_HEIGHT = 90;
const FETCH_PREVIOUS_THRESHOLD = PLACEHOLDER_HEIGHT - 15;
/** A fetch that lands sooner shows no indicator: the text just appears. */
const LOADING_MORE_DELAY_MS = 300;

export interface PanelScrollViewHandle {
    getSentencesInRange: (start: number, end: number) => SentenceResponse[];
    getRangeCopyText: (start: number, end: number) => string;
    getNodeSlug: (sentenceId: string) => string | undefined;
}

interface PanelScrollViewProps {
    bookSlug: string;
    initialNodeSlug: string | undefined;
    selectedSentenceId: string | undefined;
    showOriginal: boolean;
    viewMode?: string;
    viewLayout?: string;
    companionSlug?: string;
    primaryLabel?: string;
    companionLabel?: string;
    onSelectSentence: (sentence: SentenceResponse, shiftKey: boolean) => void;
    onVisibleNodeChange?: (nodeSlug: string) => void;
    onSystemsDiscovered?: (systems: string[]) => void;
    marginSettings?: MarginSettings;
    language: string;
    /** Top-level section of each node, for a book whose reference marks are
     *  loaded section by section (a Bible) instead of all at once. */
    markSections?: ReadonlyMap<string, string>;
}

export const PanelScrollView = forwardRef<
    PanelScrollViewHandle,
    PanelScrollViewProps
>(function PanelScrollView(
    {
        bookSlug,
        initialNodeSlug,
        selectedSentenceId,
        showOriginal,
        viewMode,
        viewLayout,
        companionSlug,
        primaryLabel,
        companionLabel,
        onSelectSentence,
        onVisibleNodeChange,
        onSystemsDiscovered,
        marginSettings,
        language,
        markSections,
    },
    ref,
) {
    const [targetNodeSlug, setTargetNodeSlug] = useState<string | undefined>(
        initialNodeSlug,
    );

    useEffect(() => {
        if (initialNodeSlug != null && targetNodeSlug == null) {
            setTargetNodeSlug(initialNodeSlug);
        }
    }, [initialNodeSlug, targetNodeSlug]);

    const {
        data,
        hasNextPage,
        hasPreviousPage,
        isFetchingNextPage,
        isFetchingPreviousPage,
        fetchNextPage,
        fetchPreviousPage,
        isLoading,
        error,
    } = useSuspenseInfiniteQuery(
        getNodePageSuspenseQueryOptions({
            bookSlug,
            showOriginal,
            targetNodeSlug,
        }),
    );

    const nodes = useMemo(
        () =>
            data?.pages.flatMap((page) =>
                page.status === 200 ? page.data.nodes : [],
            ) ?? [],
        [data],
    );

    const loadedMarkSections = useMemo(() => {
        if (!markSections) return undefined;
        const sections = nodes.map((n) => markSections.get(n.slug));
        return [...new Set(sections)].filter((s) => s !== undefined);
    }, [markSections, nodes]);

    const lastEmittedSlugRef = useRef<string | null>(null);

    const [prevNodeSlug, setPrevNodeSlug] = useState(initialNodeSlug);
    const [pendingScrollTarget, setPendingScrollTarget] = useState<
        string | null
    >(initialNodeSlug ?? null);
    // Mask the reading column until the initial deep-link/refresh scroll lands,
    // so we never flash the top of the prefetch buffer before jumping to target.
    // One-time: only the first load masks; in-reader navigation never does.
    const [initialScrollPending, setInitialScrollPending] = useState(
        initialNodeSlug != null,
    );
    // Sentence to focus on initial load from URL params (seeded once at mount).
    const pendingSentenceScroll = useRef<string | null>(
        selectedSentenceId ?? null,
    );
    if (initialNodeSlug !== prevNodeSlug) {
        setPrevNodeSlug(initialNodeSlug);
        const isLoaded = nodes.some((n) => n.slug === initialNodeSlug);
        if (!isLoaded && initialNodeSlug != null) {
            setTargetNodeSlug(initialNodeSlug);
            setPendingScrollTarget(initialNodeSlug);
        } else if (isLoaded && initialNodeSlug) {
            if (initialNodeSlug !== lastEmittedSlugRef.current) {
                setPendingScrollTarget(initialNodeSlug);
            }
            lastEmittedSlugRef.current = null;
        }
    }

    useEffect(() => {
        if (!onSystemsDiscovered || nodes.length === 0) return;
        const systems = new Set<string>();
        for (const node of nodes) {
            for (const block of node.blocks) {
                for (const sentence of block.sentences) {
                    for (const pm of sentence.page_markers) {
                        systems.add(pm.system_slug);
                    }
                    // Margin notes join the margin menu as a pseudo-system.
                    if (sentence.margin_notes?.length) {
                        systems.add(MARGIN_NOTES_SLUG);
                    }
                }
            }
        }
        if (systems.size > 0) onSystemsDiscovered(Array.from(systems));
    }, [nodes, onSystemsDiscovered]);

    // Companion data for interleaved view (Kant DE↔EN).
    const companionFetchParams = useMemo(() => {
        if (viewMode !== "st" || !companionSlug || nodes.length === 0)
            return null;
        const primaryIsTranslation = nodes.some((n) => n.source_node_id);
        if (primaryIsTranslation) {
            const ids = nodes
                .map((n) => n.source_node_id)
                .filter(Boolean)
                .join(",");
            return ids ? { key: "node_ids" as const, ids } : null;
        }
        const ids = nodes.map((n) => n.id).join(",");
        return { key: "source_nodes" as const, ids };
    }, [viewMode, companionSlug, nodes]);

    const { data: companionData } = useQuery({
        enabled: !!companionFetchParams,
        queryKey: [
            "companion-nodes",
            companionSlug,
            companionFetchParams?.key,
            companionFetchParams?.ids,
            showOriginal ? "og" : "",
        ],
        queryFn: async ({ signal }) => {
            const base = showOriginal ? { original: true } : {};
            const params =
                companionFetchParams!.key === "node_ids"
                    ? { ...base, node_ids: companionFetchParams!.ids }
                    : { ...base, source_nodes: companionFetchParams!.ids };
            return getNodePage(companionSlug!, params, { signal });
        },
        placeholderData: keepPreviousData,
    });

    const companionNodeMap = useMemo(() => {
        if (companionData?.status !== 200) return undefined;
        const map = new Map<string, NodeDetail>();
        const primaryIsTranslation = nodes.some((n) => n.source_node_id);
        for (const node of companionData.data.nodes) {
            if (primaryIsTranslation) {
                for (const pn of nodes) {
                    if (pn.source_node_id === node.id) {
                        map.set(pn.id, node);
                    }
                }
            } else if (node.source_node_id) {
                map.set(node.source_node_id, node);
            }
        }
        return map;
    }, [companionData, nodes]);

    const scrollerRef = useRef<HTMLDivElement | null>(null);

    // Preserve scroll position when previous-page items prepend: track the
    // old first node's offset within the scroll content and shift scrollTop by
    // how far it moved. Unlike a scrollHeight delta this stays correct when
    // the placeholder above the list disappears in the same commit.
    const prevFirstSlugRef = useRef<string | null>(null);
    const prevFirstOffsetRef = useRef(0);
    useLayoutEffect(() => {
        const scroller = scrollerRef.current;
        const offsetOf = (slug: string) => {
            const el = scroller?.querySelector(
                `[data-node-slug="${CSS.escape(slug)}"]`,
            );
            if (!scroller || !el) return null;
            return (
                el.getBoundingClientRect().top -
                scroller.getBoundingClientRect().top +
                scroller.scrollTop
            );
        };
        const prevFirstSlug = prevFirstSlugRef.current;
        if (
            scroller &&
            prevFirstSlug &&
            nodes.findIndex((n) => n.slug === prevFirstSlug) > 0
        ) {
            const offset = offsetOf(prevFirstSlug);
            if (offset != null) {
                scroller.scrollTop += offset - prevFirstOffsetRef.current;
            }
        }
        const firstSlug = nodes[0]?.slug ?? null;
        prevFirstSlugRef.current = firstSlug;
        prevFirstOffsetRef.current = firstSlug ? (offsetOf(firstSlug) ?? 0) : 0;
    }, [nodes]);

    // Initial / requested scroll-to-node. Once the target's <section>
    // exists in the DOM (re-checked whenever the loaded window changes),
    // scroll it to the top of the viewport — in a layout effect, before the
    // browser paints, so the target is already in place on the first frame
    // (no top-of-buffer flash, then jump). Reveals the masked column too.
    const targetLoaded =
        pendingScrollTarget != null &&
        nodes.some((n) => n.slug === pendingScrollTarget);
    useLayoutEffect(() => {
        if (!pendingScrollTarget || !targetLoaded) return;
        const el = scrollerRef.current?.querySelector(
            `[data-node-slug="${CSS.escape(pendingScrollTarget)}"]`,
        );
        if (!(el instanceof HTMLElement)) return;
        el.scrollIntoView({ block: "start", behavior: "auto" });
        // If a sentence also needs focusing, stay masked until that lands
        // (handled below) so we don't reveal at the node top then jump.
        if (!pendingSentenceScroll.current) setInitialScrollPending(false);
        const timer = setTimeout(() => setPendingScrollTarget(null), 50);
        return () => clearTimeout(timer);
    }, [pendingScrollTarget, targetLoaded]);

    // Safety: never leave the column masked if the target can't be reached
    // (e.g. an unknown slug). The layout effect above still scrolls before
    // paint once data arrives, so revealing early causes no jump.
    useEffect(() => {
        if (!initialScrollPending) return;
        const t = setTimeout(() => setInitialScrollPending(false), 1500);
        return () => clearTimeout(t);
    }, [initialScrollPending]);

    // After landing on the target node, scroll to the selected sentence
    // (only on initial load from URL params). A layout effect, before paint,
    // and it reveals the masked column only once positioned — so the focus
    // scroll is never visible as a jump.
    useLayoutEffect(() => {
        if (pendingScrollTarget) return;
        if (!pendingSentenceScroll.current) return;
        const key = pendingSentenceScroll.current;
        const range = parseRangeKey(key);
        const el = document.querySelector(
            `[data-sentence-key="${CSS.escape(deepLinkScrollKey(key))}"]`,
        );
        if (!el) return;
        pendingSentenceScroll.current = null;
        // Only an unambiguous single-sentence link seeds the anchor. A range
        // is already highlighted off the URL key, and re-selecting its first
        // sentence here would emit an anchor-mode key and collapse it.
        if (!range) {
            for (const node of nodes) {
                for (const block of node.blocks) {
                    for (const sentence of block.sentences) {
                        if (
                            sentence.id === key ||
                            (sentence.sentence_number != null &&
                                String(sentence.sentence_number) === key) ||
                            (sentence.figure_number != null &&
                                `fig${sentence.figure_number}` === key)
                        ) {
                            onSelectSentence(sentence, false);
                            break;
                        }
                    }
                }
            }
        }
        // Land the sentence ~20% below the top of the reading viewport (not
        // dead-center). Scoped to our own scroller so it never scrolls
        // <main>/window.
        const scroller = scrollerRef.current;
        if (scroller) {
            const delta =
                el.getBoundingClientRect().top -
                scroller.getBoundingClientRect().top -
                scroller.clientHeight * 0.2;
            const target = scroller.scrollTop + delta;
            scroller.scrollTop = hasPreviousPage
                ? Math.max(target, PLACEHOLDER_HEIGHT)
                : target;
        } else {
            el.scrollIntoView({ block: "start" });
        }
        setInitialScrollPending(false);
    }, [pendingScrollTarget, nodes, onSelectSentence, hasPreviousPage]);

    useImperativeHandle(
        ref,
        () => ({
            getSentencesInRange(start: number, end: number) {
                const result: SentenceResponse[] = [];
                for (const node of nodes) {
                    for (const block of node.blocks) {
                        for (const sentence of block.sentences) {
                            if (
                                sentence.sentence_number != null &&
                                sentence.sentence_number >= start &&
                                sentence.sentence_number <= end
                            ) {
                                result.push(sentence);
                            }
                        }
                    }
                }
                return result.sort(
                    (a, b) => a.sentence_number! - b.sentence_number!,
                );
            },
            getRangeCopyText(start: number, end: number) {
                return rangeCopyText(nodes, start, end);
            },
            getNodeSlug(sentenceId: string) {
                return nodes.find((node) =>
                    node.blocks.some((block) =>
                        block.sentences.some((s) => s.id === sentenceId),
                    ),
                )?.slug;
            },
        }),
        [nodes],
    );

    // Visible-node tracking for URL sync. Top-slice rootMargin so only the
    // upper portion of the viewport counts.
    const onVisibleNodeChangeRef = useRef(onVisibleNodeChange);
    onVisibleNodeChangeRef.current = onVisibleNodeChange;

    useEffect(() => {
        const scroller = scrollerRef.current;
        if (!scroller) return;

        const intersecting = new Map<HTMLElement, number>();
        let pendingSlug: string | null = null;
        let timer: ReturnType<typeof setTimeout> | null = null;

        const flush = () => {
            timer = null;
            if (pendingSlug && pendingSlug !== lastEmittedSlugRef.current) {
                lastEmittedSlugRef.current = pendingSlug;
                onVisibleNodeChangeRef.current?.(pendingSlug);
            }
        };

        const observer = new IntersectionObserver(
            (entries) => {
                for (const entry of entries) {
                    const el = entry.target as HTMLElement;
                    if (entry.isIntersecting) {
                        intersecting.set(el, entry.boundingClientRect.top);
                    } else {
                        intersecting.delete(el);
                    }
                }
                if (intersecting.size === 0) return;
                let best: HTMLElement | null = null;
                let bestTop = -Infinity;
                for (const [el, top] of intersecting) {
                    if (top > bestTop) {
                        bestTop = top;
                        best = el;
                    }
                }
                const slug = best?.dataset.nodeSlug;
                if (!slug) return;
                pendingSlug = slug;
                if (timer) clearTimeout(timer);
                timer = setTimeout(flush, 150);
            },
            {
                root: scroller,
                rootMargin: "-10% 0px -80% 0px",
            },
        );

        const observeAll = () => {
            observer.disconnect();
            intersecting.clear();
            const els = scroller.querySelectorAll("[data-node-slug]");
            for (const el of els) observer.observe(el);
        };

        observeAll();

        const mutationObserver = new MutationObserver(() => observeAll());
        mutationObserver.observe(scroller, {
            childList: true,
            subtree: true,
        });

        return () => {
            observer.disconnect();
            mutationObserver.disconnect();
            if (timer) clearTimeout(timer);
        };
    }, []);

    const bottomSentinelRef = useRef<HTMLDivElement | null>(null);
    // An infinite query runs one page fetch at a time and by default a new one
    // cancels the one in flight. On a short page the top placeholder and the
    // bottom sentinel are both in view, so the two directions take turns, and
    // cancelRefetch: false covers an observer callback that read a stale flag;
    // otherwise they cancel each other indefinitely.
    const isFetchingPage = isFetchingNextPage || isFetchingPreviousPage;

    useEffect(() => {
        const scroller = scrollerRef.current;
        if (!scroller || nodes.length === 0) return;
        if (!hasPreviousPage || isFetchingPage) return;
        if (
            pendingScrollTarget != null ||
            initialScrollPending ||
            pendingSentenceScroll.current
        ) {
            return;
        }
        const fetchIfPlaceholderVisible = () => {
            if (scroller.scrollTop < FETCH_PREVIOUS_THRESHOLD) {
                fetchPreviousPage({ cancelRefetch: false });
            }
        };
        fetchIfPlaceholderVisible();
        scroller.addEventListener("scroll", fetchIfPlaceholderVisible, {
            passive: true,
        });
        return () => {
            scroller.removeEventListener("scroll", fetchIfPlaceholderVisible);
        };
    }, [
        hasPreviousPage,
        isFetchingPage,
        fetchPreviousPage,
        pendingScrollTarget,
        initialScrollPending,
        nodes,
    ]);

    useEffect(() => {
        const el = bottomSentinelRef.current;
        const scroller = scrollerRef.current;
        if (!el || !scroller) return;
        const observer = new IntersectionObserver(
            (entries) => {
                for (const entry of entries) {
                    if (
                        entry.isIntersecting &&
                        hasNextPage &&
                        !isFetchingPage
                    ) {
                        fetchNextPage({ cancelRefetch: false });
                    }
                }
            },
            { root: scroller, rootMargin: "0px 0px 2000px 0px" },
        );
        observer.observe(el);
        return () => observer.disconnect();
    }, [hasNextPage, isFetchingPage, fetchNextPage]);

    const [showLoadingMore, setShowLoadingMore] = useState(false);
    useEffect(() => {
        if (!isFetchingNextPage) {
            setShowLoadingMore(false);
            return;
        }
        const timer = setTimeout(
            () => setShowLoadingMore(true),
            LOADING_MORE_DELAY_MS,
        );
        return () => clearTimeout(timer);
    }, [isFetchingNextPage]);

    const hasActiveMargins =
        marginSettings && marginSettings.enabledSystems.size > 0;
    const isInterleaved = viewMode === "st";
    const isSideBySide =
        viewLayout === "bpl" ||
        viewLayout === "bpr" ||
        viewLayout === "bsl" ||
        viewLayout === "bsr";

    const containerClass =
        isInterleaved && isSideBySide
            ? "max-w-5xl mx-auto px-8"
            : hasActiveMargins
              ? "max-w-4xl mx-auto"
              : "max-w-[var(--reader-width)] mx-auto px-8";

    if (isLoading) {
        return (
            <Paper
                square
                elevation={0}
                className="flex items-center justify-center flex-1 min-h-0 text-stone-400"
            >
                <p>Loading...</p>
            </Paper>
        );
    }

    if (error) {
        return (
            <Paper
                square
                elevation={0}
                className="flex items-center justify-center flex-1 min-h-0 text-red-500"
            >
                <p>Failed to load content.</p>
            </Paper>
        );
    }

    return (
        // flex-1 min-h-0 (not h-full): in a flex column with a toolbar
        // sibling, h-full would size to 100% of the column AND let the
        // toolbar push total content past the column height, spawning a
        // second outer scrollbar. flex-1 takes only the remaining space.
        <Paper square elevation={0} className="flex-1 min-h-0 relative">
            <div
                ref={scrollerRef}
                className="h-full overflow-y-auto"
                style={{
                    overflowAnchor: "none",
                    fontSize: "var(--reader-font-size, 1rem)",
                    opacity: initialScrollPending ? 0 : 1,
                }}
            >
                {hasPreviousPage && (
                    <div
                        aria-hidden="true"
                        className="flex items-center justify-center text-stone-400"
                        style={{ height: PLACEHOLDER_HEIGHT }}
                    >
                        <p>Loading earlier…</p>
                    </div>
                )}
                <ReferenceMarksProvider
                    bookSlug={bookSlug}
                    sections={loadedMarkSections}
                    companionSlug={isInterleaved ? companionSlug : undefined}
                >
                    {nodes.map((node) => {
                        const companion = companionNodeMap?.get(node.id);
                        // A play node — detected by the presence of speaker labels —
                        // indents its dialogue under the flush-left speaker column.
                        const nodeIsDrama = node.blocks.some(
                            (b) => b.block_type === "speaker",
                        );
                        return (
                            <div
                                key={node.id}
                                data-node-slug={node.slug}
                                className={`flow-root ${containerClass}`}
                            >
                                <div
                                    className={`py-8 border-b border-stone-100 ${
                                        hasActiveMargins && !isInterleaved
                                            ? "max-w-[var(--reader-width)] mx-auto px-8"
                                            : ""
                                    }`}
                                >
                                    {isInterleaved ? (
                                        <InterleavedNodeRenderer
                                            primaryNode={node}
                                            companionNode={companion}
                                            viewLayout={
                                                (viewLayout ?? "sp") as
                                                    | "sp"
                                                    | "ss"
                                                    | "bpl"
                                                    | "bpr"
                                                    | "bsl"
                                                    | "bsr"
                                            }
                                            selectedSentenceId={
                                                selectedSentenceId ?? null
                                            }
                                            showOriginal={showOriginal}
                                            onSelectSentence={onSelectSentence}
                                            marginSettings={marginSettings}
                                            primaryLabel={
                                                primaryLabel ?? "Source"
                                            }
                                            companionLabel={
                                                companionLabel ?? "Translation"
                                            }
                                            language={language}
                                        />
                                    ) : (
                                        node.blocks.map((block) => (
                                            <Block
                                                key={block.id}
                                                block={block}
                                                selectedSentenceId={
                                                    selectedSentenceId ?? null
                                                }
                                                showOriginal={showOriginal}
                                                onSelectSentence={
                                                    onSelectSentence
                                                }
                                                marginSettings={marginSettings}
                                                nodeSourceRef={node.source_ref}
                                                inDrama={nodeIsDrama}
                                                language={language}
                                            />
                                        ))
                                    )}
                                </div>
                            </div>
                        );
                    })}
                </ReferenceMarksProvider>
                {/* Reserves a viewport while more follows, so a target too short
                    to fill the panel (a single sonnet) can still scroll to the
                    top. Otherwise scrollTop stays pinned near 0, the "Loading
                    earlier…" placeholder stays in view, and it pages in
                    everything above unasked. */}
                <div
                    ref={bottomSentinelRef}
                    aria-hidden="true"
                    style={{ minHeight: hasNextPage ? "100vh" : undefined }}
                >
                    {showLoadingMore && (
                        <div className="flex justify-center py-4 text-stone-400">
                            <p>Loading more…</p>
                        </div>
                    )}
                </div>
            </div>
        </Paper>
    );
});
