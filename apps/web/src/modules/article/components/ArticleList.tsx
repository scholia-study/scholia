import AddOutlined from "@mui/icons-material/AddOutlined";
import { IconButton, MenuItem, Select, Tooltip } from "@mui/material";
import { useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import { useEffect, useMemo, useRef } from "react";
import { getGetUserArticleQueryOptions } from "#/api/articles/articles";
import type { ArticleLimitsResponse, ArticleResponse } from "#/api/model";
import { LOC_STORAGE_KEYS, useLocalStorageState } from "#/hooks/local-storage";
import { STATUS_DOT } from "./ArticleEditorActions";

type SortKey = "updated" | "created";

const SORT_LABEL: Record<SortKey, string> = {
    updated: "Recently updated",
    created: "Recently created",
};

interface ArticleListProps {
    articles: ArticleResponse[];
    limits?: ArticleLimitsResponse;
    isLoading: boolean;
    activeSlug?: string;
    isEditable: (id: string) => boolean;
    onCreate: () => void;
    /** Called after a row is chosen, e.g. to close the drawer holding the list. */
    onNavigate?: () => void;
}

export function ArticleList({
    articles,
    limits,
    isLoading,
    activeSlug,
    isEditable,
    onCreate,
    onNavigate,
}: ArticleListProps) {
    const queryClient = useQueryClient();
    const [storedSort, setSort] = useLocalStorageState(
        LOC_STORAGE_KEYS.articleListSort,
        "updated",
    );
    const sort: SortKey = storedSort === "created" ? "created" : "updated";
    const [storedShowArchived, setStoredShowArchived] = useLocalStorageState(
        LOC_STORAGE_KEYS.articleListShowArchived,
        "false",
    );
    const showArchived = storedShowArchived === "true";

    const archivedCount = articles.filter(
        (a) => a.status === "archived",
    ).length;
    const visible = useMemo(() => {
        const at = (a: ArticleResponse) =>
            new Date(
                sort === "updated" ? a.updated_at : a.created_at,
            ).getTime();
        return articles
            .filter(
                (a) =>
                    showArchived ||
                    a.status !== "archived" ||
                    a.slug === activeSlug,
            )
            .sort((a, b) => at(b) - at(a));
    }, [articles, sort, showArchived, activeSlug]);

    const canCreate = limits ? limits.current_active < limits.max_active : true;
    const showUsage = limits ? limits.max_active <= 50 : false;

    const listRef = useRef<HTMLUListElement>(null);
    // biome-ignore lint/correctness/useExhaustiveDependencies: bring the open article into view whenever it changes or the list first fills
    useEffect(() => {
        listRef.current
            ?.querySelector("[aria-current='page']")
            ?.scrollIntoView({ block: "nearest" });
    }, [activeSlug, isLoading]);

    return (
        <nav aria-label="Your articles" className="flex min-h-0 flex-col">
            <div className="flex items-center justify-between">
                <p className="text-[0.65rem] uppercase tracking-widest text-stone-400">
                    Articles
                </p>
                <Tooltip
                    title={
                        canCreate
                            ? "New article"
                            : "Active article limit reached — archive one or upgrade your plan"
                    }
                    disableInteractive
                >
                    <span>
                        <IconButton
                            size="small"
                            aria-label="New article"
                            disabled={!canCreate}
                            onClick={onCreate}
                        >
                            <AddOutlined fontSize="small" />
                        </IconButton>
                    </span>
                </Tooltip>
            </div>
            <Select
                variant="standard"
                disableUnderline
                value={sort}
                onChange={(e) => setSort(e.target.value)}
                inputProps={{ "aria-label": "Sort articles" }}
                sx={{
                    alignSelf: "flex-start",
                    mb: 1,
                    fontSize: "0.75rem",
                    color: "var(--color-stone-500)",
                }}
            >
                {(Object.keys(SORT_LABEL) as SortKey[]).map((key) => (
                    <MenuItem key={key} value={key} dense>
                        {SORT_LABEL[key]}
                    </MenuItem>
                ))}
            </Select>

            {isLoading ? (
                <p className="text-xs text-stone-400">Loading…</p>
            ) : visible.length === 0 ? (
                <p className="text-xs text-stone-400">No articles yet.</p>
            ) : (
                <ul
                    ref={listRef}
                    className="-mx-2 min-h-0 flex-1 space-y-0.5 overflow-y-auto"
                >
                    {visible.map((article) => (
                        <li key={article.id}>
                            <ArticleListRow
                                article={article}
                                active={article.slug === activeSlug}
                                muted={
                                    article.status === "archived" ||
                                    !isEditable(article.id)
                                }
                                when={
                                    sort === "updated"
                                        ? `Edited ${formatWhen(article.updated_at)}`
                                        : `Created ${formatWhen(article.created_at)}`
                                }
                                onPrefetch={() =>
                                    queryClient.prefetchQuery(
                                        getGetUserArticleQueryOptions(
                                            article.slug,
                                        ),
                                    )
                                }
                                onNavigate={onNavigate}
                            />
                        </li>
                    ))}
                </ul>
            )}

            {(archivedCount > 0 || showUsage) && (
                <div className="mt-3 flex items-center justify-between gap-2 border-t border-stone-200 pt-3 text-xs text-stone-400">
                    {archivedCount > 0 ? (
                        <button
                            type="button"
                            onClick={() =>
                                setStoredShowArchived(String(!showArchived))
                            }
                            className="hover:text-stone-700"
                        >
                            {showArchived
                                ? "Hide archived"
                                : `Show archived (${archivedCount})`}
                        </button>
                    ) : (
                        <span />
                    )}
                    {showUsage && limits && (
                        <span title="Active articles on your plan">
                            {limits.current_active}/{limits.max_active} active
                        </span>
                    )}
                </div>
            )}
        </nav>
    );
}

function ArticleListRow({
    article,
    active,
    muted,
    when,
    onPrefetch,
    onNavigate,
}: {
    article: ArticleResponse;
    active: boolean;
    muted: boolean;
    when: string;
    onPrefetch: () => void;
    onNavigate?: () => void;
}) {
    return (
        <Link
            to="/user/articles/$slug"
            params={{ slug: article.slug }}
            aria-current={active ? "page" : undefined}
            onMouseEnter={onPrefetch}
            onFocus={onPrefetch}
            onClick={onNavigate}
            className={`block rounded px-2 py-1.5 ${
                active ? "bg-stone-200" : "hover:bg-stone-100"
            }`}
        >
            <span className="flex items-center gap-2">
                <span
                    aria-hidden
                    className={`size-1.5 shrink-0 rounded-full ${STATUS_DOT[article.status]}`}
                />
                <span
                    className={`truncate text-sm ${
                        muted ? "text-stone-400" : "text-stone-800"
                    }`}
                >
                    {article.title || "Untitled"}
                </span>
            </span>
            <span className="mt-0.5 flex items-center gap-2 pl-3.5 text-[0.7rem] text-stone-400">
                {when}
                {article.pending_review_request_id && (
                    <span className="text-sky-700">In review</span>
                )}
            </span>
        </Link>
    );
}

const relative = new Intl.RelativeTimeFormat(undefined, {
    numeric: "auto",
    style: "short",
});

function formatWhen(iso: string) {
    const date = new Date(iso);
    const minutes = Math.round((Date.now() - date.getTime()) / 60_000);
    if (minutes < 1) return "just now";
    if (minutes < 60) return relative.format(-minutes, "minute");
    const hours = Math.round(minutes / 60);
    if (hours < 24) return relative.format(-hours, "hour");
    const days = Math.round(hours / 24);
    if (days < 7) return relative.format(-days, "day");
    return date.toLocaleDateString(undefined, {
        day: "numeric",
        month: "short",
        year:
            date.getFullYear() === new Date().getFullYear()
                ? undefined
                : "numeric",
    });
}
