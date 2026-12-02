import ArchiveOutlined from "@mui/icons-material/ArchiveOutlined";
import PublishOutlined from "@mui/icons-material/PublishOutlined";
import SaveOutlined from "@mui/icons-material/SaveOutlined";
import {
    Alert,
    AlertTitle,
    Autocomplete,
    Button,
    Chip,
    TextField,
} from "@mui/material";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, Link, useNavigate } from "@tanstack/react-router";
import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import toast from "react-hot-toast";
import {
    getGetUserArticleQueryKey,
    getListUserArticlesQueryKey,
    useArchiveArticle,
    useGetUserArticle,
    useListUserArticles,
    usePublishArticle,
    useUpdateArticle,
} from "../api/articles/articles";
import { FetchError } from "../api/fetcher";
import type { TopicResponse } from "../api/model";
import { useListTopics } from "../api/topics/topics";
import { useAuth } from "../hooks/useAuth";
import {
    ArticleEditorLazy as ArticleEditor,
    type ArticleEditorHandle,
    ArticleQuotingToggle,
    type FigureInsert,
    FigureUploadModal,
    QuotationPickerModal,
    type QuotationPickerResult,
    useArchiveArticleDialog,
    usePublishArticleDialog,
} from "../modules/article";
import { ReviewControls } from "../modules/review";

const MemoizedEditor = memo(
    ({
        markdown,
        onChange,
        onInsertQuotationClick,
        onInsertFigureClick,
        onImageFile,
        readOnly,
        ref,
    }: {
        markdown: string;
        onChange: (markdown: string) => void;
        onInsertQuotationClick: () => void;
        onInsertFigureClick: () => void;
        onImageFile: (file: File) => void;
        readOnly?: boolean;
        ref: React.Ref<ArticleEditorHandle>;
    }) => (
        <div>
            <ArticleEditor
                ref={ref}
                markdown={markdown}
                onChange={onChange}
                onInsertQuotationClick={onInsertQuotationClick}
                onInsertFigureClick={onInsertFigureClick}
                onImageFile={onImageFile}
                readOnly={readOnly}
            />
        </div>
    ),
);
MemoizedEditor.displayName = "MemoizedEditor";

export const Route = createFileRoute("/_auth/user/articles/$slug")({
    component: ArticleEditorPage,
});

function BibliographyNote() {
    return (
        <Alert severity="info">
            <AlertTitle>Bibliography</AlertTitle>
            All inserted quotations and citations automatically produce a
            Chicago-style bibliography at the end of the published article.
        </Alert>
    );
}

