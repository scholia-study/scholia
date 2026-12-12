import ArchiveOutlined from "@mui/icons-material/ArchiveOutlined";
import CloudDoneOutlined from "@mui/icons-material/CloudDoneOutlined";
import CloudSyncOutlined from "@mui/icons-material/CloudSyncOutlined";
import CloudUploadOutlined from "@mui/icons-material/CloudUploadOutlined";
import HistoryOutlined from "@mui/icons-material/HistoryOutlined";
import MoreHoriz from "@mui/icons-material/MoreHoriz";
import OpenInNew from "@mui/icons-material/OpenInNew";
import PublishOutlined from "@mui/icons-material/PublishOutlined";
import RateReviewOutlined from "@mui/icons-material/RateReviewOutlined";
import {
    Box,
    Button,
    IconButton,
    ListItemIcon,
    ListItemText,
    Menu,
    MenuItem,
    Tooltip,
} from "@mui/material";
import { Link, useNavigate } from "@tanstack/react-router";
import { type ReactNode, useState } from "react";
import type { ArticleDetailResponse, ArticleStatus } from "#/api/model";
import { publishedArticlePath } from "../publishedArticleLink";
import { ArticleQuotingToggle } from "./ArticleQuotingToggle";

export type SaveStatus = "saved" | "saving" | "unsaved" | "failed";

/**
 * `primary` is the one action that stays on the bar at every width;
 * `secondary` stacks under it in the 2xl rail; `quiet` sits apart at the
 * rail's foot. Below 2xl everything but the primary folds into a menu.
 */
type Emphasis = "primary" | "secondary" | "quiet";

interface EditorAction {
    key: string;
    label: string;
    icon: ReactNode;
    emphasis: Emphasis;
    onClick?: () => void;
    href?: string;
    disabled?: boolean;
}

interface ArticleEditorActionsProps {
    article: ArticleDetailResponse;
    slug: string;
    saveStatus: SaveStatus;
    isReadOnly: boolean;
    canManageQuoting: boolean;
    onSaveNow: () => void;
    onPublish: () => void;
    publishPending: boolean;
    onArchive: () => void;
    archivePending: boolean;
    /** Absent while a review is pending or the article is archived. */
    onRequestReview?: () => void;
}

export const STATUS_DOT: Record<ArticleStatus, string> = {
    draft: "bg-stone-400",
    published: "bg-emerald-500",
    archived: "bg-amber-500",
};

const STATUS_LABEL: Record<ArticleDetailResponse["status"], string> = {
    draft: "Draft",
    published: "Published",
    archived: "Archived",
};

const RAIL_ONLY = { display: { xs: "none", xl: "inline-flex" } };
/** On the narrowest screens the primary action shows its icon only. */
const PRIMARY_LABELLED = { display: { xs: "none", sm: "inline-flex" } };

