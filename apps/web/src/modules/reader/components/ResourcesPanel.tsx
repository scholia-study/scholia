import AddLinkOutlined from "@mui/icons-material/AddLinkOutlined";
import AddOutlined from "@mui/icons-material/AddOutlined";
import ArrowBackOutlined from "@mui/icons-material/ArrowBackOutlined";
import CallMadeOutlined from "@mui/icons-material/CallMadeOutlined";
import CallReceivedOutlined from "@mui/icons-material/CallReceivedOutlined";
import CloseOutlined from "@mui/icons-material/CloseOutlined";
import CommitOutlined from "@mui/icons-material/CommitOutlined";
import CompareOutlined from "@mui/icons-material/CompareOutlined";
import ContentCopyOutlined from "@mui/icons-material/ContentCopyOutlined";
import EditNoteOutlined from "@mui/icons-material/EditNoteOutlined";
import ExploreOutlined from "@mui/icons-material/ExploreOutlined";
import FavoriteBorderOutlined from "@mui/icons-material/FavoriteBorderOutlined";
import FavoriteOutlined from "@mui/icons-material/FavoriteOutlined";
import FeedbackOutlined from "@mui/icons-material/FeedbackOutlined";
import InfoOutlined from "@mui/icons-material/InfoOutlined";
import ListOutlined from "@mui/icons-material/ListOutlined";
import UnfoldMoreOutlined from "@mui/icons-material/UnfoldMoreOutlined";
import { IconButton } from "@mui/material";
import { useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import type React from "react";
import { useEffect, useMemo, useState } from "react";
import toast from "react-hot-toast";
import {
    invalidateAllNodeQuotations,
    NoteFormModal,
    useUnsaveQuotation,
} from "#/modules/quotation";
import { useReaderTour } from "#/modules/tour";
import { useGetBook, useListBooks } from "../../../api/books/books";
import { FetchError } from "../../../api/fetcher";
import type {
    FootnoteSentenceResponse,
    NoteResponse,
    ReferenceDirection,
    ResourceResponse,
    SentenceKind,
    SentenceResponse,
    TocNodeResponse,
} from "../../../api/model";
import {
    getListAllQuotationsQueryKey,
    useCreateQuotation,
    useListQuotations,
} from "../../../api/quotations/quotations";
import { useListResources } from "../../../api/resources/resources";
import { useGetToc } from "../../../api/toc/toc";
import { BAR_SHEEN, inkOn } from "../../../genre";
import { useAuth } from "../../../hooks/useAuth";
import { useFeedback } from "../../feedback";
import {
    type DirectionCounts,
    mayHaveReferences,
    useKnownCounts,
} from "../context/ReferenceMarks";
import {
    citingAndCited,
    type LinkEnd,
    linkEndLabel,
    sameLinkEnd,
    setPendingLink,
    usePendingLink,
} from "../pendingLink";
import {
    DIRECTION_COLORS,
    DIRECTION_LABELS,
    isReferenceDirection,
    resolveResourceView,
} from "../references";
import { getSentenceRange } from "../selection";
import { useArticleReferences } from "../useArticleReferences";
import { AboutThisTextView } from "./AboutThisTextView";
import { NotesView } from "./NotesView";
import { PanelToc } from "./PanelToc";
import type { PassageFocus } from "./ReferenceEntry";
import { ReferencesView } from "./ReferencesView";
import { ResourceFormModal } from "./ResourceFormModal";
import { SentenceDetail } from "./SentenceDetail";

type ViewKind =
    | "about"
    | "toc"
    | "compare"
    | ReferenceDirection
    | "sentence"
    | "notes";

const VIEW_TITLES: Record<ViewKind, string> = {
    about: "About this text",
    toc: "Table of Contents",
    compare: "Compare Text",
    ...DIRECTION_LABELS,
    sentence: "Sentence Details",
    notes: "Notes",
};

interface ResourcesPanelProps {
    toc: TocNodeResponse[] | undefined;
    bookSlug: string;
    activeNodeSlug: string | undefined;
    onNavigate?: (nodeSlug: string) => void;
    onAddComparisonPanel: (
        bookSlug: string,
        nodeSlug: string,
        focus?: Pick<PassageFocus, "sentenceKey" | "resourceView">,
    ) => void;
    canAddPanel: boolean;
    selectedSentence:
        | SentenceResponse
        | FootnoteSentenceResponse
        | (SentenceResponse | FootnoteSentenceResponse)[]
        | undefined;
    selectedSentenceId: string | undefined;
    /** Section whose reference marks cover the selection, for a book loaded
     *  section by section; null when unknown. */
    markSection: string | null | undefined;
    onClose: () => void;
    activeView: string | undefined;
    onViewChange: (view: string | undefined) => void;
    /**
     * Desktop only: float over the margin instead of taking flex space (the
     * default), so the reading text doesn't shift when there's room beside it.
     */
    overlay?: boolean;
    /** The work's shelf colour, tinting the header alongside the toolbar. */
    accent?: string;
    /** Whether the next sentence tap extends the selection (shift-click on touch). */
    extendArmed: boolean;
    onToggleExtend: () => void;
    /** Clipboard text for a range selection, when it differs from the joined
     *  sentence text (a play's speaker labels). */
    copyText?: string;
}

/** Joined text of the current selection, used to seed a verbatim quote. */
function selectedSentenceText(
    selection: ResourcesPanelProps["selectedSentence"],
): string {
    if (!selection) return "";
    const sentences = Array.isArray(selection) ? selection : [selection];
    return sentences
        .map((s) => s.text?.trim())
        .filter(Boolean)
        .join(" ");
}

export function ResourcesPanel({
    toc,
    bookSlug,
    activeNodeSlug,
    onNavigate,
    onAddComparisonPanel,
    canAddPanel,
    selectedSentence,
    selectedSentenceId,
    markSection,
    onClose,
    activeView,
    onViewChange,
    overlay = false,
    accent,
    extendArmed,
    onToggleExtend,
    copyText,
}: ResourcesPanelProps) {
    const headerInk = accent ? inkOn(accent) : undefined;
    const { user } = useAuth();
    const { startReaderTour } = useReaderTour();
    const { openModal: openFeedbackModal } = useFeedback();
    const isEditor =
        user?.roles?.includes("editor") ||
        user?.roles?.includes("admin") ||
        false;
    const isAuthenticated = !!user;

    const sentenceRange = useMemo(
        () => getSentenceRange(selectedSentence),
        [selectedSentence],
    );
    const selectionLabel = useMemo(() => {
        if (!sentenceRange) return null;
        const { start, end, kind } = sentenceRange;
        if (kind === "figure") return `Figure ${start}`;
        const span = start === end ? `${start}` : `${start}\u2013${end}`;
        const noun = start === end ? "sentence" : "sentences";
        return kind === "footnote"
            ? `Footnote ${noun} ${span}`
            : `${noun.charAt(0).toUpperCase()}${noun.slice(1)} ${span}`;
    }, [sentenceRange]);

    // Fetched as soon as the selection may have references, not when a list is
    // opened, so the cards are ready by then.
    const knownCounts = useKnownCounts(bookSlug, markSection, sentenceRange);
    const { data: resourcesData } = useListResources(
        bookSlug,
        {
            start: sentenceRange?.start ?? 0,
            end: sentenceRange?.end ?? 0,
            kind: sentenceRange?.kind ?? "body",
        },
        {
            query: {
                enabled: !!sentenceRange && mayHaveReferences(knownCounts),
            },
        },
    );
    const { data: articlePages } = useArticleReferences(
        bookSlug,
        sentenceRange,
        knownCounts?.referenced_by !== 0,
    );
    const directionCounts = useMemo<DirectionCounts>(() => {
        if (knownCounts) return knownCounts;
        const all = resourcesData?.data?.resources ?? [];
        const citing = all.filter((r) => r.direction === "referenced_by");
        // Articles quoting the selection count under Referenced by.
        const articles = articlePages?.pages.at(-1)?.data?.total ?? 0;
        return {
            referenced_by: citing.length + articles,
            refers_to: all.length - citing.length,
        };
    }, [knownCounts, resourcesData, articlePages]);

    const { data: bookData } = useGetBook(bookSlug);
    const pendingLink = usePendingLink();
    const currentEnd = useMemo<LinkEnd | null>(() => {
        if (!sentenceRange || sentenceRange.kind === "figure") return null;
        return {
            bookSlug,
            bookTitle: bookData?.data?.title ?? bookSlug,
            start: sentenceRange.start,
            end:
                sentenceRange.end !== sentenceRange.start
                    ? sentenceRange.end
                    : undefined,
            kind: sentenceRange.kind,
            excerpt: selectedSentenceText(selectedSentence),
        };
    }, [sentenceRange, bookSlug, bookData, selectedSentence]);
    const [linkEnds, setLinkEnds] = useState<{
        citing: LinkEnd;
        cited: LinkEnd;
    } | null>(null);

    const startLink = (direction: ReferenceDirection) => {
        if (!currentEnd) return;
        setPendingLink({ from: currentEnd, direction });
        setResourceModalOpen(false);
        toast("Now select the other passage and choose Complete link.");
    };

    const selectionText = copyText || selectedSentenceText(selectedSentence);
    const copySelection = () => {
        navigator.clipboard.writeText(selectionText).then(
            () => toast.success("Copied to clipboard"),
            () => toast.error("Couldn't copy to clipboard"),
        );
    };

    // Modal state for resource create/edit (used by ResourceFormModal)
    const [resourceModalOpen, setResourceModalOpen] = useState(false);
    const [editingResource, setEditingResource] = useState<
        ResourceResponse | undefined
    >();
    const [modalDefaults, setModalDefaults] = useState<{
        direction: ReferenceDirection;
        start: number;
        end: number | undefined;
        kind: SentenceKind;
        quotedText: string;
    } | null>(null);

    const handleAddResource = () => {
        if (!sentenceRange) return;
        const { start, end, kind } = sentenceRange;
        setEditingResource(undefined);
        setModalDefaults({
            direction: isReferenceDirection(viewKind)
                ? viewKind
                : "referenced_by",
            start,
            end: end !== start ? end : undefined,
            kind,
            quotedText: selectedSentenceText(selectedSentence),
        });
        setResourceModalOpen(true);
    };

    const handleEditResource = (resource: ResourceResponse) => {
        setEditingResource(resource);
        setModalDefaults(null);
        setResourceModalOpen(true);
    };

    // Resolve active node ID from toc
    const activeNodeId = useMemo(() => {
        if (!activeNodeSlug || !toc) return undefined;
        const find = (nodes: TocNodeResponse[]): string | undefined => {
            for (const n of nodes) {
                if (n.slug === activeNodeSlug) return n.id;
                const found = find(n.children);
                if (found) return found;
            }
        };
        return find(toc);
    }, [activeNodeSlug, toc]);

    // Fetch quotation note count for menu badge
    const { data: quotationsData } = useListQuotations(
        bookSlug,
        { node_id: activeNodeId ?? "" },
        { query: { enabled: !!activeNodeId && !!user } },
    );
    const noteCount = useMemo(() => {
        if (!quotationsData?.data?.quotations || !sentenceRange) return 0;
        return quotationsData.data.quotations
            .filter((q) => {
                if (q.sentence_kind !== sentenceRange.kind) return false;
                const qStart = q.anchor_sentence_start_number;
                const qEnd = q.anchor_sentence_end_number ?? qStart;
                return (
                    qStart <= sentenceRange.end && qEnd >= sentenceRange.start
                );
            })
            .reduce((sum, q) => sum + q.note_count, 0);
    }, [quotationsData, sentenceRange]);

    // Check if current selection has an exact-match saved quotation
    const exactQuotation = useMemo(() => {
        if (!sentenceRange || !quotationsData?.data?.quotations)
            return undefined;
        return quotationsData.data.quotations.find((q) => {
            const startMatch =
                q.anchor_sentence_start_number === sentenceRange.start;
            const endMatch =
                sentenceRange.start === sentenceRange.end
                    ? q.anchor_sentence_end_number == null ||
                      q.anchor_sentence_end_number === sentenceRange.start
                    : q.anchor_sentence_end_number === sentenceRange.end;
            const kindMatch = q.sentence_kind === sentenceRange.kind;
            return startMatch && endMatch && kindMatch;
        });
    }, [sentenceRange, quotationsData]);

    const queryClient = useQueryClient();

    const createQuotation = useCreateQuotation({
        mutation: {
            onSuccess: () => {
                toast.success("Quotation saved");
                // Verse-level marker projection
                // means a save in WEB also affects KJV's marker render.
                // Wider-than-current-book invalidation prevents the
                // "had to hard refresh to see the marker" bug.
                invalidateAllNodeQuotations(queryClient);
                // Also refresh the "My Quotations" account list, which is
                // cached independently of the reader's node markers.
                queryClient.invalidateQueries({
                    queryKey: getListAllQuotationsQueryKey(),
                });
            },
            onError: (err: unknown) => {
                const message =
                    err instanceof FetchError && err.message
                        ? err.message
                        : "Failed to save quotation";
                toast.error(message);
            },
        },
    });

    const {
        requestUnsave,
        UnsaveDialog,
        isPending: unsavePending,
    } = useUnsaveQuotation({
        bookSlug,
    });

    const handleToggleSaveQuotation = () => {
        if (!sentenceRange) return;
        if (exactQuotation) {
            requestUnsave(exactQuotation);
        } else {
            createQuotation.mutate({
                slug: bookSlug,
                data: {
                    sentence_start: sentenceRange.start,
                    sentence_end:
                        sentenceRange.start !== sentenceRange.end
                            ? sentenceRange.end
                            : undefined,
                    sentence_kind: sentenceRange.kind,
                },
            });
        }
    };

    // Modal state for note create/edit
    const [noteModalOpen, setNoteModalOpen] = useState(false);
    const [noteModalQuotationId, setNoteModalQuotationId] =
        useState<string>("");
    const [editingNote, setEditingNote] = useState<NoteResponse | undefined>();

    const handleOpenNoteModal = (quotationId: string, note?: NoteResponse) => {
        setNoteModalQuotationId(quotationId);
        setEditingNote(note);
        setNoteModalOpen(true);
    };

    // Build sentence context string for note modal
    const sentenceContextStr = useMemo(() => {
        if (!sentenceRange) return undefined;
        const { start, end } = sentenceRange;
        const label =
            sentenceRange.kind === "figure"
                ? `Figure ${start}`
                : start === end
                  ? `Sentence ${start}`
                  : `Sentences ${start}–${end}`;
        // Try to get a text snippet from selected sentences
        if (!selectedSentence) return label;
        const sentences = Array.isArray(selectedSentence)
            ? selectedSentence
            : [selectedSentence];
        if (sentences.length === 0) return label;
        const firstText = sentences[0].text;
        const snippet =
            firstText.length > 60 ? `${firstText.slice(0, 60)}...` : firstText;
        if (sentences.length === 1) return `${label}: "${snippet}"`;
        const lastText = sentences[sentences.length - 1].text;
        const endSnippet =
            lastText.length > 40 ? `...${lastText.slice(-40)}` : lastText;
        return `${label}: "${snippet}" ... "${endSnippet}"`;
    }, [sentenceRange, selectedSentence]);

    const resolvedView = resolveResourceView(activeView);
    const viewKind = resolvedView.view as ViewKind | undefined;
    const isMenu = !viewKind;

    // For compare sub-navigation (picker vs compare-toc), keep internal state
    const [compareBookSlug, setCompareBookSlug] = useState<
        string | undefined
    >();

    // Reset compare sub-state when leaving compare view
    useEffect(() => {
        if (viewKind !== "compare") {
            setCompareBookSlug(undefined);
        }
    }, [viewKind]);

    const navItems: ResourceMenuItem[] = [
        {
            key: "about",
            label: "About this text",
            icon: <InfoOutlined fontSize="small" />,
            onClick: () => onViewChange("about"),
        },
        {
            key: "toc",
            label: "Table of Contents",
            dataTour: "toc",
            icon: <ListOutlined fontSize="small" />,
            onClick: () => onViewChange("toc"),
        },
        {
            key: "sentence",
            label: "Sentence Details",
            disabled: !selectedSentence,
            icon: <CommitOutlined fontSize="small" />,
            onClick: () => onViewChange("sentence"),
        },
        ...(canAddPanel
            ? [
                  {
                      key: "compare",
                      label: "Compare Text",
                      dataTour: "compare",
                      desktopOnly: true,
                      icon: <CompareOutlined fontSize="small" />,
                      onClick: () => onViewChange("compare"),
                  },
              ]
            : []),
        {
            key: "tour",
            label: "Take a Tour",
            icon: <ExploreOutlined fontSize="small" />,
            onClick: () => void startReaderTour(),
        },
    ];

    const referenceItem = (
        direction: ReferenceDirection,
        count: number,
        icon: React.ReactNode,
        dataTour?: string,
    ): ResourceMenuItem => ({
        key: direction,
        label: `${DIRECTION_LABELS[direction]}${count ? ` (${count})` : ""}`,
        dataTour,
        disabled: !selectedSentence,
        icon,
        onClick: () => onViewChange(direction),
    });

    const referenceItems: ResourceMenuItem[] = [
        referenceItem(
            "referenced_by",
            directionCounts.referenced_by,
            <CallReceivedOutlined
                fontSize="small"
                sx={{ color: DIRECTION_COLORS.referenced_by }}
            />,
            "references",
        ),
        referenceItem(
            "refers_to",
            directionCounts.refers_to,
            <CallMadeOutlined
                fontSize="small"
                sx={{ color: DIRECTION_COLORS.refers_to }}
            />,
        ),
    ];

    const toolItems: ResourceMenuItem[] = user
        ? [
              {
                  key: "notes",
                  label: `Notes${noteCount ? ` (${noteCount})` : ""}`,
                  disabled: !selectedSentence,
                  icon: (
                      <EditNoteOutlined
                          fontSize="small"
                          sx={{ color: "#6b5b73" }}
                      />
                  ),
                  onClick: () => onViewChange("notes"),
              },
              {
                  key: "save",
                  label: exactQuotation ? "Unsave Quotation" : "Save Quotation",
                  disabled:
                      !selectedSentence ||
                      createQuotation.isPending ||
                      unsavePending,
                  icon: exactQuotation ? (
                      <FavoriteOutlined
                          fontSize="small"
                          sx={{ color: "#b45264" }}
                      />
                  ) : (
                      <FavoriteBorderOutlined
                          fontSize="small"
                          sx={{ color: "#b45264" }}
                      />
                  ),
                  onClick: handleToggleSaveQuotation,
              },
              {
                  key: "feedback",
                  label: "Send Feedback",
                  desktopOnly: true,
                  icon: (
                      <FeedbackOutlined
                          fontSize="small"
                          sx={{ color: "#5c6b8b" }}
                      />
                  ),
                  onClick: openFeedbackModal,
              },
          ]
        : [];

    const renderMenuButton = (item: ResourceMenuItem, compact = false) => (
        <MenuButton
            key={item.key}
            compact={compact}
            label={item.label}
            icon={item.icon}
            onClick={item.onClick}
            disabled={item.disabled}
            dataTour={compact ? undefined : item.dataTour}
        />
    );

    return (
        <aside
            data-tour="resources-panel"
            className={`flex flex-col bg-white shrink-0 border-stone-200 w-full border-t shadow-[0_-4px_12px_rgba(0,0,0,0.05)] md:h-auto md:max-h-none md:w-80 md:border-t-0 md:border-l ${
                overlay
                    ? "md:absolute md:right-0 md:top-0 md:bottom-0 md:z-20 md:shadow-[-8px_0_24px_rgba(0,0,0,0.08)]"
                    : "md:shadow-none"
            } ${isMenu ? "h-auto max-h-[70vh]" : "h-[45vh]"}`}
        >
            {/* Header - matches TextPanel toolbar height */}
            <div
                className={`border-b border-stone-200 bg-stone-50 shrink-0 py-2 flex items-center px-3 ${
                    accent ? "md:-ml-px" : ""
                }`}
                style={
                    accent
                        ? {
                              backgroundColor: accent,
                              backgroundImage: BAR_SHEEN,
                              borderBottomColor: "rgba(0,0,0,0.25)",
                          }
                        : undefined
                }
            >
                <IconButton
                    size="small"
                    onClick={() => onViewChange(undefined)}
                    title="Back to menu"
                    tabIndex={isMenu ? -1 : undefined}
                    sx={{
                        visibility: isMenu ? "hidden" : "visible",
                        mr: 0.5,
                        ...(headerInk ? { color: headerInk.muted } : {}),
                    }}
                >
                    <ArrowBackOutlined fontSize="small" />
                </IconButton>
                <div className="flex-1 min-w-0">
                    <div
                        className="text-sm text-stone-800 truncate"
                        style={
                            headerInk ? { color: headerInk.text } : undefined
                        }
                    >
                        Resources
                    </div>
                    <div
                        className="text-xs text-stone-400 truncate"
                        style={
                            headerInk ? { color: headerInk.muted } : undefined
                        }
                    >
                        {(viewKind && VIEW_TITLES[viewKind]) ?? "\u00A0"}
                    </div>
                </div>
                <IconButton
                    size="small"
                    onClick={onClose}
                    title="Close"
                    sx={headerInk ? { color: headerInk.muted } : undefined}
                >
                    <CloseOutlined fontSize="small" />
                </IconButton>
            </div>

            {selectionLabel && (
                <div className="flex shrink-0 items-center gap-2 border-b border-stone-200 px-3 py-1.5">
                    <span className="min-w-0 flex-1 truncate text-xs text-stone-500">
                        {selectionLabel}
                    </span>
                    {sentenceRange?.kind !== "figure" && (
                        <button
                            type="button"
                            onClick={onToggleExtend}
                            aria-pressed={extendArmed}
                            title={
                                extendArmed
                                    ? "Tap another sentence to extend the selection"
                                    : "Extend the selection to another sentence"
                            }
                            className={`inline-flex shrink-0 cursor-pointer items-center gap-1 rounded-full border px-2.5 py-1 text-xs transition-colors ${
                                extendArmed
                                    ? "border-stone-700 bg-stone-700 text-white"
                                    : "border-stone-200 bg-stone-50 text-stone-600 hover:bg-stone-100"
                            }`}
                        >
                            <UnfoldMoreOutlined sx={{ fontSize: 14 }} />
                            {extendArmed ? "Tap a sentence" : "Extend"}
                        </button>
                    )}
                    {selectionText && (
                        <button
                            type="button"
                            onClick={copySelection}
                            title="Copy the selected text"
                            aria-label="Copy the selected text"
                            className="inline-flex shrink-0 cursor-pointer items-center self-stretch rounded-full border border-stone-200 bg-stone-50 px-2 py-1 text-stone-600 transition-colors hover:bg-stone-100"
                        >
                            <ContentCopyOutlined sx={{ fontSize: 14 }} />
                        </button>
                    )}
                </div>
            )}

            {isEditor && pendingLink && (
                <PendingLinkBanner
                    from={pendingLink.from}
                    current={currentEnd}
                    onComplete={() =>
                        currentEnd &&
                        setLinkEnds(citingAndCited(pendingLink, currentEnd))
                    }
                    onCancel={() => setPendingLink(null)}
                />
            )}

            {/* Menu */}
            {isMenu && (
                <div className="flex-1 overflow-y-auto min-h-0">
                    {/* Phone: wrapping pill cloud, no headings (tools first) */}
                    <div className="flex flex-wrap gap-1.5 p-2 md:hidden">
                        {[...toolItems, ...referenceItems, ...navItems]
                            .filter((item) => !item.desktopOnly)
                            .map((item) => renderMenuButton(item, true))}
                        {!user && <LoginPrompt className="basis-full" />}
                    </div>

                    {/* Desktop: grouped list with headings */}
                    <nav className="hidden p-2 md:flex md:flex-col md:gap-1">
                        <div className="flex flex-col gap-1">
                            {navItems.map((item) => renderMenuButton(item))}
                        </div>
                        <div className="flex flex-col gap-1">
                            <MenuHeading>References</MenuHeading>
                            {referenceItems.map((item) =>
                                renderMenuButton(item),
                            )}
                        </div>
                        <div className="flex flex-col gap-1">
                            <MenuHeading dataTour="tools">Tools</MenuHeading>
                            {user ? (
                                toolItems.map((item) => renderMenuButton(item))
                            ) : (
                                <LoginPrompt />
                            )}
                        </div>
                    </nav>
                </div>
            )}

            {/* About this text view */}
            {viewKind === "about" && (
                <AboutThisTextView
                    bookSlug={bookSlug}
                    activeNodeSlug={activeNodeSlug}
                />
            )}

            {/* Table of Contents view */}
            {viewKind === "toc" &&
                (toc ? (
                    <PanelToc
                        toc={toc}
                        bookSlug={bookSlug}
                        activeNodeSlug={activeNodeSlug}
                        onNavigate={onNavigate}
                    />
                ) : (
                    <div className="p-4 text-sm text-stone-400">Loading...</div>
                ))}

            {/* Sentence Details view */}
            {viewKind === "sentence" &&
                (selectedSentence ? (
                    <SentenceDetail sentence={selectedSentence} />
                ) : (
                    <div className="p-4 text-sm text-stone-400">
                        Click a sentence to see its details.
                    </div>
                ))}

            {isReferenceDirection(viewKind) && (
                <ReferencesView
                    key={viewKind}
                    bookSlug={bookSlug}
                    direction={viewKind}
                    selectedSentence={selectedSentence}
                    knownCounts={knownCounts}
                    initialKinds={resolvedView.kinds}
                    isEditor={isEditor}
                    canUpvote={isAuthenticated}
                    onEdit={handleEditResource}
                    onOpenBeside={
                        canAddPanel
                            ? (focus) =>
                                  onAddComparisonPanel(
                                      focus.bookSlug,
                                      focus.nodeSlug,
                                      focus,
                                  )
                            : undefined
                    }
                />
            )}

            {/* Compare Text view */}
            {viewKind === "compare" &&
                (!compareBookSlug ? (
                    <BookPickerView onPickBook={setCompareBookSlug} />
                ) : (
                    <CompareTocView
                        compareBookSlug={compareBookSlug}
                        onSelectNode={(nodeSlug) =>
                            onAddComparisonPanel(compareBookSlug, nodeSlug)
                        }
                        onBack={() => setCompareBookSlug(undefined)}
                    />
                ))}

            {/* Notes view */}
            {viewKind === "notes" && (
                <NotesView
                    bookSlug={bookSlug}
                    activeNodeId={activeNodeId}
                    selectedSentence={selectedSentence}
                    selectedSentenceId={selectedSentenceId}
                    onOpenNoteModal={handleOpenNoteModal}
                />
            )}

            {isAuthenticated && sentenceRange && (
                <div className="flex shrink-0 gap-2 border-t border-stone-200 bg-stone-50 px-3 py-2">
                    {isEditor && currentEnd && !pendingLink && (
                        <ActionButton
                            label="Link passage"
                            title="Link this passage to a passage in another work on Scholia"
                            icon={<AddLinkOutlined sx={{ fontSize: 16 }} />}
                            onClick={() =>
                                startLink(
                                    isReferenceDirection(viewKind)
                                        ? viewKind
                                        : "refers_to",
                                )
                            }
                        />
                    )}
                    <ActionButton
                        label={isEditor ? "Add reference" : "Suggest reference"}
                        title="Add a reference to a work outside Scholia"
                        icon={<AddOutlined sx={{ fontSize: 16 }} />}
                        onClick={handleAddResource}
                    />
                </div>
            )}

            {/* Resource create/edit modal */}
            <ResourceFormModal
                key={
                    editingResource?.id ??
                    `${modalDefaults?.direction}-${modalDefaults?.start}-${modalDefaults?.end}-${modalDefaults?.kind}`
                }
                open={resourceModalOpen}
                onClose={() => setResourceModalOpen(false)}
                bookSlug={bookSlug}
                mode={editingResource ? "edit" : "create"}
                initialData={editingResource}
                defaultDirection={modalDefaults?.direction}
                defaultSentenceStart={modalDefaults?.start}
                defaultSentenceEnd={modalDefaults?.end}
                defaultSentenceKind={modalDefaults?.kind}
                defaultQuotedText={modalDefaults?.quotedText}
                isAdmin={user?.roles?.includes("admin") ?? false}
                isEditor={isEditor}
                onStartLink={
                    isEditor && currentEnd && !editingResource
                        ? startLink
                        : undefined
                }
            />

            {linkEnds && (
                <ResourceFormModal
                    open
                    onClose={() => setLinkEnds(null)}
                    onCreated={() => setPendingLink(null)}
                    bookSlug={linkEnds.citing.bookSlug}
                    mode="create"
                    link={linkEnds}
                    defaultType="allusion"
                    isAdmin={user?.roles?.includes("admin") ?? false}
                    isEditor={isEditor}
                />
            )}

            {/* Note create/edit modal */}
            {noteModalOpen && (
                <NoteFormModal
                    key={editingNote?.id ?? `new-note-${noteModalQuotationId}`}
                    open={noteModalOpen}
                    onClose={() => setNoteModalOpen(false)}
                    bookSlug={bookSlug}
                    quotationId={noteModalQuotationId}
                    mode={editingNote ? "edit" : "create"}
                    initialData={editingNote}
                    sentenceContext={sentenceContextStr}
                />
            )}

            {UnsaveDialog}
        </aside>
    );
}

function ActionButton({
    label,
    title,
    icon,
    onClick,
}: {
    label: string;
    title: string;
    icon: React.ReactNode;
    onClick: () => void;
}) {
    return (
        <button
            type="button"
            onClick={onClick}
            title={title}
            className="inline-flex flex-1 cursor-pointer items-center justify-center gap-1.5 whitespace-nowrap rounded border border-stone-200 bg-white px-2 py-1.5 text-xs text-stone-700 transition-colors hover:bg-stone-100"
        >
            {icon}
            {label}
        </button>
    );
}

type ResourceMenuItem = {
    key: string;
    label: string;
    icon: React.ReactNode;
    onClick: () => void;
    disabled?: boolean;
    dataTour?: string;
    desktopOnly?: boolean;
};

function MenuHeading({
    children,
    dataTour,
}: {
    children: React.ReactNode;
    dataTour?: string;
}) {
    return (
        <div
            data-tour={dataTour}
            className="px-3 pt-3 pb-1 text-[11px] font-medium uppercase tracking-wider text-stone-400"
        >
            {children}
        </div>
    );
}

function LoginPrompt({ className = "" }: { className?: string }) {
    return (
        <p className={`px-3 py-2 text-sm text-stone-400 ${className}`}>
            <Link
                to="/login"
                className="text-stone-600 underline hover:text-stone-900"
            >
                Log in or create an account
            </Link>{" "}
            to start saving quotations, writing notes and articles.
        </p>
    );
}

function MenuButton({
    onClick,
    label,
    disabled,
    icon,
    dataTour,
    compact,
}: {
    onClick: () => void;
    label: string;
    disabled?: boolean;
    icon: React.ReactNode;
    dataTour?: string;
    compact?: boolean;
}) {
    const className = compact
        ? "inline-flex items-center gap-1.5 rounded-full border border-stone-200 bg-stone-50 px-3 py-1.5 text-sm text-stone-700 cursor-pointer hover:bg-stone-100 transition-colors disabled:text-stone-300 disabled:border-stone-100 disabled:bg-transparent disabled:cursor-default"
        : "flex w-full items-center gap-2 rounded px-3 py-2 text-left text-sm text-stone-700 cursor-pointer hover:bg-stone-100 transition-colors disabled:text-stone-300 disabled:hover:bg-transparent disabled:cursor-default";
    return (
        <button
            onClick={onClick}
            disabled={disabled}
            data-tour={dataTour}
            className={className}
        >
            <span className="text-stone-400">{icon}</span>
            {label}
        </button>
    );
}

function CompareTocView({
    compareBookSlug,
    onSelectNode,
    onBack,
}: {
    compareBookSlug: string;
    onSelectNode: (nodeSlug: string) => void;
    onBack: () => void;
}) {
    const { data: tocData } = useGetToc(compareBookSlug);
    const toc = tocData?.data;

    if (!toc) {
        return <div className="p-4 text-sm text-stone-400">Loading...</div>;
    }

    return (
        <>
            <div className="px-3 py-1.5 border-b border-stone-100 flex items-center">
                <button
                    onClick={onBack}
                    className="text-stone-400 hover:text-stone-600 mr-2 text-xs"
                >
                    &larr;
                </button>
                <span className="text-xs text-stone-500">Select section</span>
            </div>
            <PanelToc
                toc={toc}
                bookSlug={compareBookSlug}
                activeNodeSlug={undefined}
                onNavigate={onSelectNode}
            />
        </>
    );
}

function BookPickerView({
    onPickBook,
}: {
    onPickBook: (bookSlug: string) => void;
}) {
    const { data, isLoading, error } = useListBooks();
    const books = data?.data;

    return (
        <div className="flex-1 overflow-y-auto p-2">
            {isLoading && (
                <p className="text-stone-400 text-sm p-2">Loading...</p>
            )}
            {error ? (
                <p className="text-red-500 text-sm p-2">
                    Failed to load books.
                </p>
            ) : null}
            {books && (
                <ul className="space-y-1">
                    {books.map((book) => (
                        <li key={book.id}>
                            <button
                                onClick={() => onPickBook(book.slug)}
                                className="block w-full text-left px-2 py-1.5 rounded hover:bg-stone-100 transition-colors"
                            >
                                <div className="text-sm text-stone-900">
                                    {book.title}
                                </div>
                                <div className="text-xs text-stone-500">
                                    {book.author}
                                </div>
                            </button>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}

function PendingLinkBanner({
    from,
    current,
    onComplete,
    onCancel,
}: {
    from: LinkEnd;
    current: LinkEnd | null;
    onComplete: () => void;
    onCancel: () => void;
}) {
    const canComplete =
        !!current &&
        current.bookSlug !== from.bookSlug &&
        !sameLinkEnd(from, current);
    return (
        <div className="shrink-0 border-b border-stone-200 bg-stone-50 px-3 py-2 text-xs text-stone-600">
            <div className="flex items-start gap-1.5">
                <AddLinkOutlined sx={{ fontSize: 14, mt: "1px" }} />
                <div className="min-w-0 flex-1">
                    <div className="truncate">
                        Linking from <strong>{linkEndLabel(from)}</strong>
                    </div>
                    {!canComplete && (
                        <div className="text-stone-400">
                            {current && current.bookSlug === from.bookSlug
                                ? "Select a passage in another work."
                                : "Select the other passage."}
                        </div>
                    )}
                </div>
            </div>
            <div className="mt-1.5 flex gap-1.5 pl-5">
                {canComplete && (
                    <button
                        type="button"
                        onClick={onComplete}
                        className="cursor-pointer rounded-full border border-stone-700 bg-stone-700 px-2.5 py-0.5 text-white hover:bg-stone-800"
                    >
                        Complete link
                    </button>
                )}
                <button
                    type="button"
                    onClick={onCancel}
                    className="cursor-pointer rounded-full border border-stone-200 bg-white px-2.5 py-0.5 hover:bg-stone-100"
                >
                    Cancel
                </button>
            </div>
        </div>
    );
}
