import AddOutlined from "@mui/icons-material/AddOutlined";
import HideSourceOutlined from "@mui/icons-material/HideSourceOutlined";
import StarOutlined from "@mui/icons-material/StarOutlined";
import { IconButton } from "@mui/material";
import { useQueryClient } from "@tanstack/react-query";
import { useMemo, useState } from "react";
import toast from "react-hot-toast";
import { useListArticleReferencesInfinite } from "../../../api/articles/articles";
import { useGetBook } from "../../../api/books/books";
import type {
    ReferenceDirection,
    ResourceResponse,
    SentenceKind,
} from "../../../api/model";
import {
    getListResourcesQueryKey,
    useDeleteResource,
    useListResources,
} from "../../../api/resources/resources";
import {
    DIRECTION_LABELS,
    KIND_COLORS,
    KIND_LABELS,
    REFERENCE_KINDS,
    type ReferenceKind,
    type ReferenceOrigin,
} from "../references";
import { getSentenceRange, type ReaderSelection } from "../selection";
import { ArticleReferenceEntry } from "./ArticleReferenceEntry";
import { type PassageFocus, ReferenceEntry } from "./ReferenceEntry";

const ARTICLE_PAGE_SIZE = 20;

const ORIGIN_LABELS: Record<ReferenceOrigin, string> = {
    all: "All",
    scholia: "On Scholia",
    external: "External",
};

interface ReferencesViewProps {
    bookSlug: string;
    direction: ReferenceDirection;
    selectedSentence: ReaderSelection;
    /** Kinds to show on open; every kind when absent. */
    initialKinds?: ReferenceKind[];
    isEditor: boolean;
    /** Any authenticated user may contribute; non-editors submit for review. */
    canContribute: boolean;
    onAdd: (
        direction: ReferenceDirection,
        start: number,
        end: number | undefined,
        kind: SentenceKind,
    ) => void;
    onEdit: (resource: ResourceResponse) => void;
    onOpenBeside?: (focus: PassageFocus) => void;
}

/**
 * One direction's references for the selection: resources (external sources
 * and passage links) and, for Referenced by, the platform articles quoting
 * it — one list, chipped by kind and filtered by kind and origin.
 */
