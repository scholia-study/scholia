import {
    Alert,
    AlertTitle,
    Autocomplete,
    Chip,
    TextField,
} from "@mui/material";
import { useQueryClient } from "@tanstack/react-query";
import { createFileRoute, useNavigate } from "@tanstack/react-router";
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
    ArticleEditorActions,
    type ArticleEditorHandle,
    type FigureInsert,
    FigureUploadModal,
    QuotationPickerModal,
    type QuotationPickerResult,
    type SaveStatus,
    SaveStatusIcon,
    useArchiveArticleDialog,
    usePublishArticleDialog,
} from "../modules/article";
import { useRequestReviewDialog } from "../modules/review";

const MemoizedEditor = memo(
    ({
        markdown,
        onChange,
        onInsertQuotationClick,
        onInsertFigureClick,
        onImageFile,
        readOnly,
        zen,
        onToggleZen,
        ref,
    }: {
        markdown: string;
        onChange: (markdown: string) => void;
        onInsertQuotationClick: () => void;
        onInsertFigureClick: () => void;
        onImageFile: (file: File) => void;
        readOnly?: boolean;
        zen: boolean;
        onToggleZen: () => void;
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
                zen={zen}
                onToggleZen={onToggleZen}
            />
        </div>
    ),
);
MemoizedEditor.displayName = "MemoizedEditor";

/** Matches the `.zen-chrome` fade duration in styles.css. */
const ZEN_FADE_MS = 700;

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

interface ArticleDetailsFieldsProps {
    description: string;
    onDescriptionChange: (value: string) => void;
    onDescriptionBlur: () => void;
    topics: TopicResponse[];
    allTopics: TopicResponse[];
    onTopicsChange: (_: unknown, value: TopicResponse[]) => void;
    disabled: boolean;
    /** Laid out in the 2xl side column, labelled field by field. */
    rail?: boolean;
}

function ArticleDetailsFields({
    description,
    onDescriptionChange,
    onDescriptionBlur,
    topics,
    allTopics,
    onTopicsChange,
    disabled,
    rail,
}: ArticleDetailsFieldsProps) {
    return (
        <div className={rail ? "space-y-4" : undefined}>
            <div>
                {rail && <RailLabel>Description</RailLabel>}
                <TextField
                    fullWidth
                    variant="standard"
                    placeholder={
                        rail
                            ? "A short summary (optional)"
                            : "Description (optional)"
                    }
                    value={description}
                    onChange={(e) => onDescriptionChange(e.target.value)}
                    onBlur={onDescriptionBlur}
                    disabled={disabled}
                    multiline
                    maxRows={rail ? 6 : 3}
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
                    sx={{ mb: rail ? 0 : 2 }}
                />
            </div>
            <div>
                {rail && <RailLabel>Topics</RailLabel>}
                <Autocomplete
                    multiple
                    options={allTopics}
                    getOptionLabel={(option) => option.name}
                    value={topics}
                    onChange={onTopicsChange}
                    disabled={disabled}
                    isOptionEqualToValue={(option, value) =>
                        option.id === value.id
                    }
                    renderInput={(params) => (
                        <TextField
                            {...params}
                            variant="standard"
                            placeholder={
                                topics.length === 0 ? "Add topics (max 5)" : ""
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
                    sx={{ mb: rail ? 0 : 4 }}
                />
            </div>
        </div>
    );
}

function RailLabel({ children }: { children: React.ReactNode }) {
    return (
        <p className="mb-1 text-[0.65rem] uppercase tracking-widest text-stone-400">
            {children}
        </p>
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
    const [saveStatus, setSaveStatus] = useState<SaveStatus>("saved");
    const [pickerOpen, setPickerOpen] = useState(false);
    const [figureModalOpen, setFigureModalOpen] = useState(false);
    const [figureFile, setFigureFile] = useState<File | null>(null);

    const editorRef = useRef<ArticleEditorHandle>(null);
    const initialized = useRef(false);
    // The editor toolbar sticks just below the actions bar, whose height
    // varies as its buttons wrap.
    const actionsBarRef = useCallback((node: HTMLDivElement | null) => {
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
                setSaveStatus("failed");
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

    const reviewDialog = useRequestReviewDialog(article);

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

    const isArchived = article?.status === "archived";
    const isReadOnly = isArchived || isOverQuota;

    const saveNow = useCallback(() => {
        if (saveTimer.current) clearTimeout(saveTimer.current);
        save({ title, markdown, description });
    }, [save, title, markdown, description]);

    useEffect(() => {
        const onKeyDown = (e: KeyboardEvent) => {
            if (
                !(e.ctrlKey || e.metaKey) ||
                e.altKey ||
                e.key.toLowerCase() !== "s"
            ) {
                return;
            }
            e.preventDefault();
            if (
                !isReadOnly &&
                (saveStatus === "unsaved" || saveStatus === "failed")
            ) {
                saveNow();
            }
        };
        window.addEventListener("keydown", onKeyDown);
        return () => window.removeEventListener("keydown", onKeyDown);
    }, [saveNow, isReadOnly, saveStatus]);

    const [zen, setZen] = useState(false);
    const toggleZen = useCallback(() => setZen((on) => !on), []);

    // Zen hides chrome owned by the root layout, so it is signalled on
    // <html>; unmounting clears it, so it never outlives this page.
    useEffect(() => {
        if (!zen) return;
        const root = document.documentElement;
        const scroller = document.querySelector(".zen-scroller");
        root.style.setProperty(
            "--zen-chrome-h",
            `${scroller?.getBoundingClientRect().top ?? 0}px`,
        );
        root.dataset.zen = "fading";
        const collapse = setTimeout(() => {
            root.dataset.zen = "collapsed";
        }, ZEN_FADE_MS);
        const onKeyDown = (e: KeyboardEvent) => {
            if (e.key === "Escape") setZen(false);
        };
        window.addEventListener("keydown", onKeyDown);
        return () => {
            clearTimeout(collapse);
            delete root.dataset.zen;
            root.style.removeProperty("--zen-chrome-h");
            window.removeEventListener("keydown", onKeyDown);
        };
    }, [zen]);

    if (!article) {
        return (
            <div className="flex-1 bg-white">
                <div className="max-w-4xl mx-auto px-8 py-16">
                    <p className="text-sm text-stone-400">Loading...</p>
                </div>
            </div>
        );
    }

    const detailsProps = {
        description,
        onDescriptionChange: (value: string) => {
            if (value.length <= 250) {
                setDescription(value);
                setSaveStatus("unsaved");
            }
        },
        onDescriptionBlur: handleDescriptionBlur,
        topics: selectedTopics,
        allTopics,
        onTopicsChange: handleTopicsChange,
        disabled: isReadOnly,
    };

    return (
        <div className="flex-1 bg-white">
            <div className="max-w-4xl mx-auto px-8 py-16 2xl:max-w-none 2xl:grid 2xl:grid-cols-[15rem_minmax(0,52rem)_15rem] 2xl:justify-center 2xl:gap-x-10">
                <div
                    ref={actionsBarRef}
                    className="zen-chrome sticky top-0 z-10 bg-white py-3 mb-3 2xl:top-8 2xl:self-start 2xl:py-0 2xl:mb-0"
                >
                    <ArticleEditorActions
                        article={article}
                        slug={currentSlug.current}
                        saveStatus={saveStatus}
                        isReadOnly={isReadOnly}
                        canManageQuoting={canManageQuoting}
                        onSaveNow={saveNow}
                        onPublish={() =>
                            publishDialog.openFor(currentSlug.current)
                        }
                        publishPending={publishMutation.isPending}
                        onArchive={() =>
                            archiveDialog.openFor(currentSlug.current)
                        }
                        archivePending={archiveMutation.isPending}
                        onRequestReview={
                            reviewDialog.canRequest
                                ? reviewDialog.open
                                : undefined
                        }
                    />
                </div>

                <div className="min-w-0 2xl:col-start-2">
                    {isArchived && (
                        <div className="mb-4 px-3 py-2 bg-amber-50 border border-amber-200 rounded text-sm text-amber-800">
                            This article is archived and is now read-only. It
                            stays accessible via its direct link for historical
                            references, but can no longer be edited.
                        </div>
                    )}

                    {isOverQuota && (
                        <div className="mb-4 px-3 py-2 bg-amber-50 border border-amber-200 rounded text-sm text-amber-800">
                            Upgrade your account to edit this article. Your
                            current plan only allows editing your oldest active
                            articles.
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

                    <div className="zen-chrome 2xl:hidden">
                        <ArticleDetailsFields {...detailsProps} />
                    </div>

                    <div className="zen-chrome 2xl:hidden mb-4">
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
                        zen={zen}
                        onToggleZen={toggleZen}
                    />
                </div>

                <aside className="zen-chrome hidden 2xl:block 2xl:col-start-3">
                    <div className="sticky top-8 space-y-6">
                        <ArticleDetailsFields {...detailsProps} rail />
                        <BibliographyNote />
                    </div>
                </aside>
            </div>

            {zen && (
                <div className="fixed bottom-4 left-4 transition-opacity duration-700 starting:opacity-0">
                    <SaveStatusIcon status={saveStatus} onRetry={saveNow} />
                </div>
            )}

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
    );
}
