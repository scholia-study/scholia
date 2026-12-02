import AddOutlined from "@mui/icons-material/AddOutlined";
import ArchiveOutlined from "@mui/icons-material/ArchiveOutlined";
import EditOutlined from "@mui/icons-material/EditOutlined";
import PublishOutlined from "@mui/icons-material/PublishOutlined";
import {
    Button,
    Chip,
    Dialog,
    DialogActions,
    DialogContent,
    DialogTitle,
    IconButton,
    Paper,
    Tab,
    Tabs,
    TextField,
    Tooltip,
} from "@mui/material";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link, useNavigate } from "@tanstack/react-router";
import { useMemo, useState } from "react";
import toast from "react-hot-toast";
import {
    getListUserArticlesQueryKey,
    useArchiveArticle,
    useCreateArticle,
    useListUserArticles,
    usePublishArticle,
} from "../api/articles/articles";
import { FetchError } from "../api/fetcher";
import type { ArticleResponse } from "../api/model";
import { useAuth } from "../hooks/useAuth";
import {
    useArchiveArticleDialog,
    usePublishArticleDialog,
} from "../modules/article";

export const Route = createFileRoute("/_auth/user/articles/")({
    component: ArticlesPage,
});

const STATUS_TABS = ["all", "draft", "published", "archived"] as const;

function statusColor(status: string) {
    switch (status) {
        case "published":
            return "success";
        case "draft":
            return "default";
        case "archived":
            return "warning";
        default:
            return "default";
    }
}

