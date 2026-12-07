import "@mdxeditor/editor/style.css";
import {
    BlockTypeSelect,
    BoldItalicUnderlineToggles,
    CodeToggle,
    CreateLink,
    DiffSourceToggleWrapper,
    type DirectiveDescriptor,
    type DirectiveEditorProps,
    diffSourcePlugin,
    directivesPlugin,
    headingsPlugin,
    InsertThematicBreak,
    ListsToggle,
    linkDialogPlugin,
    linkPlugin,
    listsPlugin,
    MDXEditor,
    type MDXEditorMethods,
    markdownShortcutPlugin,
    quotePlugin,
    Separator,
    thematicBreakPlugin,
    toolbarPlugin,
} from "@mdxeditor/editor";
import ContentCopyOutlined from "@mui/icons-material/ContentCopyOutlined";
import { Button, Popover, TextField, Tooltip } from "@mui/material";
import { useColorScheme } from "@mui/material/styles";
import { forwardRef, useImperativeHandle, useRef, useState } from "react";
import toast from "react-hot-toast";
import { useGetBook } from "../../../api/books/books";
import {
    ArticleQuotationCard,
    asSentenceKind,
    FigureEmbed,
    InlineQuotation,
    QuotationCard,
    QuotationTrimDialog,
} from "../../quotation";
import { type CitationEntry, CitationPopover } from "./CitationPopover";
import { emDashPlugin } from "./emDashPlugin";
import { imageFileFrom } from "./imageFile";
import type { QuotationPickerResult } from "./QuotationPickerModal";
import { SpecialCharacterPicker } from "./SpecialCharacterPicker";

type QuotationMode = "source" | "translation" | "source+translation";
type InlineQuotationMode = "source" | "translation";
type QuotationLayout =
    | "stacked"
    | "side-by-side-source-left"
    | "side-by-side-source-right";

