import {
    Alert,
    Button,
    Dialog,
    DialogActions,
    DialogContent,
    DialogTitle,
    Tab,
    Tabs,
    TextField,
} from "@mui/material";
import parse from "html-react-parser";
import { type MouseEvent, useRef, useState } from "react";
import {
    layerSentences,
    QuotationCard,
    type QuotationCardProps,
    useQuotationPassage,
} from "./QuotationCard";
import {
    applyEdits,
    decodeEdits,
    type EditPoint,
    encodeEdits,
    makeEdit,
    type QuotationEdit,
    type QuotationLayer,
} from "./quotationEdits";

export interface QuotationTrimDialogProps {
    card: Omit<QuotationCardProps, "edits" | "showTrimWarning">;
    edits?: string;
    onSave: (edits: string | undefined) => void;
    onClose: () => void;
}

interface Box {
    left: number;
    top: number;
    width: number;
    height: number;
}

interface PendingSelection {
    from: EditPoint;
    to: EditPoint;
    /** Where the selection sits on screen, relative to the view. The
     *  view isn't editable, so the browser draws no caret, and its
     *  highlight vanishes once the text field takes focus. */
    boxes: Box[];
}

function selectionBoxes(root: HTMLElement, range: Range): Box[] {
    const origin = root.getBoundingClientRect();
    const rects = Array.from(range.getClientRects());
    if (rects.length === 0) rects.push(range.getBoundingClientRect());
    return rects
        .filter((r) => r.height > 0)
        .map((r) => ({
            left: r.left - origin.left,
            top: r.top - origin.top,
            width: r.width,
            height: r.height,
        }));
}

type TextAction = "alter" | "insert" | null;

/** The selection endpoint as an offset into its sentence's plain text:
 *  footnote markers and preview brackets don't count, struck text does. */
function pointAt(
    root: HTMLElement,
    node: Node,
    offset: number,
): EditPoint | null {
    const element =
        node.nodeType === Node.ELEMENT_NODE
            ? (node as Element)
            : node.parentElement;
    const sentence = element?.closest("[data-sid]");
    const sid = sentence?.getAttribute("data-sid");
    if (!sentence || !sid || !root.contains(sentence)) return null;
    const range = document.createRange();
    range.setStart(sentence, 0);
    range.setEnd(node, offset);
    const fragment = range.cloneContents();
    for (const n of fragment.querySelectorAll("sup, ins")) n.remove();
    return { sid, offset: fragment.textContent?.length ?? 0 };
}

function layersFor(mode: QuotationCardProps["mode"]): QuotationLayer[] {
    if (mode === "source") return ["source"];
    if (mode === "translation") return ["translation"];
    return ["translation", "source"];
}