export function ReferencesView({
    bookSlug,
    direction,
    selectedSentence,
    initialKinds,
    isEditor,
    canContribute,
    onAdd,
    onEdit,
    onOpenBeside,
}: ReferencesViewProps) {
    const kindsOffered = REFERENCE_KINDS[direction];
    const [kinds, setKinds] = useState<ReferenceKind[]>(
        initialKinds?.filter((k) => kindsOffered.includes(k)) ?? kindsOffered,
    );
    const [origin, setOrigin] = useState<ReferenceOrigin>("all");
    const [searchQuery, setSearchQuery] = useState("");
    const [featuredOnly, setFeaturedOnly] = useState(false);
    const [hideOtherEditions, setHideOtherEditions] = useState(false);

    const range = getSentenceRange(selectedSentence);
    const rangeParams = {
        start: range?.start ?? 0,
        end: range?.end ?? 0,
        kind: range?.kind ?? "body",
    };

    // Warm cache hit — TextPanel fetches the same book detail.
    const { data: bookData } = useGetBook(bookSlug);
    const bookLanguage = bookData?.data?.language;

    const { data, isLoading } = useListResources(bookSlug, rangeParams, {
        query: { enabled: !!range },
    });

    const showArticles =
        direction === "referenced_by" &&
        kinds.includes("article") &&
        origin !== "external" &&
        !featuredOnly;
    const {
        data: articlePages,
        isLoading: articlesLoading,
        fetchNextPage,
        hasNextPage,
        isFetchingNextPage,
    } = useListArticleReferencesInfinite(
        bookSlug,
        { ...rangeParams, limit: ARTICLE_PAGE_SIZE },
        {
            query: {
                enabled: !!range && showArticles,
                initialPageParam: 0,
                getNextPageParam: (lastPage, allPages) => {
                    const fetched = allPages.reduce(
                        (n, page) => n + (page.data?.articles.length ?? 0),
                        0,
                    );
                    const total = lastPage.data?.total ?? 0;
                    return fetched < total ? fetched : undefined;
                },
            },
        },
    );

    const queryClient = useQueryClient();
    const deleteMutation = useDeleteResource({
        mutation: {
            onSuccess: () => {
                toast.success("Resource archived");
                if (range) {
                    queryClient.invalidateQueries({
                        queryKey: getListResourcesQueryKey(
                            bookSlug,
                            rangeParams,
                        ),
                    });
                }
            },
            onError: () => {
                toast.error("Failed to delete resource");
            },
        },
    });

    const query = searchQuery.trim().toLowerCase();

    const resources = useMemo(
        () =>
            (data?.data?.resources ?? []).filter((r) => {
                if (r.direction !== direction) return false;
                if (!kinds.includes(r.resource_type)) return false;
                if (origin === "scholia" && !r.linked_passage) return false;
                if (origin === "external" && r.linked_passage) return false;
                if (featuredOnly && !r.is_featured) return false;
                // Entries projected from sibling editions (ADR 0008) stay
                // one toggle away rather than being suppressed server-side.
                if (hideOtherEditions && r.is_projected) return false;
                if (query) {
                    const titles = [
                        r.source?.title,
                        r.linked_passage?.book_title,
                        ...(r.source?.persons.map((p) => p.name) ?? []),
                    ];
                    return titles.some((t) => t?.toLowerCase().includes(query));
                }
                return true;
            }),
        [
            data,
            direction,
            kinds,
            origin,
            featuredOnly,
            hideOtherEditions,
            query,
        ],
    );

    const articles = useMemo(() => {
        if (!showArticles) return [];
        const all =
            articlePages?.pages.flatMap((page) => page.data?.articles ?? []) ??
            [];
        return all.filter(
            (a) =>
                (!hideOtherEditions ||
                    a.origins.some((o) => o.book_slug === bookSlug)) &&
                (!query ||
                    a.title.toLowerCase().includes(query) ||
                    a.author_display_name.toLowerCase().includes(query)),
        );
    }, [articlePages, showArticles, hideOtherEditions, query, bookSlug]);
    const articleTotal = articlePages?.pages.at(-1)?.data?.total ?? 0;
    const articlesFetched =
        articlePages?.pages.reduce(
            (n, page) => n + (page.data?.articles.length ?? 0),
            0,
        ) ?? 0;

    const label = DIRECTION_LABELS[direction].toLowerCase();

    if (!range) {
        return (
            <div className="flex-1 overflow-y-auto p-4">
                <p className="text-sm text-stone-400">
                    Select a sentence to see what it is {label}.
                </p>
            </div>
        );
    }

    const handleDelete = (resource: ResourceResponse) => {
        if (window.confirm("Archive this resource entry?")) {
            deleteMutation.mutate({ slug: bookSlug, id: resource.id });
        }
    };

    const toggleKind = (kind: ReferenceKind) =>
        setKinds((current) =>
            current.includes(kind)
                ? current.filter((k) => k !== kind)
                : kindsOffered.filter((k) => k === kind || current.includes(k)),
        );

    const loading = isLoading || (showArticles && articlesLoading);
    const empty = !loading && resources.length === 0 && articles.length === 0;
    const filtered =
        query ||
        featuredOnly ||
        hideOtherEditions ||
        origin !== "all" ||
        kinds.length !== kindsOffered.length;

    return (
        <div className="flex flex-1 flex-col overflow-y-auto">
            <div className="shrink-0 space-y-1.5 border-b border-stone-100 px-3 py-2">
                <div className="flex items-center gap-2">
                    <input
                        type="text"
                        placeholder="Search by author or title..."
                        value={searchQuery}
                        onChange={(e) => setSearchQuery(e.target.value)}
                        className="flex-1 rounded border border-stone-200 bg-white px-2 py-1 text-xs text-stone-700 placeholder:text-stone-300 focus:border-stone-400 focus:outline-none"
                    />
                    <IconButton
                        size="small"
                        onClick={() => setFeaturedOnly(!featuredOnly)}
                        title={featuredOnly ? "Show all" : "Show featured only"}
                        sx={{
                            color: featuredOnly
                                ? "rgb(202 138 4)"
                                : "var(--color-stone-400)",
                        }}
                    >
                        <StarOutlined fontSize="small" />
                    </IconButton>
                    <IconButton
                        size="small"
                        onClick={() => setHideOtherEditions(!hideOtherEditions)}
                        title={
                            hideOtherEditions
                                ? "Show entries from all editions"
                                : "Hide entries from other editions"
                        }
                        sx={{
                            color: hideOtherEditions
                                ? "rgb(67 56 202)"
                                : "var(--color-stone-400)",
                        }}
                    >
                        <HideSourceOutlined fontSize="small" />
                    </IconButton>
                    {canContribute && (
                        <IconButton
                            size="small"
                            onClick={() =>
                                onAdd(
                                    direction,
                                    range.start,
                                    range.start !== range.end
                                        ? range.end
                                        : undefined,
                                    range.kind,
                                )
                            }
                            title={isEditor ? "Add entry" : "Suggest a source"}
                        >
                            <AddOutlined fontSize="small" />
                        </IconButton>
                    )}
                </div>
                <div className="flex flex-wrap items-center gap-1">
                    {kindsOffered.map((kind) => (
                        <FilterChip
                            key={kind}
                            label={KIND_LABELS[kind]}
                            active={kinds.includes(kind)}
                            color={KIND_COLORS[kind]}
                            onClick={() => toggleKind(kind)}
                        />
                    ))}
                </div>
                <fieldset
                    className="m-0 flex w-fit overflow-hidden rounded border border-stone-200 p-0 text-[11px]"
                    aria-label="Origin"
                >
                    {(Object.keys(ORIGIN_LABELS) as ReferenceOrigin[]).map(
                        (o) => (
                            <button
                                key={o}
                                type="button"
                                aria-pressed={origin === o}
                                onClick={() => setOrigin(o)}
                                className={`cursor-pointer px-2 py-0.5 transition-colors ${
                                    origin === o
                                        ? "bg-stone-700 text-white"
                                        : "text-stone-500 hover:bg-stone-100"
                                }`}
                            >
                                {ORIGIN_LABELS[o]}
                            </button>
                        ),
                    )}
                </fieldset>
            </div>

            <div className="flex-1 space-y-1.5 overflow-y-auto p-2">
                {loading && (
                    <p className="p-2 text-sm text-stone-400">Loading...</p>
                )}

                {empty && (
                    <p className="p-2 text-sm text-stone-400">
                        {filtered
                            ? "No matching entries."
                            : `Nothing is ${label} this selection yet.`}
                    </p>
                )}

                {resources.map((resource) => (
                    <ReferenceEntry
                        key={resource.id}
                        resource={resource}
                        isEditor={isEditor}
                        bookLanguage={bookLanguage}
                        onEdit={onEdit}
                        onDelete={handleDelete}
                        onOpenBeside={onOpenBeside}
                    />
                ))}

                {articles.map((article) => (
                    <ArticleReferenceEntry
                        key={article.id}
                        article={article}
                        bookSlug={bookSlug}
                        bookLanguage={bookLanguage}
                    />
                ))}

                {showArticles && hasNextPage && (
                    <button
                        type="button"
                        onClick={() => fetchNextPage()}
                        disabled={isFetchingNextPage}
                        className="w-full py-1.5 text-xs text-stone-500 hover:text-stone-700 disabled:opacity-50"
                    >
                        {isFetchingNextPage
                            ? "Loading..."
                            : `Show more articles (${articleTotal - articlesFetched} remaining)`}
                    </button>
                )}
            </div>
        </div>
    );
}

function FilterChip({
    label,
    active,
    color,
    onClick,
}: {
    label: string;
    active: boolean;
    color: string;
    onClick: () => void;
}) {
    return (
        <button
            type="button"
            aria-pressed={active}
            onClick={onClick}
            className={`cursor-pointer rounded-full border px-2 py-0.5 text-[11px] transition-colors ${
                active
                    ? ""
                    : "border-stone-200 text-stone-400 hover:text-stone-600"
            }`}
            style={active ? { borderColor: color, color } : undefined}
        >
            {label}
        </button>
    );
}