function ArticlesPage() {
    const navigate = useNavigate();
    const queryClient = useQueryClient();
    const [statusTab, setStatusTab] = useState<string>("all");
    const [createDialogOpen, setCreateDialogOpen] = useState(false);
    const [newTitle, setNewTitle] = useState("");

    const { hasPermission } = useAuth();
    const hasUnlimitedArticles = hasPermission("articles_limit_1000");

    const { data: articlesData, isLoading } = useListUserArticles({});
    const articles = articlesData?.data?.articles ?? [];
    const limits = articlesData?.data?.limits;

    const editableIds = useMemo(() => {
        if (hasUnlimitedArticles) return null;
        const cap = limits?.max_active ?? 5;
        const oldestActive = articles
            .filter((a) => a.status !== "archived")
            .slice()
            .sort(
                (a, b) =>
                    new Date(a.created_at).getTime() -
                    new Date(b.created_at).getTime(),
            )
            .slice(0, cap)
            .map((a) => a.id);
        return new Set(oldestActive);
    }, [articles, limits, hasUnlimitedArticles]);

    const isEditable = (id: string) =>
        editableIds === null || editableIds.has(id);

    const counts = useMemo(() => {
        const c: Record<string, number> = {
            all: articles.length,
            draft: 0,
            published: 0,
            archived: 0,
        };
        for (const a of articles) {
            if (a.status in c) c[a.status]++;
        }
        return c;
    }, [articles]);

    const filtered = useMemo(() => {
        const list =
            statusTab === "all"
                ? articles
                : articles.filter((a) => a.status === statusTab);
        return [...list].sort((a, b) => {
            if (statusTab === "all") {
                const aArch = a.status === "archived" ? 1 : 0;
                const bArch = b.status === "archived" ? 1 : 0;
                if (aArch !== bArch) return aArch - bArch;
            }
            return (
                new Date(b.created_at).getTime() -
                new Date(a.created_at).getTime()
            );
        });
    }, [articles, statusTab]);

    const createMutation = useCreateArticle();
    const publishMutation = usePublishArticle();
    const archiveMutation = useArchiveArticle();

    const publishDialog = usePublishArticleDialog({
        onConfirm: async (slug) => {
            await publishMutation.mutateAsync({ slug });
            queryClient.invalidateQueries({
                queryKey: getListUserArticlesQueryKey(),
            });
        },
        isPending: publishMutation.isPending,
    });

    const archiveDialog = useArchiveArticleDialog({
        onConfirm: async (slug) => {
            await archiveMutation.mutateAsync({ slug });
            queryClient.invalidateQueries({
                queryKey: getListUserArticlesQueryKey(),
            });
        },
        isPending: archiveMutation.isPending,
    });

    const handleCreate = async () => {
        if (!newTitle.trim()) return;
        try {
            const result = await createMutation.mutateAsync({
                data: { title: newTitle.trim() },
            });
            setCreateDialogOpen(false);
            setNewTitle("");
            queryClient.invalidateQueries({
                queryKey: getListUserArticlesQueryKey(),
            });
            if (result.data?.slug) {
                navigate({
                    to: "/user/articles/$slug",
                    params: { slug: result.data.slug },
                });
            }
        } catch (err) {
            const message =
                err instanceof FetchError && err.message
                    ? err.message
                    : "Failed to create article.";
            toast.error(message, { id: "article-create-error" });
        }
    };

    const canCreate = limits ? limits.current_active < limits.max_active : true;
    const canArchive = limits
        ? limits.current_archive < limits.max_archive
        : true;
    const showUsage = limits ? limits.max_active <= 50 : false;

    return (
        <div className="w-full max-w-3xl mx-auto px-8 py-16">
            <div className="mb-6">
                <div className="flex items-center justify-between">
                    <h1 className="text-2xl font-bold text-stone-900">
                        My Articles
                    </h1>
                    <Button
                        variant="contained"
                        size="small"
                        startIcon={<AddOutlined />}
                        disabled={!canCreate}
                        onClick={() => setCreateDialogOpen(true)}
                        sx={{ textTransform: "none" }}
                    >
                        New Article
                    </Button>
                </div>
                {showUsage && limits && (
                    <div className="text-xs text-stone-400 text-right mt-1">
                        {limits.current_active}/{limits.max_active} active
                        {" \u00B7 "}
                        {limits.current_archive}/{limits.max_archive} archived
                    </div>
                )}
            </div>

            <Tabs
                value={statusTab}
                onChange={(_, v) => setStatusTab(v)}
                sx={{ mb: 3, minHeight: 36 }}
            >
                {STATUS_TABS.map((tab) => {
                    const baseLabel =
                        tab === "all"
                            ? "All"
                            : tab.charAt(0).toUpperCase() + tab.slice(1);
                    const count = counts[tab] ?? 0;
                    const label =
                        count > 0 ? `${baseLabel} (${count})` : baseLabel;
                    return (
                        <Tab
                            key={tab}
                            value={tab}
                            label={label}
                            sx={{
                                minHeight: 36,
                                textTransform: "none",
                                fontSize: "0.875rem",
                            }}
                        />
                    );
                })}
            </Tabs>

            {isLoading && <p className="text-sm text-stone-400">Loading...</p>}

            {!isLoading && filtered.length === 0 && (
                <p className="text-sm text-stone-400">
                    {statusTab === "all"
                        ? "No articles yet. Create your first one!"
                        : `No ${statusTab} articles.`}
                </p>
            )}

            <div className="space-y-2">
                {filtered.map((article) => (
                    <ArticleRow
                        key={article.id}
                        article={article}
                        canArchive={canArchive}
                        canEdit={isEditable(article.id)}
                        onPublish={publishDialog.openFor}
                        onArchive={archiveDialog.openFor}
                    />
                ))}
            </div>

            <Dialog
                open={createDialogOpen}
                onClose={() => setCreateDialogOpen(false)}
                maxWidth="sm"
                fullWidth
            >
                <DialogTitle>New Article</DialogTitle>
                <DialogContent>
                    <TextField
                        autoFocus
                        fullWidth
                        label="Title"
                        value={newTitle}
                        onChange={(e) => setNewTitle(e.target.value)}
                        onKeyDown={(e) => {
                            if (e.key === "Enter") handleCreate();
                        }}
                        sx={{ mt: 1 }}
                    />
                </DialogContent>
                <DialogActions>
                    <Button onClick={() => setCreateDialogOpen(false)}>
                        Cancel
                    </Button>
                    <Button
                        onClick={handleCreate}
                        variant="contained"
                        disabled={!newTitle.trim() || createMutation.isPending}
                    >
                        Create
                    </Button>
                </DialogActions>
            </Dialog>

            {publishDialog.dialog}
            {archiveDialog.dialog}
        </div>
    );
}