export function ArticleEditorActions({
    article,
    slug,
    saveStatus,
    isReadOnly,
    canManageQuoting,
    onSaveNow,
    onPublish,
    publishPending,
    onArchive,
    archivePending,
    onRequestReview,
}: ArticleEditorActionsProps) {
    const navigate = useNavigate();
    const isDraft = article.status === "draft";
    const isPublished = article.status === "published";
    const pastReviewId =
        !article.pending_review_request_id && article.latest_review_request_id;

    const actions: EditorAction[] = [];
    if (isDraft) {
        actions.push({
            key: "publish",
            label: "Publish",
            icon: <PublishOutlined />,
            emphasis: "primary",
            onClick: onPublish,
            disabled: isReadOnly || publishPending,
        });
    }
    if (onRequestReview) {
        actions.push({
            key: "review",
            label: "Request review",
            icon: <RateReviewOutlined />,
            emphasis: isDraft ? "secondary" : "primary",
            onClick: onRequestReview,
        });
    }
    if (isPublished) {
        actions.push({
            key: "view",
            label: "View published",
            icon: <OpenInNew />,
            emphasis: "secondary",
            href: publishedArticlePath({ slug, blog_post: article.blog_post }),
        });
    }
    if (pastReviewId) {
        actions.push({
            key: "past-reviews",
            label: "Past reviews",
            icon: <HistoryOutlined />,
            emphasis: "quiet",
            onClick: () =>
                navigate({
                    to: "/articles/review/$requestId",
                    params: { requestId: pastReviewId },
                }),
        });
    }
    if (isPublished) {
        actions.push({
            key: "archive",
            label: "Archive…",
            icon: <ArchiveOutlined />,
            emphasis: "quiet",
            onClick: onArchive,
            disabled: archivePending,
        });
    }

    const primary = actions.find((a) => a.emphasis === "primary");
    const prominent = actions.filter((a) => a.emphasis !== "quiet");
    const quiet = actions.filter((a) => a.emphasis === "quiet");
    const folded = actions.filter((a) => a.emphasis !== "primary");

    return (
        <div className="flex items-center justify-between gap-2 sm:gap-3 2xl:flex-col 2xl:items-stretch 2xl:gap-5">
            <section
                aria-label="Article status"
                className="min-w-0 flex flex-wrap items-center gap-x-3 gap-y-1 2xl:flex-col 2xl:items-start 2xl:gap-2"
            >
                <RailLabel>Status</RailLabel>
                <div className="flex items-center gap-2 text-xs">
                    <span
                        aria-hidden
                        className={`size-2 rounded-full ${STATUS_DOT[article.status]}`}
                    />
                    <span className="text-stone-700">
                        {STATUS_LABEL[article.status]}
                    </span>
                    <span aria-hidden className="text-stone-300">
                        ·
                    </span>
                    {isReadOnly ? (
                        <span className="text-stone-400">Read-only</span>
                    ) : (
                        <SaveStatusIcon
                            status={saveStatus}
                            onRetry={onSaveNow}
                        />
                    )}
                </div>
                {article.pending_review_request_id && (
                    <Link
                        to="/articles/review/$requestId"
                        params={{
                            requestId: article.pending_review_request_id,
                        }}
                        className="text-xs text-sky-700 hover:underline"
                    >
                        In review — view
                    </Link>
                )}
                {canManageQuoting && (
                    <ArticleQuotingToggle
                        articleSlug={slug}
                        quotingDisabled={article.quoting_disabled}
                    />
                )}
            </section>

            {actions.length > 0 && (
                <section
                    aria-label="Article actions"
                    className="flex shrink-0 items-center gap-1 2xl:flex-col 2xl:items-stretch 2xl:gap-2 2xl:border-t 2xl:border-stone-200 2xl:pt-5"
                >
                    <RailLabel>Actions</RailLabel>
                    {primary && (
                        <Tooltip title={primary.label} disableInteractive>
                            <Box
                                component="span"
                                sx={{ display: { sm: "none" } }}
                            >
                                <Button
                                    size="small"
                                    variant="contained"
                                    aria-label={primary.label}
                                    onClick={primary.onClick}
                                    disabled={primary.disabled}
                                    {...linkProps(primary)}
                                    sx={{ minWidth: 0, px: 1 }}
                                >
                                    {primary.icon}
                                </Button>
                            </Box>
                        </Tooltip>
                    )}
                    {prominent.map((action) => (
                        <Button
                            key={action.key}
                            size="small"
                            variant={
                                action.emphasis === "primary"
                                    ? "contained"
                                    : "outlined"
                            }
                            startIcon={action.icon}
                            onClick={action.onClick}
                            disabled={action.disabled}
                            {...linkProps(action)}
                            sx={{
                                textTransform: "none",
                                whiteSpace: "nowrap",
                                justifyContent: { xl: "flex-start" },
                                ...(action.emphasis === "primary"
                                    ? PRIMARY_LABELLED
                                    : RAIL_ONLY),
                            }}
                        >
                            {action.label}
                        </Button>
                    ))}
                    {quiet.length > 0 && (
                        <div className="hidden 2xl:flex flex-col items-start border-t border-stone-200 pt-3 mt-3">
                            {quiet.map((action) => (
                                <Button
                                    key={action.key}
                                    size="small"
                                    startIcon={action.icon}
                                    onClick={action.onClick}
                                    disabled={action.disabled}
                                    sx={{
                                        textTransform: "none",
                                        color: "var(--color-stone-500)",
                                    }}
                                >
                                    {action.label}
                                </Button>
                            ))}
                        </div>
                    )}
                    {folded.length > 0 && <OverflowMenu actions={folded} />}
                </section>
            )}
        </div>
    );
}