function QuotationDirectiveEditor({
    mdastNode,
    parentEditor,
    lexicalNode,
}: DirectiveEditorProps) {
    const attrs = mdastNode.attributes ?? {};
    const [anchorEl, setAnchorEl] = useState<HTMLElement | null>(null);
    const [trimOpen, setTrimOpen] = useState(false);

    const mode = (attrs.mode as QuotationMode) ?? "translation";
    const layout = (attrs.layout as QuotationLayout) ?? "stacked";

    // A book has a viewable source iff its translation_of source is
    // itself a hosted text — encoded in `source_book_slug`. Bibles
    // point at the canonical "The Bible" bibliographic root, which
    // has no books row → no source view possible. Suppress the mode
    // and layout controls in that case. The card itself gets the stored
    // mode, as on the published page, and falls back to the translation
    // when there is no source layer. We only fetch when the popover is
    // open to avoid book-detail queries for every quotation embed in the
    // editor.
    const { data: bookData } = useGetBook(attrs.book ?? "", {
        query: { enabled: !!attrs.book && !!anchorEl },
    });
    const hasSourceView = !!bookData?.data?.source_book_slug;

    const updateAttr = (key: string, value: string | undefined) => {
        const { [key]: _previous, ...rest } = attrs;
        parentEditor.update(() => {
            lexicalNode.setMdastNode({
                ...mdastNode,
                attributes:
                    value === undefined ? rest : { ...rest, [key]: value },
            });
        });
    };

    const card = {
        book: attrs.book ?? "",
        node: attrs.node ?? "",
        sid: attrs.sid ?? undefined,
        sidEnd: attrs.sid_end ?? undefined,
        start: Number(attrs.start) || 0,
        end: attrs.end ? Number(attrs.end) : undefined,
        kind: asSentenceKind(attrs.kind),
        mode,
        layout,
    };

    const handleDelete = () => {
        setAnchorEl(null);
        parentEditor.update(() => {
            lexicalNode.remove();
        });
    };

    return (
        <div contentEditable={false} className="group relative">
            <QuotationCard
                {...card}
                edits={attrs.edits ?? undefined}
                showTrimWarning
            />
            <div className="absolute -top-3 -right-3 flex flex-col gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                <button
                    type="button"
                    onClick={(e) => setAnchorEl(e.currentTarget)}
                    title="Edit quotation"
                    className="bg-white rounded-full p-1.5 text-stone-400 hover:text-stone-600 shadow-sm border border-stone-200"
                >
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="20"
                        height="20"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                    >
                        <title>Edit quotation</title>
                        <path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z" />
                        <path d="m15 5 4 4" />
                    </svg>
                </button>
                <button
                    type="button"
                    onClick={() =>
                        copyQuotation(
                            directiveMarkdown("quotation", attrs, false),
                        )
                    }
                    title="Copy quotation: paste it (Ctrl+V / ⌘V) wherever you want another piece of it"
                    className="bg-white rounded-full p-1.5 text-stone-400 hover:text-stone-600 shadow-sm border border-stone-200"
                >
                    <ContentCopyOutlined
                        sx={{ fontSize: 20, display: "block" }}
                    />
                </button>
                <button
                    type="button"
                    onClick={handleDelete}
                    title="Remove quotation"
                    className="bg-white rounded-full p-1.5 text-stone-400 hover:text-red-500 shadow-sm border border-stone-200"
                >
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="20"
                        height="20"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                    >
                        <title>Remove quotation</title>
                        <path d="M3 6h18" />
                        <path d="M8 6V4h8v2" />
                        <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
                        <path d="M10 11v6" />
                        <path d="M14 11v6" />
                    </svg>
                </button>
            </div>
            <Popover
                open={!!anchorEl}
                anchorEl={anchorEl}
                onClose={() => setAnchorEl(null)}
                anchorOrigin={{ vertical: "top", horizontal: "center" }}
                transformOrigin={{ vertical: "bottom", horizontal: "center" }}
                slotProps={{
                    paper: {
                        sx: { p: 2, mb: 1, maxWidth: 420 },
                    },
                }}
            >
                <div className="space-y-3 text-xs">
                    {attrs.kind !== "figure" && (
                        <div className="border-b border-stone-200 pb-3">
                            <Tooltip
                                title="Shorten the quoted passage: omit parts as [...] or alter words in [brackets]. The stored quotation stays whole."
                                placement="top"
                            >
                                <Button
                                    size="small"
                                    variant="contained"
                                    disableElevation
                                    onClick={() => {
                                        setAnchorEl(null);
                                        setTrimOpen(true);
                                    }}
                                    sx={{
                                        textTransform: "none",
                                        fontSize: 13,
                                        px: 2,
                                        py: 0.75,
                                    }}
                                >
                                    {attrs.edits ? "Edit trimming…" : "Trim…"}
                                </Button>
                            </Tooltip>
                        </div>
                    )}
                    {hasSourceView ? (
                        <>
                            <fieldset>
                                <legend className="text-stone-400 font-medium mb-1">
                                    Display mode
                                </legend>
                                <div className="flex gap-3">
                                    {(
                                        [
                                            ["source", "Source"],
                                            ["translation", "Translation"],
                                            ["source+translation", "Both"],
                                        ] as const
                                    ).map(([value, label]) => (
                                        <label
                                            key={value}
                                            className="flex items-center gap-1 cursor-pointer"
                                        >
                                            <input
                                                type="radio"
                                                name="quotation-mode"
                                                checked={mode === value}
                                                onChange={() =>
                                                    updateAttr("mode", value)
                                                }
                                                className="accent-stone-600"
                                            />
                                            {label}
                                        </label>
                                    ))}
                                </div>
                            </fieldset>
                            {mode === "source+translation" && (
                                <fieldset>
                                    <legend className="text-stone-400 font-medium mb-1">
                                        Layout
                                    </legend>
                                    <div className="flex gap-3">
                                        {(
                                            [
                                                ["stacked", "Stacked"],
                                                [
                                                    "side-by-side-source-left",
                                                    "Side-by-side (L)",
                                                ],
                                                [
                                                    "side-by-side-source-right",
                                                    "Side-by-side (R)",
                                                ],
                                            ] as const
                                        ).map(([value, label]) => (
                                            <label
                                                key={value}
                                                className="flex items-center gap-1 cursor-pointer"
                                            >
                                                <input
                                                    type="radio"
                                                    name="quotation-layout"
                                                    checked={layout === value}
                                                    onChange={() =>
                                                        updateAttr(
                                                            "layout",
                                                            value,
                                                        )
                                                    }
                                                    className="accent-stone-600"
                                                />
                                                {label}
                                            </label>
                                        ))}
                                    </div>
                                </fieldset>
                            )}
                        </>
                    ) : (
                        <p className="text-stone-400 italic">
                            No source-language view available for this work.
                        </p>
                    )}
                </div>
            </Popover>
            {trimOpen && (
                <QuotationTrimDialog
                    card={card}
                    edits={attrs.edits ?? undefined}
                    onSave={(edits) => {
                        updateAttr("edits", edits);
                        setTrimOpen(false);
                    }}
                    onClose={() => setTrimOpen(false)}
                />
            )}
        </div>
    );
}

