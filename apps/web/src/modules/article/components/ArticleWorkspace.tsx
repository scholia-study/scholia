import AddOutlined from "@mui/icons-material/AddOutlined";
import ArticleOutlined from "@mui/icons-material/ArticleOutlined";
import { Button, Drawer, IconButton } from "@mui/material";
import { type ReactNode, useCallback, useState } from "react";
import { useCreateArticleDialog } from "../hooks/useCreateArticleDialog";
import { useUserArticles } from "../hooks/useUserArticles";
import { ArticleList } from "./ArticleList";

interface ArticleWorkspaceProps {
    /** Slug of the article open in the editor; absent on the overview. */
    activeSlug?: string;
    /** Status and actions of the open article, above the list. */
    actions?: ReactNode;
    /** The 2xl right column. */
    aside?: ReactNode;
    /** The editor; without it the workspace invites picking an article. */
    children?: ReactNode;
}

/**
 * The writing desk: at 2xl a sticky left panel (the open article's
 * status and actions, then the author's article list), the editor in the
 * middle and article details on the right. Below 2xl the panel shrinks
 * to a bar pinned above the editor and the list moves into a drawer.
 */
export function ArticleWorkspace({
    activeSlug,
    actions,
    aside,
    children,
}: ArticleWorkspaceProps) {
    const { articles, limits, isLoading, isEditable } = useUserArticles();
    const createDialog = useCreateArticleDialog();
    const [drawerOpen, setDrawerOpen] = useState(false);
    const canCreate = limits ? limits.current_active < limits.max_active : true;
    const listProps = {
        articles,
        limits,
        isLoading,
        activeSlug,
        isEditable,
        onCreate: createDialog.open,
    };

    // The panel is capped to the visible height of the page's scroller,
    // which starts below the site's nav bars.
    const measureTop = useCallback((node: HTMLDivElement | null) => {
        if (!node) return;
        const update = () => {
            const top =
                node.closest(".zen-scroller")?.getBoundingClientRect().top ?? 0;
            node.style.setProperty("--workspace-top", `${top}px`);
        };
        update();
        window.addEventListener("resize", update);
        return () => window.removeEventListener("resize", update);
    }, []);

    // The editor toolbar sticks just below the bar, whose height varies
    // as its buttons wrap.
    const measureBar = useCallback((node: HTMLDivElement | null) => {
        if (!node) return;
        const observer = new ResizeObserver(() => {
            node.parentElement?.style.setProperty(
                "--article-actions-h",
                `${node.offsetHeight}px`,
            );
        });
        observer.observe(node);
        return () => observer.disconnect();
    }, []);

    return (
        <div className="flex-1 bg-white">
            <div
                ref={measureTop}
                className="max-w-4xl mx-auto px-4 py-10 sm:px-8 sm:py-16 2xl:max-w-none 2xl:grid 2xl:grid-cols-[15rem_minmax(0,52rem)_15rem] 2xl:justify-center 2xl:gap-x-10"
            >
                <div
                    ref={measureBar}
                    className="zen-chrome sticky top-0 z-10 bg-white py-3 mb-3 flex items-center gap-2 sm:gap-3 2xl:top-8 2xl:self-start 2xl:py-0 2xl:mb-0 2xl:flex-col 2xl:items-stretch 2xl:gap-6 2xl:max-h-[calc(100dvh_-_var(--workspace-top,0px)_-_4rem)]"
                >
                    <IconButton
                        size="small"
                        aria-label="Articles"
                        onClick={() => setDrawerOpen(true)}
                        sx={{ display: { sm: "none" }, flexShrink: 0 }}
                    >
                        <ArticleOutlined fontSize="small" />
                    </IconButton>
                    <Button
                        size="small"
                        startIcon={<ArticleOutlined />}
                        onClick={() => setDrawerOpen(true)}
                        sx={{
                            display: {
                                xs: "none",
                                sm: "inline-flex",
                                xl: "none",
                            },
                            flexShrink: 0,
                            textTransform: "none",
                            color: "var(--color-stone-600)",
                        }}
                    >
                        Articles
                    </Button>
                    {actions && (
                        <div className="min-w-0 flex-1 2xl:flex-none 2xl:border-b 2xl:border-stone-200 2xl:pb-6">
                            {actions}
                        </div>
                    )}
                    <div className="hidden min-h-0 flex-col 2xl:flex">
                        <ArticleList {...listProps} />
                    </div>
                </div>

                <div className="min-w-0 2xl:col-start-2">
                    {children ?? (
                        <EmptyEditor
                            canCreate={canCreate}
                            onCreate={createDialog.open}
                            onBrowse={() => setDrawerOpen(true)}
                        />
                    )}
                </div>

                {aside && (
                    <aside className="zen-chrome hidden 2xl:block 2xl:col-start-3">
                        <div className="sticky top-8 space-y-6">{aside}</div>
                    </aside>
                )}
            </div>

            <Drawer
                anchor="left"
                open={drawerOpen}
                onClose={() => setDrawerOpen(false)}
            >
                <div className="flex h-full w-72 flex-col p-4">
                    <ArticleList
                        {...listProps}
                        onNavigate={() => setDrawerOpen(false)}
                    />
                </div>
            </Drawer>

            {createDialog.dialog}
        </div>
    );
}

const SKETCH_LINES = [
    100, 97, 99, 92, 100, 64, 0, 98, 100, 95, 99, 88, 0, 100, 96, 72,
];

function EmptyEditor({
    canCreate,
    onCreate,
    onBrowse,
}: {
    canCreate: boolean;
    onCreate: () => void;
    onBrowse: () => void;
}) {
    return (
        <div className="relative">
            <div aria-hidden className="pointer-events-none select-none">
                <div className="mb-6 h-9 w-2/3 rounded bg-stone-100" />
                <div className="mb-6 h-11 rounded bg-stone-100" />
                <div className="space-y-3 px-3">
                    {SKETCH_LINES.map((width, i) => (
                        <div
                            key={i}
                            className={
                                width ? "h-3 rounded bg-stone-100" : "h-3"
                            }
                            style={{ width: `${width}%` }}
                        />
                    ))}
                </div>
            </div>
            <div className="absolute inset-0 flex justify-center bg-linear-to-b from-white/30 to-white pt-28">
                <div className="max-w-xs text-center">
                    <p className="font-serif text-lg text-stone-800">
                        No article open
                    </p>
                    <p className="mt-2 text-sm text-stone-500">
                        <span className="hidden 2xl:inline">
                            Choose an article on the left, or create a new one
                            to get started.
                        </span>
                        <span className="2xl:hidden">
                            Choose an article from your list, or create a new
                            one to get started.
                        </span>
                    </p>
                    <div className="mt-5 flex justify-center gap-2">
                        <Button
                            size="small"
                            variant="contained"
                            startIcon={<AddOutlined />}
                            disabled={!canCreate}
                            onClick={onCreate}
                            sx={{ textTransform: "none" }}
                        >
                            New article
                        </Button>
                        <Button
                            size="small"
                            variant="outlined"
                            onClick={onBrowse}
                            sx={{
                                display: { xl: "none" },
                                textTransform: "none",
                            }}
                        >
                            Browse articles
                        </Button>
                    </div>
                </div>
            </div>
        </div>
    );
}