function linkProps(action: EditorAction) {
    return action.href
        ? {
              href: action.href,
              target: "_blank",
              rel: "noopener",
          }
        : {};
}

function RailLabel({ children }: { children: ReactNode }) {
    return (
        <p className="hidden 2xl:block text-[0.65rem] uppercase tracking-widest text-stone-400">
            {children}
        </p>
    );
}

const SAVE_ICONS: Record<
    "done" | "sync" | "pending",
    { Icon: typeof CloudDoneOutlined; className?: string }
> = {
    done: { Icon: CloudDoneOutlined },
    sync: { Icon: CloudSyncOutlined, className: "motion-safe:animate-pulse" },
    pending: { Icon: CloudUploadOutlined },
};

const SAVE_STATUS_DISPLAY: Record<
    SaveStatus,
    { label: string; icon: keyof typeof SAVE_ICONS }
> = {
    saved: { label: "All changes saved", icon: "done" },
    saving: { label: "Saving…", icon: "sync" },
    unsaved: { label: "Unsaved changes", icon: "pending" },
    failed: { label: "Unsaved changes", icon: "pending" },
};

/**
 * Autosave runs on every edit, so normally this only reports. A failed
 * save (announced by toast) adds a "Save now" button; the next edit also
 * retries.
 */
export function SaveStatusIcon({
    status,
    onRetry,
}: {
    status: SaveStatus;
    onRetry: () => void;
}) {
    const { label, icon } = SAVE_STATUS_DISPLAY[status];
    return (
        <span className="inline-flex items-center gap-2 text-xs">
            <Tooltip title={label} disableInteractive>
                {/* Every icon stays mounted in one grid cell so state changes
                    cross-fade instead of swapping. */}
                <output
                    aria-label={label}
                    className="inline-grid text-stone-400"
                >
                    {Object.entries(SAVE_ICONS).map(
                        ([key, { Icon, className }]) => (
                            <span
                                key={key}
                                aria-hidden
                                className={`[grid-area:1/1] inline-flex motion-safe:transition-opacity motion-safe:duration-300 ${
                                    key === icon ? "opacity-100" : "opacity-0"
                                }`}
                            >
                                <Icon
                                    sx={{ fontSize: 20 }}
                                    className={className}
                                />
                            </span>
                        ),
                    )}
                </output>
            </Tooltip>
            {status === "failed" && (
                <button
                    type="button"
                    onClick={onRetry}
                    title="Save now (Ctrl+S / ⌘S)"
                    className="text-stone-600 underline underline-offset-2 hover:text-stone-900"
                >
                    Save now
                </button>
            )}
        </span>
    );
}

function OverflowMenu({ actions }: { actions: EditorAction[] }) {
    const [anchorEl, setAnchorEl] = useState<HTMLElement | null>(null);
    const close = () => setAnchorEl(null);
    return (
        <>
            <IconButton
                size="small"
                aria-label="More actions"
                onClick={(e) => setAnchorEl(e.currentTarget)}
                sx={{ display: { xl: "none" } }}
            >
                <MoreHoriz fontSize="small" />
            </IconButton>
            <Menu anchorEl={anchorEl} open={!!anchorEl} onClose={close}>
                {actions.map((action) => (
                    <MenuItem
                        key={action.key}
                        disabled={action.disabled}
                        onClick={() => {
                            close();
                            action.onClick?.();
                        }}
                        {...(action.href
                            ? { component: "a", ...linkProps(action) }
                            : {})}
                        dense
                    >
                        <ListItemIcon>{action.icon}</ListItemIcon>
                        <ListItemText>{action.label}</ListItemText>
                    </MenuItem>
                ))}
            </Menu>
        </>
    );
}