const quotationDirectiveDescriptor: DirectiveDescriptor = {
    name: "quotation",
    testNode: (node) => node.name === "quotation",
    attributes: [
        "book",
        "node",
        "start",
        "end",
        "kind",
        "mode",
        "layout",
        "edits",
    ],
    hasChildren: false,
    type: "leafDirective",
    Editor: QuotationDirectiveEditor,
};

function InlineQuotationDirectiveEditor({
    mdastNode,
    parentEditor,
    lexicalNode,
}: DirectiveEditorProps) {
    const attrs = mdastNode.attributes ?? {};
    const [anchorEl, setAnchorEl] = useState<HTMLElement | null>(null);
    const [trimOpen, setTrimOpen] = useState(false);

    const mode: InlineQuotationMode =
        attrs.mode === "source" ? "source" : "translation";

    const { data: bookData } = useGetBook(attrs.book ?? "", {
        query: { enabled: !!attrs.book && !!anchorEl },
    });
    const hasSourceView = !!bookData?.data?.source_book_slug;
    const effectiveMode: InlineQuotationMode = hasSourceView
        ? mode
        : "translation";

    const updateAttr = (key: string, value: string | undefined) => {
        const { [key]: _previous, ...rest } = attrs;
        parentEditor.update(() => {
            lexicalNode.setMdastNode({
                ...mdastNode,
                attributes:
                    value === undefined ? rest : { ...rest, [key]: value },
            });
        });
    };

    const quotation = {
        book: attrs.book ?? "",
        node: attrs.node ?? "",
        sid: attrs.sid ?? undefined,
        sidEnd: attrs.sid_end ?? undefined,
        start: Number(attrs.start) || 0,
        end: attrs.end ? Number(attrs.end) : undefined,
        kind: asSentenceKind(attrs.kind),
        mode,
    };

    const handleDelete = () => {
        setAnchorEl(null);
        parentEditor.update(() => {
            lexicalNode.remove();
        });
    };

    return (
        <span contentEditable={false} className="inline">
            <span
                className="cursor-pointer rounded bg-stone-100 px-0.5 hover:bg-stone-200"
                onClick={(e) => {
                    if ((e.target as HTMLElement).closest("a")) {
                        e.preventDefault();
                    }
                    setAnchorEl(e.currentTarget);
                }}
            >
                <InlineQuotation
                    {...quotation}
                    edits={attrs.edits ?? undefined}
                    showTrimWarning
                />
            </span>
            <Popover
                open={!!anchorEl}
                anchorEl={anchorEl}
                onClose={() => setAnchorEl(null)}
                anchorOrigin={{ vertical: "top", horizontal: "center" }}
                transformOrigin={{ vertical: "bottom", horizontal: "center" }}
                slotProps={{
                    paper: {
                        sx: { p: 2, mb: 1, maxWidth: 420 },
                    },
                }}
            >
                <div className="space-y-3 text-xs">
                    <div className="flex items-center gap-2 border-b border-stone-200 pb-3">
                        {attrs.kind !== "figure" && (
                            <Button
                                size="small"
                                variant="contained"
                                disableElevation
                                onClick={() => {
                                    setAnchorEl(null);
                                    setTrimOpen(true);
                                }}
                                sx={{
                                    textTransform: "none",
                                    fontSize: 13,
                                    px: 2,
                                    py: 0.75,
                                }}
                            >
                                {attrs.edits ? "Edit trimming…" : "Trim…"}
                            </Button>
                        )}
                        <CopyQuotationButton
                            markdown={directiveMarkdown("quote", attrs, true)}
                            onCopied={() => setAnchorEl(null)}
                        />
                    </div>
                    {hasSourceView ? (
                        <fieldset>
                            <legend className="text-stone-400 font-medium mb-1">
                                Display mode
                            </legend>
                            <div className="flex gap-3">
                                {(
                                    [
                                        ["source", "Source"],
                                        ["translation", "Translation"],
                                    ] as const
                                ).map(([value, label]) => (
                                    <label
                                        key={value}
                                        className="flex items-center gap-1 cursor-pointer"
                                    >
                                        <input
                                            type="radio"
                                            name="inline-quotation-mode"
                                            checked={effectiveMode === value}
                                            onChange={() =>
                                                updateAttr("mode", value)
                                            }
                                            className="accent-stone-600"
                                        />
                                        {label}
                                    </label>
                                ))}
                            </div>
                        </fieldset>
                    ) : (
                        <p className="text-stone-400 italic">
                            No source-language view available for this work.
                        </p>
                    )}
                    <Button
                        size="small"
                        color="error"
                        onClick={handleDelete}
                        sx={{ textTransform: "none", fontSize: 13 }}
                    >
                        Remove
                    </Button>
                </div>
            </Popover>
            {trimOpen && (
                <QuotationTrimDialog
                    card={{ ...quotation, layout: "stacked" }}
                    edits={attrs.edits ?? undefined}
                    onSave={(edits) => {
                        updateAttr("edits", edits);
                        setTrimOpen(false);
                    }}
                    onClose={() => setTrimOpen(false)}
                />
            )}
        </span>
    );
}