function ArticleEditorPage() {
    const { slug } = Route.useParams();
    const navigate = useNavigate();
    const queryClient = useQueryClient();

    const { data: articleData } = useGetUserArticle(slug);
    const article = articleData?.data;

    const { data: topicsData } = useListTopics();
    const allTopics = topicsData?.data?.topics ?? [];

    const { hasPermission } = useAuth();
    const hasUnlimitedArticles = hasPermission("articles_limit_1000");
    const canManageQuoting = hasPermission("articles_quoting_manage");
    const { data: userArticlesData } = useListUserArticles(
        {},
        { query: { enabled: !hasUnlimitedArticles } },
    );
    const editableIds = useMemo(() => {
        if (hasUnlimitedArticles) return null;
        const list = userArticlesData?.data?.articles ?? [];
        const cap = userArticlesData?.data?.limits?.max_active ?? 5;
        return new Set(
            list
                .filter((a) => a.status !== "archived")
                .slice()
                .sort(
                    (a, b) =>
                        new Date(a.created_at).getTime() -
                        new Date(b.created_at).getTime(),
                )
                .slice(0, cap)
                .map((a) => a.id),
        );
    }, [hasUnlimitedArticles, userArticlesData]);
    const isOverQuota =
        !!article &&
        article.status !== "archived" &&
        editableIds !== null &&
        !editableIds.has(article.id);

    const updateMutation = useUpdateArticle();
    const publishMutation = usePublishArticle();
    const archiveMutation = useArchiveArticle();

    // Local state for editing
    const [title, setTitle] = useState("");
    const [description, setDescription] = useState("");
    const [markdown, setMarkdown] = useState("");
    const [selectedTopics, setSelectedTopics] = useState<TopicResponse[]>([]);
    const [saveStatus, setSaveStatus] = useState<
        "saved" | "saving" | "unsaved"
    >("saved");
    const [pickerOpen, setPickerOpen] = useState(false);
    const [figureModalOpen, setFigureModalOpen] = useState(false);
    const [figureFile, setFigureFile] = useState<File | null>(null);

    const editorRef = useRef<ArticleEditorHandle>(null);
    const initialized = useRef(false);
    const openPicker = useCallback(() => setPickerOpen(true), []);
    const openFigureModal = useCallback(() => {
        setFigureFile(null);
        setFigureModalOpen(true);
    }, []);
    const openFigureModalWithFile = useCallback((file: File) => {
        setFigureFile(file);
        setFigureModalOpen(true);
    }, []);

    // Initialize from article data
    useEffect(() => {
        if (article && !initialized.current) {
            setTitle(article.title);
            setDescription(article.description ?? "");
            setMarkdown(article.markdown);
            setSelectedTopics(article.topics);
            initialized.current = true;
        }
    }, [article]);

    // Auto-save debounce
    const saveTimer = useRef<ReturnType<typeof setTimeout> | null>(null);
    const currentSlug = useRef(slug);
    currentSlug.current = slug;

    const save = useCallback(
        async (updates: {
            title?: string;
            markdown?: string;
            description?: string;
            topic_ids?: string[];
        }) => {
            setSaveStatus("saving");
            try {
                const result = await updateMutation.mutateAsync({
                    slug: currentSlug.current,
                    data: updates,
                });
                setSaveStatus("saved");
                // If a markdown edit caused any `revokes_on_edit` labels
                // to fall off, toast the author so they aren't surprised
                // by the chip disappearing on the public page.
                const revoked = result.data?.revoked_labels ?? [];
                if (revoked.length > 0) {
                    const names = revoked.map((l) => l.name).join(", ");
                    toast(
                        `Editorial approval revoked due to edit: ${names}. Editors will re-evaluate.`,
                        { duration: 6000 },
                    );
                }
                // If slug changed (title change), navigate to new slug
                const newSlug = result.data?.slug;
                if (newSlug && newSlug !== currentSlug.current) {
                    currentSlug.current = newSlug;
                    navigate({
                        to: "/user/articles/$slug",
                        params: { slug: newSlug },
                        replace: true,
                    });
                }
                queryClient.invalidateQueries({
                    queryKey: getGetUserArticleQueryKey(currentSlug.current),
                });
            } catch (err) {
                setSaveStatus("unsaved");
                const message =
                    err instanceof FetchError && err.message
                        ? err.message
                        : "Failed to save changes.";
                toast.error(message, { id: "article-save-error" });
            }
        },
        [updateMutation, navigate, queryClient],
    );

    const debouncedSave = useCallback(
        (updates: Parameters<typeof save>[0]) => {
            setSaveStatus("unsaved");
            if (saveTimer.current) clearTimeout(saveTimer.current);
            saveTimer.current = setTimeout(() => save(updates), 1500);
        },
        [save],
    );

    const handleTitleBlur = () => {
        if (title !== article?.title) {
            save({ title });
        }
    };

    const handleDescriptionBlur = () => {
        if (description !== (article?.description ?? "")) {
            save({ description });
        }
    };

    const handleMarkdownChange = (value: string) => {
        setMarkdown(value);
        debouncedSave({ markdown: value });
    };

    const handleTopicsChange = (_: unknown, value: TopicResponse[]) => {
        if (value.length > 5) return;
        setSelectedTopics(value);
        save({ topic_ids: value.map((t) => t.id) });
    };

    const handleInsertQuotation = (result: QuotationPickerResult) => {
        editorRef.current?.insertQuotation(result);
    };

    const handleInsertFigure = (figure: FigureInsert) => {
        editorRef.current?.insertFigure(figure);
    };

    const publishDialog = usePublishArticleDialog({
        onConfirm: async (slug) => {
            // Save any pending changes first.
            if (saveTimer.current) {
                clearTimeout(saveTimer.current);
                await save({ title, markdown, description });
            }
            await publishMutation.mutateAsync({ slug });
            queryClient.invalidateQueries({
                queryKey: getGetUserArticleQueryKey(slug),
            });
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
                queryKey: getGetUserArticleQueryKey(slug),
            });
            queryClient.invalidateQueries({
                queryKey: getListUserArticlesQueryKey(),
            });
        },
        isPending: archiveMutation.isPending,
    });

    if (!article) {
        return (
            <div className="flex-1 bg-white">
                <div className="max-w-4xl mx-auto px-8 py-16">
                    <p className="text-sm text-stone-400">Loading...</p>
                </div>
            </div>
        );
    }

    const isArchived = article.status === "archived";
    const isReadOnly = isArchived || isOverQuota;

    return (
        <div className="flex-1 bg-white">
            <div className="relative max-w-4xl mx-auto px-8 py-16">
                <aside className="hidden 2xl:block absolute left-full top-16 bottom-16 ml-10 w-64">
                    <div className="sticky top-8">
                        <BibliographyNote />
                    </div>
                </aside>
                {/* Header */}
                <div className="flex items-center justify-between mb-6">
                    <div className="flex items-center gap-2">
                        <Chip
                            label={article.status}
                            size="small"
                            color={
                                article.status === "published"
                                    ? "success"
                                    : article.status === "archived"
                                      ? "warning"
                                      : "default"
                            }
                            sx={{ fontSize: "0.65rem", height: 20 }}
                        />
                        <span className="text-xs text-stone-400">
                            {saveStatus === "saving"
                                ? "Saving..."
                                : saveStatus === "unsaved"
                                  ? "Unsaved changes"
                                  : "Saved"}
                        </span>
                        {canManageQuoting && (
                            <ArticleQuotingToggle
                                articleSlug={currentSlug.current}
                                quotingDisabled={article.quoting_disabled}
                            />
                        )}
                    </div>
                    <div className="flex items-center gap-2">
                        <ReviewControls article={article} />
                        {article.status === "draft" && (
                            <Button
                                size="small"
                                variant="contained"
                                startIcon={<PublishOutlined />}
                                onClick={() =>
                                    publishDialog.openFor(currentSlug.current)
                                }
                                disabled={
                                    isReadOnly || publishMutation.isPending
                                }
                                sx={{ textTransform: "none" }}
                            >
                                Publish
                            </Button>
                        )}
                        {article.status === "published" && (
                            <>
                                <Link
                                    to="/articles/$slug"
                                    params={{ slug: currentSlug.current }}
                                    target="_blank"
                                    className="text-xs text-blue-500 hover:text-blue-700 underline"
                                >
                                    View published
                                </Link>
                                <Button
                                    size="small"
                                    variant="outlined"
                                    startIcon={<ArchiveOutlined />}
                                    onClick={() =>
                                        archiveDialog.openFor(
                                            currentSlug.current,
                                        )
                                    }
                                    disabled={archiveMutation.isPending}
                                    sx={{ textTransform: "none" }}
                                >
                                    Archive
                                </Button>
                            </>
                        )}
                        <Button
                            size="small"
                            variant="outlined"
                            startIcon={<SaveOutlined />}
                            onClick={() =>
                                save({ title, markdown, description })
                            }
                            disabled={
                                isReadOnly ||
                                saveStatus === "saved" ||
                                saveStatus === "saving"
                            }
                            sx={{ textTransform: "none" }}
                        >
                            Save
                        </Button>
                    </div>
                </div>

                {isArchived && (
                    <div className="mb-4 px-3 py-2 bg-amber-50 border border-amber-200 rounded text-sm text-amber-800">
                        This article is archived and is now read-only. It stays
                        accessible via its direct link for historical
                        references, but can no longer be edited.
                    </div>
                )}

                {isOverQuota && (
                    <div className="mb-4 px-3 py-2 bg-amber-50 border border-amber-200 rounded text-sm text-amber-800">
                        Upgrade your account to edit this article. Your current
                        plan only allows editing your oldest active articles.
                    </div>
                )}

                {(() => {
                    const revokable = article.labels.filter(
                        (l) => l.revokes_on_edit,
                    );
                    if (revokable.length === 0 || isArchived) return null;
                    const names = revokable
                        .map((l) => `"${l.name}"`)
                        .join(", ");
                    return (
                        <div className="mb-4 px-3 py-2 bg-emerald-50 border border-emerald-200 rounded text-sm text-emerald-900">
                            This article carries an editorial label:{" "}
                            <strong>{names}</strong>. Editing the body will
                            revoke it; an editor will need to re-review the
                            article to restore the label.
                        </div>
                    );
                })()}

                {/* Title */}
                <TextField
                    fullWidth
                    variant="standard"
                    placeholder="Article title"
                    value={title}
                    onChange={(e) => {
                        setTitle(e.target.value);
                        setSaveStatus("unsaved");
                    }}
                    onBlur={handleTitleBlur}
                    disabled={isReadOnly}
                    slotProps={{
                        input: {
                            sx: {
                                fontSize: "1.75rem",
                                fontWeight: 700,
                                fontFamily: "'Libre Baskerville', serif",
                            },
                            disableUnderline: true,
                        },
                    }}
                    sx={{ mb: 2 }}
                />

                {/* Description */}
                <TextField
                    fullWidth
                    variant="standard"
                    placeholder="Description (optional)"
                    value={description}
                    onChange={(e) => {
                        if (e.target.value.length <= 250) {
                            setDescription(e.target.value);
                            setSaveStatus("unsaved");
                        }
                    }}
                    onBlur={handleDescriptionBlur}
                    disabled={isReadOnly}
                    multiline
                    maxRows={3}
                    helperText={
                        description.length >= 200
                            ? `${description.length}/250`
                            : " "
                    }
                    slotProps={{
                        input: {
                            sx: {
                                fontSize: "0.875rem",
                                color: "var(--color-stone-500)",
                            },
                            disableUnderline: true,
                        },
                        formHelperText: {
                            sx: {
                                textAlign: "right",
                                color:
                                    description.length >= 230
                                        ? "rgb(239 68 68)"
                                        : undefined,
                            },
                        },
                    }}
                    sx={{ mb: 2 }}
                />

                {/* Topics */}
                <Autocomplete
                    multiple
                    options={allTopics}
                    getOptionLabel={(option) => option.name}
                    value={selectedTopics}
                    onChange={handleTopicsChange}
                    disabled={isReadOnly}
                    isOptionEqualToValue={(option, value) =>
                        option.id === value.id
                    }
                    renderInput={(params) => (
                        <TextField
                            {...params}
                            variant="standard"
                            placeholder={
                                selectedTopics.length === 0
                                    ? "Add topics (max 5)"
                                    : ""
                            }
                            slotProps={{
                                ...params.slotProps,
                                input: {
                                    ...params.slotProps.input,
                                    disableUnderline: true,
                                },
                            }}
                        />
                    )}
                    renderValue={(value, getItemProps) =>
                        value.map((option, index) => {
                            const { key, ...rest } = getItemProps({ index });
                            return (
                                <Chip
                                    key={key}
                                    label={option.name}
                                    size="small"
                                    {...rest}
                                />
                            );
                        })
                    }
                    sx={{ mb: 4 }}
                />

                <div className="2xl:hidden mb-4">
                    <BibliographyNote />
                </div>

                {/* MDXEditor */}
                <MemoizedEditor
                    ref={editorRef}
                    markdown={article.markdown}
                    onChange={handleMarkdownChange}
                    onInsertQuotationClick={openPicker}
                    onInsertFigureClick={openFigureModal}
                    onImageFile={openFigureModalWithFile}
                    readOnly={isReadOnly}
                />

                <QuotationPickerModal
                    open={pickerOpen}
                    onClose={() => setPickerOpen(false)}
                    onSelect={handleInsertQuotation}
                />

                <FigureUploadModal
                    open={figureModalOpen}
                    onClose={() => setFigureModalOpen(false)}
                    onInsert={handleInsertFigure}
                    initialFile={figureFile}
                />

                {publishDialog.dialog}
                {archiveDialog.dialog}
            </div>
        </div>
    );
}