export function QuotationTrimDialog({
    card,
    edits,
    onSave,
    onClose,
}: QuotationTrimDialogProps) {
    const { data, isPending } = useQuotationPassage(card);
    const item = data?.data?.items?.[0];

    const initial = decodeEdits(edits);
    const [draft, setDraft] = useState<QuotationEdit[]>(initial ?? []);
    const layers = layersFor(card.mode);
    const [layer, setLayer] = useState<QuotationLayer>(layers[0]);
    const [pending, setPending] = useState<PendingSelection | null>(null);
    const [selectedEdit, setSelectedEdit] = useState<number | null>(null);
    const [textAction, setTextAction] = useState<TextAction>(null);
    const [text, setText] = useState("");
    const [error, setError] = useState<string | null>(null);
    const viewRef = useRef<HTMLDivElement>(null);

    const entries = item ? layerSentences(item.sentences, layer) : [];
    const passages = entries.map((e) => e.passage);
    const draftIndexes = draft.flatMap((e, i) =>
        e.layer === layer ? [i] : [],
    );
    const layerEdits = draftIndexes.map((i) => draft[i]);
    const preview = applyEdits(passages, layerEdits, "preview");

    const clearSelection = () => {
        window.getSelection()?.removeAllRanges();
        setPending(null);
        setSelectedEdit(null);
        setTextAction(null);
        setText("");
        setError(null);
    };

    const switchLayer = (next: QuotationLayer) => {
        clearSelection();
        setLayer(next);
    };

    const handleMouseUp = (event: MouseEvent<HTMLDivElement>) => {
        const root = viewRef.current;
        const selection = window.getSelection();
        if (!root || !selection || selection.rangeCount === 0) return;
        const range = selection.getRangeAt(0);
        if (!root.contains(range.commonAncestorContainer)) return;

        const editEl = (event.target as Element).closest("[data-edit]");
        if (range.collapsed && editEl) {
            const index =
                draftIndexes[Number(editEl.getAttribute("data-edit"))];
            setPending(null);
            setSelectedEdit(index);
            setText(draft[index].text);
            setTextAction(null);
            setError(null);
            return;
        }

        const from = pointAt(root, range.startContainer, range.startOffset);
        const to = pointAt(root, range.endContainer, range.endOffset);
        setSelectedEdit(null);
        setTextAction(null);
        setText("");
        if (!from || !to) {
            setPending(null);
            setError("Start and end the selection inside the passage text.");
            return;
        }
        setPending({ from, to, boxes: selectionBoxes(root, range) });
        setError(null);
    };

    const addEdit = (bracketText: string) => {
        if (!pending) return;
        if (preview.failed) {
            setError("Reset this layer before adding new edits.");
            return;
        }
        const edit = makeEdit(
            passages,
            layer,
            pending.from,
            pending.to,
            bracketText,
        );
        if (!edit || (edit.exact === "" && bracketText === "")) {
            setError("Select some text first.");
            return;
        }
        if (applyEdits(passages, [...layerEdits, edit]).failed) {
            setError("This overlaps an existing edit. Remove that edit first.");
            return;
        }
        setDraft([...draft, edit]);
        clearSelection();
    };

    const updateSelected = (bracketText: string) => {
        if (selectedEdit === null) return;
        setDraft(
            draft.map((e, i) =>
                i === selectedEdit ? { ...e, text: bracketText } : e,
            ),
        );
        clearSelection();
    };

    const removeSelected = () => {
        setDraft(draft.filter((_, i) => i !== selectedEdit));
        clearSelection();
    };

    const isCollapsed =
        pending &&
        pending.from.sid === pending.to.sid &&
        pending.from.offset === pending.to.offset;
    const selected = selectedEdit === null ? null : draft[selectedEdit];

    const textForm = (label: string, onApply: (value: string) => void) => (
        <div className="flex items-center gap-2">
            <TextField
                size="small"
                autoFocus
                label={label}
                value={text}
                onChange={(e) => setText(e.target.value)}
                onKeyDown={(e) => {
                    if (e.key === "Enter" && text.trim()) onApply(text.trim());
                }}
                slotProps={{
                    input: {
                        startAdornment: (
                            <span className="text-stone-400">[</span>
                        ),
                        endAdornment: <span className="text-stone-400">]</span>,
                    },
                }}
            />
            <Button
                size="small"
                variant="contained"
                disabled={!text.trim()}
                onClick={() => onApply(text.trim())}
            >
                Apply
            </Button>
        </div>
    );

    const toolbar = (() => {
        if (selected) {
            const isOmission = selected.text === "";
            return (
                <div className="flex flex-wrap items-center gap-2">
                    {isOmission ? (
                        <span className="text-sm text-stone-600">
                            Omitted: “{selected.exact}”
                        </span>
                    ) : (
                        textForm(
                            selected.exact ? "Replacement" : "Insertion",
                            updateSelected,
                        )
                    )}
                    <Button size="small" color="error" onClick={removeSelected}>
                        Remove edit
                    </Button>
                </div>
            );
        }
        if (!pending) return null;
        if (textAction) {
            return textForm(
                textAction === "alter" ? "Replacement" : "Insertion",
                addEdit,
            );
        }
        return isCollapsed ? (
            <Button
                size="small"
                variant="outlined"
                onClick={() => setTextAction("insert")}
            >
                Insert [ ]
            </Button>
        ) : (
            <div className="flex gap-2">
                <Button
                    size="small"
                    variant="contained"
                    onClick={() => addEdit("")}
                >
                    Omit [...]
                </Button>
                <Button
                    size="small"
                    variant="outlined"
                    onClick={() => setTextAction("alter")}
                >
                    Alter [ ]
                </Button>
            </div>
        );
    })();

    const canEdit = !!item && item.sentences.length > 0 && !item.figure_html;

    const body = (() => {
        if (isPending)
            return <p className="text-sm text-stone-400">Loading…</p>;
        if (!item || item.sentences.length === 0) {
            return <p className="text-sm text-red-400">Quotation not found.</p>;
        }
        if (item.figure_html) {
            return (
                <p className="text-sm text-stone-500">
                    Figure quotations can’t be trimmed.
                </p>
            );
        }
        return (
            <div className="space-y-3">
                {initial === null && (
                    <Alert severity="warning">
                        The saved trimming couldn’t be read. Saving replaces it.
                    </Alert>
                )}
                {preview.failed && (
                    <Alert
                        severity="warning"
                        action={
                            <Button
                                color="inherit"
                                size="small"
                                onClick={() => {
                                    setDraft(
                                        draft.filter((e) => e.layer !== layer),
                                    );
                                    clearSelection();
                                }}
                            >
                                Reset
                            </Button>
                        }
                    >
                        These edits no longer match the text. Reset this layer
                        and trim it again.
                    </Alert>
                )}
                <div
                    ref={viewRef}
                    onMouseUp={handleMouseUp}
                    lang={
                        layer === "source"
                            ? item.source?.language
                            : item.language
                    }
                    className="relative rounded border border-stone-200 p-3 text-sm leading-relaxed text-stone-800 [&>[data-sid]]:after:content-['_'] [&_del]:cursor-pointer [&_del]:text-stone-400 [&_ins]:mx-0.5 [&_ins]:cursor-pointer [&_ins]:rounded [&_ins]:bg-amber-100 [&_ins]:px-0.5 [&_ins]:no-underline"
                    style={{ fontFamily: "'Libre Baskerville', serif" }}
                >
                    {entries.map((e, i) => (
                        <span key={e.passage.id} data-sid={e.passage.id}>
                            {parse(preview.htmls[i])}
                        </span>
                    ))}
                    {pending?.boxes.map((box) =>
                        isCollapsed ? (
                            <span
                                key={`${box.left}:${box.top}`}
                                aria-hidden
                                className="pointer-events-none absolute w-0.5 animate-pulse bg-blue-600"
                                style={{
                                    left: box.left - 1,
                                    top: box.top,
                                    height: box.height,
                                }}
                            />
                        ) : (
                            <span
                                key={`${box.left}:${box.top}`}
                                aria-hidden
                                className="pointer-events-none absolute bg-blue-300/40"
                                style={box}
                            />
                        ),
                    )}
                </div>
                <div className="flex min-h-10 flex-wrap items-center gap-3">
                    {toolbar}
                    {error && <p className="text-sm text-red-500">{error}</p>}
                </div>
                <div>
                    <p className="mb-1 text-xs font-medium text-stone-400">
                        Preview
                    </p>
                    <QuotationCard {...card} edits={encodeEdits(draft)} />
                </div>
            </div>
        );
    })();

    return (
        <Dialog open onClose={onClose} maxWidth="md" fullWidth>
            <DialogTitle
                component="div"
                className="flex items-start gap-6 select-none"
            >
                <h2 className="shrink-0 text-xl font-medium">Trim quotation</h2>
                {canEdit && (
                    <p className="pt-1 text-sm font-normal text-stone-500">
                        Select text to omit or alter it, click between words to
                        insert, or click an edit to change it.
                    </p>
                )}
            </DialogTitle>
            <DialogContent>
                {layers.length > 1 && (
                    <Tabs
                        value={layer}
                        onChange={(_, next) => switchLayer(next)}
                        sx={{ mb: 2 }}
                    >
                        <Tab value="translation" label="Translation" />
                        <Tab value="source" label="Source" />
                    </Tabs>
                )}
                {body}
            </DialogContent>
            <DialogActions>
                <Button
                    color="inherit"
                    disabled={draft.every((e) => e.layer !== layer)}
                    onClick={() => {
                        setDraft(draft.filter((e) => e.layer !== layer));
                        clearSelection();
                    }}
                >
                    Reset {layers.length > 1 ? "this layer" : "all"}
                </Button>
                <span className="flex-1" />
                <Button color="inherit" onClick={onClose}>
                    Cancel
                </Button>
                <Button
                    variant="contained"
                    onClick={() => onSave(encodeEdits(draft))}
                >
                    Save
                </Button>
            </DialogActions>
        </Dialog>
    );
}