const inlineQuotationDirectiveDescriptor: DirectiveDescriptor = {
    name: "quote",
    testNode: (node) => node.name === "quote",
    attributes: [
        "book",
        "node",
        "sid",
        "sid_end",
        "start",
        "end",
        "kind",
        "mode",
        "edits",
    ],
    hasChildren: false,
    type: "textDirective",
    Editor: InlineQuotationDirectiveEditor,
};

function ArticleQuotationDirectiveEditor({
    mdastNode,
    parentEditor,
    lexicalNode,
}: DirectiveEditorProps) {
    const attrs = mdastNode.attributes ?? {};
    const id = (attrs.id as string) ?? "";

    const handleDelete = () => {
        parentEditor.update(() => {
            lexicalNode.remove();
        });
    };

    return (
        <div contentEditable={false} className="group relative">
            <ArticleQuotationCard id={id} />
            <div className="absolute -top-3 -right-3 flex flex-col gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                <button
                    type="button"
                    onClick={handleDelete}
                    title="Remove quotation"
                    className="bg-white rounded-full p-1.5 text-stone-400 hover:text-red-500 shadow-sm border border-stone-200"
                >
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="20"
                        height="20"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                    >
                        <title>Remove quotation</title>
                        <path d="M3 6h18" />
                        <path d="M8 6V4h8v2" />
                        <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
                        <path d="M10 11v6" />
                        <path d="M14 11v6" />
                    </svg>
                </button>
            </div>
        </div>
    );
}

const articleQuotationDirectiveDescriptor: DirectiveDescriptor = {
    name: "article-quotation",
    testNode: (node) => node.name === "article-quotation",
    attributes: ["id"],
    hasChildren: false,
    type: "leafDirective",
    Editor: ArticleQuotationDirectiveEditor,
};

const COPIED_QUOTATION = /^(:quote|::quotation)\{[^{}\n]*\}$/;

/** Markup for a quotation directive with the given attributes, so a copy
 *  pastes back identical: display mode, layout and trimming included. */
function directiveMarkdown(
    name: string,
    attrs: Record<string, string | null | undefined>,
    inline: boolean,
) {
    const parts = Object.entries(attrs)
        .filter(([, value]) => value != null && value !== "")
        .map(([key, value]) => `${key}="${value}"`);
    return `${inline ? ":" : "::"}${name}{${parts.join(" ")}}`;
}

async function copyQuotation(markdown: string) {
    try {
        await navigator.clipboard.writeText(markdown);
        toast.success("Quotation copied. Click where it should go and paste.", {
            id: "quotation-copied",
        });
    } catch {
        toast.error("Could not copy to the clipboard.", {
            id: "quotation-copied",
        });
    }
}

function CopyQuotationButton({
    markdown,
    onCopied,
}: {
    markdown: string;
    onCopied: () => void;
}) {
    return (
        <Tooltip
            title="Copy this quotation, then paste it (Ctrl+V / ⌘V) wherever you want another piece of it"
            placement="top"
        >
            <Button
                size="small"
                variant="outlined"
                startIcon={<ContentCopyOutlined />}
                onClick={() => {
                    onCopied();
                    copyQuotation(markdown);
                }}
                sx={{ textTransform: "none", fontSize: 13, py: 0.75 }}
            >
                Copy
            </Button>
        </Tooltip>
    );
}

/** Directive attribute values ride inside `key="…"`; strip the characters
 *  that would terminate the attribute or the directive itself. */