function ArticleRow({
    article,
    canArchive,
    canEdit,
    onPublish,
    onArchive,
}: {
    article: ArticleResponse;
    canArchive: boolean;
    canEdit: boolean;
    onPublish: (slug: string) => void;
    onArchive: (slug: string) => void;
}) {
    return (
        <Paper
            elevation={0}
            sx={{
                border: "1px solid var(--color-stone-300)",
                p: 1.5,
                display: "flex",
                alignItems: "center",
                gap: 1.5,
                transition: "box-shadow 0.15s",
                "&:hover": { boxShadow: 3 },
            }}
        >
            <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2 mb-0.5">
                    {article.status === "published" ? (
                        <Link
                            to="/articles/$slug"
                            params={{ slug: article.slug }}
                            target="_blank"
                            className="text-sm font-medium text-stone-900 hover:underline truncate"
                        >
                            {article.title}
                        </Link>
                    ) : (
                        <span className="text-sm font-medium text-stone-500 truncate">
                            {article.title}
                        </span>
                    )}
                    <Chip
                        label={article.status}
                        size="small"
                        color={statusColor(article.status) as "default"}
                        sx={{ fontSize: "0.65rem", height: 20 }}
                    />
                    {article.pending_review_request_id && (
                        <Link
                            to="/articles/review/$requestId"
                            params={{
                                requestId: article.pending_review_request_id,
                            }}
                            className="inline-flex items-center"
                        >
                            <Chip
                                label="in review"
                                size="small"
                                color="info"
                                clickable
                                sx={{ fontSize: "0.65rem", height: 20 }}
                            />
                        </Link>
                    )}
                </div>
                <div className="flex items-center gap-2">
                    {article.topics.map((t) => (
                        <span key={t.id} className="text-[10px] text-stone-400">
                            {t.name}
                        </span>
                    ))}
                    <span className="text-[10px] text-stone-300">
                        {new Date(article.updated_at).toLocaleDateString(
                            undefined,
                            {
                                month: "short",
                                day: "numeric",
                                year: "numeric",
                            },
                        )}
                    </span>
                </div>
            </div>

            <div className="flex items-center gap-0.5 shrink-0">
                {canEdit ? (
                    <Tooltip title="Edit">
                        <Link
                            to="/user/articles/$slug"
                            params={{ slug: article.slug }}
                        >
                            <IconButton size="small">
                                <EditOutlined fontSize="small" />
                            </IconButton>
                        </Link>
                    </Tooltip>
                ) : (
                    <Tooltip
                        title={
                            article.status === "archived"
                                ? "Archived articles cannot be edited"
                                : "Upgrade your account to edit more articles"
                        }
                    >
                        <span>
                            <IconButton size="small" disabled>
                                <EditOutlined fontSize="small" />
                            </IconButton>
                        </span>
                    </Tooltip>
                )}

                {article.status === "draft" && (
                    <Tooltip
                        title={
                            canEdit
                                ? "Publish"
                                : "Upgrade your account to edit more articles"
                        }
                    >
                        <span>
                            <IconButton
                                size="small"
                                disabled={!canEdit}
                                onClick={() => onPublish(article.slug)}
                            >
                                <PublishOutlined fontSize="small" />
                            </IconButton>
                        </span>
                    </Tooltip>
                )}

                {article.status === "published" && (
                    <Tooltip
                        title={canArchive ? "Archive" : "Archive limit reached"}
                    >
                        <span>
                            <IconButton
                                size="small"
                                disabled={!canArchive}
                                onClick={() => onArchive(article.slug)}
                            >
                                <ArchiveOutlined fontSize="small" />
                            </IconButton>
                        </span>
                    </Tooltip>
                )}
            </div>
        </Paper>
    );
}