export function cleanDirectiveValue(value: string) {
    return value.replace(/["}\n]/g, "").trim();
}

function FigureDirectiveEditor({
    mdastNode,
    parentEditor,
    lexicalNode,
}: DirectiveEditorProps) {
    const attrs = mdastNode.attributes ?? {};
    const [anchorEl, setAnchorEl] = useState<HTMLElement | null>(null);

    const updateAttr = (key: string, value: string) => {
        parentEditor.update(() => {
            lexicalNode.setMdastNode({
                ...mdastNode,
                attributes: { ...attrs, [key]: cleanDirectiveValue(value) },
            });
        });
    };

    const handleDelete = () => {
        setAnchorEl(null);
        parentEditor.update(() => {
            lexicalNode.remove();
        });
    };

    return (
        <div contentEditable={false} className="group relative">
            <FigureEmbed
                src={attrs.src ?? ""}
                alt={attrs.alt ?? undefined}
                caption={attrs.caption ?? undefined}
                width={Number(attrs.width) || undefined}
                height={Number(attrs.height) || undefined}
            />
            <div className="absolute -top-3 -right-3 flex flex-col gap-1 opacity-0 group-hover:opacity-100 transition-opacity">
                <button
                    type="button"
                    onClick={(e) => setAnchorEl(e.currentTarget)}
                    title="Edit figure"
                    className="bg-white rounded-full p-1.5 text-stone-400 hover:text-stone-600 shadow-sm border border-stone-200"
                >
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="20"
                        height="20"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                    >
                        <title>Edit figure</title>
                        <path d="M17 3a2.85 2.83 0 1 1 4 4L7.5 20.5 2 22l1.5-5.5Z" />
                        <path d="m15 5 4 4" />
                    </svg>
                </button>
                <button
                    type="button"
                    onClick={handleDelete}
                    title="Remove figure"
                    className="bg-white rounded-full p-1.5 text-stone-400 hover:text-red-500 shadow-sm border border-stone-200"
                >
                    <svg
                        xmlns="http://www.w3.org/2000/svg"
                        width="20"
                        height="20"
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        strokeWidth="2"
                        strokeLinecap="round"
                        strokeLinejoin="round"
                    >
                        <title>Remove figure</title>
                        <path d="M3 6h18" />
                        <path d="M8 6V4h8v2" />
                        <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6" />
                        <path d="M10 11v6" />
                        <path d="M14 11v6" />
                    </svg>
                </button>
            </div>
            <Popover
                open={!!anchorEl}
                anchorEl={anchorEl}
                onClose={() => setAnchorEl(null)}
                anchorOrigin={{ vertical: "top", horizontal: "center" }}
                transformOrigin={{ vertical: "bottom", horizontal: "center" }}
                slotProps={{
                    paper: {
                        sx: { p: 2, mb: 1, width: 360 },
                    },
                }}
            >
                <div className="space-y-3">
                    <TextField
                        label="Alt text"
                        size="small"
                        fullWidth
                        defaultValue={attrs.alt ?? ""}
                        onBlur={(e) => updateAttr("alt", e.target.value)}
                        helperText="Describes the image for screen readers"
                    />
                    <TextField
                        label="Caption"
                        size="small"
                        fullWidth
                        defaultValue={attrs.caption ?? ""}
                        onBlur={(e) => updateAttr("caption", e.target.value)}
                    />
                </div>
            </Popover>
        </div>
    );
}

const figureDirectiveDescriptor: DirectiveDescriptor = {
    name: "figure",
    testNode: (node) => node.name === "figure",
    attributes: ["src", "alt", "caption", "width", "height"],
    hasChildren: false,
    type: "leafDirective",
    Editor: FigureDirectiveEditor,
};

/** Parse the sources attribute: "uuid1:pages,uuid2:pages" */
function parseCiteSources(sourcesStr: string) {
    return sourcesStr
        .split(",")
        .filter(Boolean)
        .map((entry) => {
            const [id, pages] = entry.split(":");
            return { id: id?.trim() ?? "", pages: pages?.trim() ?? "" };
        });
}

function CitationDirectiveEditor({
    mdastNode,
    parentEditor,
    lexicalNode,
}: DirectiveEditorProps) {
    const attrs = mdastNode.attributes ?? {};
    const sourcesStr = (attrs.sources as string) ?? "";
    const label = (attrs.label as string) ?? "";
    const sourceNames = ((attrs.sourceNames as string) ?? "")
        .split("|")
        .filter(Boolean);
    const [anchorEl, setAnchorEl] = useState<HTMLElement | null>(null);

    const entries = parseCiteSources(sourcesStr);

    const displayText = label ? `(${label})` : "(cite)";

    const handleUpdate = (newEntries: CitationEntry[]) => {
        const sourcesValue = newEntries
            .map((e) => (e.pages ? `${e.sourceId}:${e.pages}` : e.sourceId))
            .join(",");
        const newLabel = buildCitationLabel(newEntries);
        const newSourceNames = newEntries.map((e) => e.sourceLabel).join("|");
        parentEditor.update(() => {
            lexicalNode.setMdastNode({
                ...mdastNode,
                attributes: {
                    ...attrs,
                    sources: sourcesValue,
                    label: newLabel,
                    sourceNames: newSourceNames,
                },
            });
        });
        setAnchorEl(null);
    };

    const handleDelete = () => {
        parentEditor.update(() => {
            lexicalNode.remove();
        });
    };

    return (
        <span contentEditable={false} className="inline">
            <span
                className="inline-flex items-center gap-0.5 bg-amber-50 border border-amber-200 rounded px-1 py-0.5 text-xs text-amber-800 cursor-pointer hover:bg-amber-100"
                onClick={(e) => setAnchorEl(e.currentTarget)}
                onKeyDown={(e) => {
                    if (e.key === "Backspace" || e.key === "Delete")
                        handleDelete();
                }}
            >
                {displayText}
            </span>
            <CitationPopover
                anchorEl={anchorEl}
                onClose={() => setAnchorEl(null)}
                onConfirm={handleUpdate}
                initialEntries={entries.map((e, i) => ({
                    sourceId: e.id,
                    sourceLabel: sourceNames[i] ?? e.id,
                    pages: e.pages,
                }))}
            />
        </span>
    );
}

/**
 * Build a Chicago author-date label from popover entries.
 * Each entry has sourceLabel like "Immanuel Kant — Kritik der reinen Vernunft"
 * We extract the author last name and year from it.
 */
function buildCitationLabel(
    entries: {
        sourceId: string;
        sourceLabel: string;
        pages: string;
        year?: string;
        authorLastName?: string;
    }[],
): string {
    return entries
        .map((e) => {
            const author = e.authorLastName ?? "Unknown";
            const year = e.year ?? "n.d.";
            return e.pages
                ? `${author} ${year}, ${e.pages}`
                : `${author} ${year}`;
        })
        .join("; ");
}

const citationDirectiveDescriptor: DirectiveDescriptor = {
    name: "cite",
    testNode: (node) => node.name === "cite",
    attributes: ["sources", "label", "sourceNames"],
    hasChildren: false,
    type: "textDirective",
    Editor: CitationDirectiveEditor,
};

function InsertQuotationButton({ onClick }: { onClick: () => void }) {
    return (
        <button
            type="button"
            onClick={onClick}
            className="px-2 py-1 text-xs rounded hover:bg-stone-200 text-stone-600"
            title="Insert quotation (Ctrl+' or ⌘')"
        >
            Quotation
        </button>
    );
}

function InsertFigureButton({ onClick }: { onClick: () => void }) {
    return (
        <button
            type="button"
            onClick={onClick}
            className="px-2 py-1 text-xs rounded hover:bg-stone-200 text-stone-600"
            title="Insert Figure"
        >
            Figure
        </button>
    );
}

function InsertCitationButton({
    onClick,
}: {
    onClick: (e: React.MouseEvent<HTMLButtonElement>) => void;
}) {
    return (
        <button
            type="button"
            onClick={onClick}
            className="px-2 py-1 text-xs rounded hover:bg-stone-200 text-stone-600"
            title="Insert Citation"
        >
            Cite
        </button>
    );
}

function ZenToggleButton({
    zen,
    onClick,
}: {
    zen: boolean;
    onClick: () => void;
}) {
    return (
        <button
            type="button"
            onClick={onClick}
            aria-pressed={zen}
            className="px-2 py-1 text-xs rounded hover:bg-stone-200 text-stone-600 aria-pressed:bg-stone-300 aria-pressed:text-stone-900"
            title={
                zen
                    ? "Exit zen mode (Esc)"
                    : "Zen mode: hide everything but the text. Pair it with your browser's full screen (F11) for the full effect."
            }
        >
            Zen
        </button>
    );
}

export interface FigureInsert {
    src: string;
    alt?: string;
    caption?: string;
    width?: number;
    height?: number;
}

export interface ArticleEditorHandle {
    insertQuotation: (result: QuotationPickerResult) => void;
    insertCitation: (entries: { sourceId: string; pages: string }[]) => void;
    insertFigure: (figure: FigureInsert) => void;
}

interface ArticleEditorProps {
    markdown: string;
    onChange: (markdown: string) => void;
    onInsertQuotationClick: () => void;
    onInsertFigureClick: () => void;
    /** An image was dropped or pasted onto the editing surface. */
    onImageFile: (file: File) => void;
    readOnly?: boolean;
    zen?: boolean;
    onToggleZen?: () => void;
}

export const ArticleEditor = forwardRef<
    ArticleEditorHandle,
    ArticleEditorProps
>(
    (
        {
            markdown,
            onChange,
            onInsertQuotationClick,
            onInsertFigureClick,
            onImageFile,
            readOnly,
            zen,
            onToggleZen,
        },
        ref,
    ) => {
        const editorRef = useRef<MDXEditorMethods>(null);
        // MDXEditor themes its toolbar and popups from this class (it also
        // forwards it to the portalled dialogs), so it follows our scheme.
        const { colorScheme } = useColorScheme();
        const [citeAnchorEl, setCiteAnchorEl] = useState<HTMLElement | null>(
            null,
        );

        // Capture-phase handlers so an image drop/paste is claimed before
        // Lexical's own listeners on the contentEditable see the event.
        // Text drops and pastes fall through untouched.
        const handleDropCapture = (e: React.DragEvent) => {
            if (readOnly) return;
            const file = imageFileFrom(e.dataTransfer);
            if (file) {
                e.preventDefault();
                e.stopPropagation();
                onImageFile(file);
            }
        };
        const handleDragOverCapture = (e: React.DragEvent) => {
            if (!readOnly && e.dataTransfer.types.includes("Files")) {
                e.preventDefault();
            }
        };
        const handlePasteCapture = (e: React.ClipboardEvent) => {
            if (readOnly) return;
            const file = imageFileFrom(e.clipboardData);
            if (file) {
                e.preventDefault();
                e.stopPropagation();
                onImageFile(file);
                return;
            }
            // A copied quotation pastes back as a live quotation; in the
            // source view it stays plain markup.
            const inRichText = (e.target as HTMLElement).closest(
                "[data-lexical-editor]",
            );
            const pasted = e.clipboardData.getData("text/plain").trim();
            const copied = inRichText && COPIED_QUOTATION.exec(pasted);
            if (copied) {
                e.preventDefault();
                e.stopPropagation();
                editorRef.current?.insertMarkdown(
                    copied[1] === ":quote" ? pasted : `\n${pasted}\n`,
                );
            }
        };

        useImperativeHandle(
            ref,
            () => ({
                insertQuotation: (result) => {
                    if (!editorRef.current) return;
                    if (result.source_type === "article") {
                        const directive = `\n::article-quotation{id="${result.id}"}\n`;
                        editorRef.current.insertMarkdown(directive);
                        return;
                    }
                    const parts = [
                        `book="${result.book}"`,
                        `node="${result.node}"`,
                    ];
                    if (result.sid) {
                        parts.push(`sid="${result.sid}"`);
                        if (result.sidEnd) {
                            parts.push(`sid_end="${result.sidEnd}"`);
                        }
                    } else {
                        parts.push(`start="${result.start}"`);
                        if (result.end != null) {
                            parts.push(`end="${result.end}"`);
                        }
                    }
                    parts.push(
                        `kind="${result.kind}"`,
                        `mode="${result.mode}"`,
                    );
                    if (result.placement === "inline") {
                        editorRef.current.insertMarkdown(
                            `:quote{${parts.join(" ")}}`,
                        );
                        return;
                    }
                    parts.push(`layout="${result.layout}"`);
                    const directive = `\n::quotation{${parts.join(" ")}}\n`;
                    editorRef.current.insertMarkdown(directive);
                },
                insertCitation: (entries) => {
                    if (!editorRef.current) return;
                    const sourcesValue = entries
                        .map((e) =>
                            e.pages ? `${e.sourceId}:${e.pages}` : e.sourceId,
                        )
                        .join(",");
                    const directive = `:cite{sources="${sourcesValue}"}`;
                    editorRef.current.insertMarkdown(directive);
                },
                insertFigure: (figure) => {
                    if (!editorRef.current) return;
                    const parts = [`src="${figure.src}"`];
                    if (figure.alt) {
                        parts.push(`alt="${cleanDirectiveValue(figure.alt)}"`);
                    }
                    if (figure.caption) {
                        parts.push(
                            `caption="${cleanDirectiveValue(figure.caption)}"`,
                        );
                    }
                    if (figure.width) parts.push(`width="${figure.width}"`);
                    if (figure.height) parts.push(`height="${figure.height}"`);
                    const directive = `\n::figure{${parts.join(" ")}}\n`;
                    editorRef.current.insertMarkdown(directive);
                },
            }),
            [],
        );

        const handleCiteConfirm = (entries: CitationEntry[]) => {
            setCiteAnchorEl(null);
            if (!editorRef.current) return;
            const sourcesValue = entries
                .map((e) => (e.pages ? `${e.sourceId}:${e.pages}` : e.sourceId))
                .join(",");
            const label = buildCitationLabel(entries);
            const names = entries.map((e) => e.sourceLabel).join("|");
            const directive = `:cite{sources="${sourcesValue}" label="${label}" sourceNames="${names}"}`;
            editorRef.current.insertMarkdown(directive);
        };

        const [charsOpen, setCharsOpen] = useState(false);
        const focusText = () => editorRef.current?.focus();

        const handleShortcut = (e: React.KeyboardEvent) => {
            if (readOnly || !(e.ctrlKey || e.metaKey) || e.altKey) return;
            if (e.key === "'") {
                e.preventDefault();
                onInsertQuotationClick();
            } else if (e.key === "/") {
                e.preventDefault();
                setCharsOpen(true);
            }
        };

        return (
            <div
                onKeyDown={handleShortcut}
                onDropCapture={handleDropCapture}
                onDragOverCapture={handleDragOverCapture}
                onPasteCapture={handlePasteCapture}
            >
                <MDXEditor
                    ref={editorRef}
                    markdown={markdown}
                    onChange={onChange}
                    readOnly={readOnly}
                    className={colorScheme === "dark" ? "dark-theme" : ""}
                    contentEditableClassName="!prose !prose-stone dark:!prose-invert !max-w-none min-h-[400px] font-serif"
                    plugins={[
                        headingsPlugin(),
                        listsPlugin(),
                        quotePlugin(),
                        thematicBreakPlugin(),
                        linkPlugin(),
                        linkDialogPlugin(),
                        markdownShortcutPlugin(),
                        emDashPlugin(),
                        directivesPlugin({
                            directiveDescriptors: [
                                quotationDirectiveDescriptor,
                                inlineQuotationDirectiveDescriptor,
                                articleQuotationDirectiveDescriptor,
                                citationDirectiveDescriptor,
                                figureDirectiveDescriptor,
                            ],
                        }),
                        diffSourcePlugin({
                            viewMode: "rich-text",
                        }),
                        toolbarPlugin({
                            toolbarClassName: "article-editor-toolbar",
                            toolbarContents: () => (
                                <DiffSourceToggleWrapper
                                    options={["rich-text", "source"]}
                                >
                                    <BoldItalicUnderlineToggles />
                                    <CodeToggle />
                                    <CreateLink />
                                    <Separator />
                                    <BlockTypeSelect />
                                    <Separator />
                                    <ListsToggle />
                                    <InsertThematicBreak />
                                    <SpecialCharacterPicker
                                        open={charsOpen}
                                        onOpenChange={setCharsOpen}
                                        onDone={focusText}
                                    />
                                    <Separator />
                                    <InsertQuotationButton
                                        onClick={onInsertQuotationClick}
                                    />
                                    <InsertFigureButton
                                        onClick={onInsertFigureClick}
                                    />
                                    <InsertCitationButton
                                        onClick={(e) =>
                                            setCiteAnchorEl(
                                                e.currentTarget as HTMLElement,
                                            )
                                        }
                                    />
                                    {onToggleZen && (
                                        <ZenToggleButton
                                            zen={!!zen}
                                            onClick={onToggleZen}
                                        />
                                    )}
                                </DiffSourceToggleWrapper>
                            ),
                        }),
                    ]}
                />
                <CitationPopover
                    anchorEl={citeAnchorEl}
                    onClose={() => setCiteAnchorEl(null)}
                    onConfirm={handleCiteConfirm}
                />
            </div>
        );
    },
);

ArticleEditor.displayName = "ArticleEditor";
