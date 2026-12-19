import SwapVertOutlined from "@mui/icons-material/SwapVertOutlined";
import {
    Button,
    Checkbox,
    Dialog,
    DialogActions,
    DialogContent,
    DialogTitle,
    FormControl,
    FormControlLabel,
    InputLabel,
    MenuItem,
    Select,
    TextField,
    ToggleButton,
    ToggleButtonGroup,
} from "@mui/material";
import { useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import toast from "react-hot-toast";
import { FetchError } from "../../../api/fetcher";
import type {
    LinkedPassage,
    ReferenceDirection,
    ResourceResponse,
    ResourceScope,
    SentenceKind,
    SourceResponse,
    VerbatimKind,
} from "../../../api/model";
import {
    useCreateResource,
    useUpdateResource,
} from "../../../api/resources/resources";
import { useSearchSources } from "../../../api/sources/sources";
import { useDebouncedValue } from "../../../hooks/useDebouncedValue";
import { SourceFormModal } from "../../source";
import { invalidateReferences } from "../invalidateReferences";
import { type LinkEnd, linkEndLabel } from "../pendingLink";
import { DIRECTION_COLORS, DIRECTION_LABELS } from "../references";

const RESOURCE_TYPES = ["verbatim", "paraphrase", "allusion"] as const;
const VERBATIM_KINDS = ["entirety", "fragmentary"] as const;

type ResourceType = (typeof RESOURCE_TYPES)[number];

interface ResourceFormModalProps {
    open: boolean;
    onClose: () => void;
    bookSlug: string;
    mode: "create" | "edit";
    initialData?: ResourceResponse;
    defaultType?: ResourceType;
    /** Direction of a new resource, from the panel view it was added in. */
    defaultDirection?: ReferenceDirection;
    /** Both ends of a new passage link; the form then posts to the citing
     *  passage's book rather than `bookSlug`. */
    link?: { citing: LinkEnd; cited: LinkEnd };
    /** Starts a passage link on the current selection, in the chosen
     *  direction, so the reader can go and pick the other passage. */
    onStartLink?: (direction: ReferenceDirection) => void;
    /** Called after a successful create, before the form closes. */
    onCreated?: () => void;
    defaultSentenceStart?: number;
    defaultSentenceEnd?: number;
    defaultSentenceKind?: SentenceKind;
    /** Text of the highlighted selection, used to seed Quoted Text for a new
     * verbatim resource (editable). Ignored for other types and for edits. */
    defaultQuotedText?: string;
    isAdmin?: boolean;
    /** Editors publish immediately; everyone else's create is a submission
     * that enters the review queue. Governs copy and editor-only fields. */
    isEditor?: boolean;
}

/** Editorial weight (ADR 0017): orders a passage's references with readers'
 *  upvotes. */
const WEIGHTS = [
    { value: 1, label: "1 · Passing mention" },
    { value: 2, label: "2 · Substantive" },
    { value: 3, label: "3 · Central to the argument" },
];

const SCOPES = [
    { value: "work", label: "The work (all editions)" },
    { value: "language", label: "This language's editions" },
    { value: "edition", label: "This edition only" },
] as const;

interface InitialFormState {
    resourceType: ResourceType;
    verbatimKind: VerbatimKind;
    sentenceStart: string;
    sentenceEnd: string;
    sentenceKind: SentenceKind;
    sourceId: string;
    sourceLabel: string;
    sourcePageStart: string;
    sourcePageEnd: string;
    sourceLocationFreeform: string;
    useFreeformLocation: boolean;
    quotedText: string;
    editorNote: string;
    isFeatured: boolean;
    weight: number;
    adminNotes: string;
    scope: ResourceScope;
}

interface FormDefaults {
    type?: ResourceType;
    sentenceStart?: number;
    sentenceEnd?: number;
    sentenceKind?: SentenceKind;
    quotedText?: string;
}

function getInitialFormState(
    initialData: ResourceResponse | undefined,
    defaults: FormDefaults,
): InitialFormState {
    if (initialData) {
        return {
            resourceType: initialData.resource_type,
            verbatimKind: initialData.verbatim_kind ?? "entirety",
            sentenceStart: String(initialData.anchor_sentence_start_number),
            sentenceEnd:
                initialData.anchor_sentence_end_number != null
                    ? String(initialData.anchor_sentence_end_number)
                    : "",
            sentenceKind: initialData.sentence_kind,
            sourceId: initialData.source?.id ?? "",
            sourceLabel: initialData.source?.title ?? "",
            sourcePageStart:
                initialData.source_page_start != null
                    ? String(initialData.source_page_start)
                    : "",
            sourcePageEnd:
                initialData.source_page_end != null
                    ? String(initialData.source_page_end)
                    : "",
            sourceLocationFreeform: initialData.source_location_freeform ?? "",
            useFreeformLocation: !!initialData.source_location_freeform,
            quotedText: initialData.quoted_text ?? "",
            editorNote: initialData.editor_note ?? "",
            isFeatured: initialData.is_featured,
            weight: initialData.weight,
            adminNotes: initialData.admin_notes ?? "",
            scope: initialData.scope,
        };
    }
    return {
        resourceType: defaults.type ?? "verbatim",
        verbatimKind: "entirety",
        sentenceStart: String(defaults.sentenceStart ?? ""),
        sentenceEnd:
            defaults.sentenceEnd != null ? String(defaults.sentenceEnd) : "",
        sentenceKind: defaults.sentenceKind ?? "body",
        sourceId: "",
        sourceLabel: "",
        sourcePageStart: "",
        sourcePageEnd: "",
        sourceLocationFreeform: "",
        useFreeformLocation: false,
        // Seed the quote from the highlighted selection for verbatim only; a
        // paraphrase is reworded and an allusion has no quote.
        quotedText:
            defaults.type === "verbatim" ? (defaults.quotedText ?? "") : "",
        editorNote: "",
        isFeatured: false,
        weight: 2,
        adminNotes: "",
        scope: "work",
    };
}

export function ResourceFormModal({
    open,
    onClose,
    bookSlug,
    mode,
    initialData,
    defaultType,
    defaultDirection = "referenced_by",
    link,
    onStartLink,
    onCreated,
    defaultSentenceStart,
    defaultSentenceEnd,
    defaultSentenceKind,
    defaultQuotedText,
    isAdmin,
    isEditor = false,
}: ResourceFormModalProps) {
    const isEdit = mode === "edit" && initialData;
    // A non-editor creating a resource is really submitting a suggestion for
    // review; editors (and any edit) publish/save directly.
    const isSubmission = !isEdit && !isEditor;
    const initial = getInitialFormState(isEdit ? initialData : undefined, {
        type: defaultType,
        sentenceStart: defaultSentenceStart,
        sentenceEnd: defaultSentenceEnd,
        sentenceKind: defaultSentenceKind,
        quotedText: defaultQuotedText,
    });

    const [direction, setDirection] = useState<ReferenceDirection>(
        isEdit ? initialData.direction : defaultDirection,
    );
    const [counterpart, setCounterpart] = useState<"external" | "passage">(
        "external",
    );
    const [linkEnds, setLinkEnds] = useState(link);
    // An existing link keeps its target; only a new one picks its ends.
    const editedLink = isEdit ? initialData.linked_passage : undefined;
    const isLink = !!linkEnds || !!editedLink;
    const awaitingPassage = !isEdit && !linkEnds && counterpart === "passage";

    const [resourceType, setResourceType] = useState(initial.resourceType);
    const [verbatimKind, setVerbatimKind] = useState(initial.verbatimKind);
    const [sentenceStart, setSentenceStart] = useState(initial.sentenceStart);
    const [sentenceEnd, setSentenceEnd] = useState(initial.sentenceEnd);
    const [sentenceKind, setSentenceKind] = useState(initial.sentenceKind);

    // Source
    const [sourceId, setSourceId] = useState(initial.sourceId);
    const [sourceLabel, setSourceLabel] = useState(initial.sourceLabel);
    const [sourceSearch, setSourceSearch] = useState("");
    const debouncedSourceSearch = useDebouncedValue(sourceSearch);
    const { data: sourceResults } = useSearchSources(
        { q: debouncedSourceSearch },
        { query: { enabled: debouncedSourceSearch.length >= 3 } },
    );

    // Source location
    const [sourcePageStart, setSourcePageStart] = useState(
        initial.sourcePageStart,
    );
    const [sourcePageEnd, setSourcePageEnd] = useState(initial.sourcePageEnd);
    const [sourceLocationFreeform, setSourceLocationFreeform] = useState(
        initial.sourceLocationFreeform,
    );
    const [useFreeformLocation, setUseFreeformLocation] = useState(
        initial.useFreeformLocation,
    );

    // Content
    const [quotedText, setQuotedText] = useState(initial.quotedText);
    const [editorNote, setEditorNote] = useState(initial.editorNote);
    const [isFeatured, setIsFeatured] = useState(initial.isFeatured);
    const [weight, setWeight] = useState(initial.weight);
    const [adminNotes, setAdminNotes] = useState(initial.adminNotes);
    const [scope, setScope] = useState(initial.scope);

    // Source creation modal
    const [sourceModalOpen, setSourceModalOpen] = useState(false);

    const queryClient = useQueryClient();

    const createMutation = useCreateResource({
        mutation: {
            onSuccess: () => {
                toast.success(
                    isSubmission
                        ? "Thanks — your suggestion was submitted for review."
                        : "Resource created",
                );
                onCreated?.();
                invalidateAndClose();
            },
            onError: (err: unknown) =>
                toast.error(
                    err instanceof FetchError && err.message
                        ? err.message
                        : isSubmission
                          ? "Failed to submit suggestion"
                          : "Failed to create resource",
                ),
        },
    });

    const updateMutation = useUpdateResource({
        mutation: {
            onSuccess: () => {
                toast.success("Resource updated");
                invalidateAndClose();
            },
            onError: (err: unknown) =>
                toast.error(
                    err instanceof FetchError && err.message
                        ? err.message
                        : "Failed to update resource",
                ),
        },
    });

    const invalidateAndClose = () => {
        invalidateReferences(queryClient);
        onClose();
    };

    const handleSubmit = () => {
        if (linkEnds && !isEdit) {
            const { citing, cited } = linkEnds;
            createMutation.mutate({
                slug: citing.bookSlug,
                data: {
                    direction: "refers_to",
                    resource_type: resourceType,
                    verbatim_kind:
                        resourceType === "verbatim" ? verbatimKind : null,
                    sentence_start: citing.start,
                    sentence_end: citing.end,
                    sentence_kind: citing.kind,
                    target: {
                        book_slug: cited.bookSlug,
                        sentence_start: cited.start,
                        sentence_end: cited.end,
                        sentence_kind: cited.kind,
                    },
                    editor_note: editorNote.trim() || null,
                    is_featured: isFeatured,
                    weight,
                    admin_notes: adminNotes.trim() || null,
                    scope,
                },
            });
            return;
        }

        const start = Number.parseInt(sentenceStart, 10);
        if (Number.isNaN(start)) {
            toast.error("Sentence start is required");
            return;
        }

        const end = sentenceEnd ? Number.parseInt(sentenceEnd, 10) : undefined;
        if (end != null && end - start + 1 > 15) {
            toast.error("Range cannot exceed 15 sentences");
            return;
        }

        // Nullable fields send `null` (not `undefined`) when empty so an edit
        // that empties a field clears it rather than leaving the old value.
        // Harmless on create (null and absent both insert NULL).
        // A link's `source` is the linked book, not a counterpart of its own,
        // so an edit never sends source fields back.
        const sourceFields = editedLink
            ? {}
            : {
                  source_id: sourceId || null,
                  source_page_start:
                      !useFreeformLocation && sourcePageStart
                          ? Number.parseInt(sourcePageStart, 10)
                          : null,
                  source_page_end:
                      !useFreeformLocation && sourcePageEnd
                          ? Number.parseInt(sourcePageEnd, 10)
                          : null,
                  source_location_freeform:
                      useFreeformLocation && sourceLocationFreeform.trim()
                          ? sourceLocationFreeform.trim()
                          : null,
                  quoted_text: quotedText.trim() || null,
              };
        const payload = {
            resource_type: resourceType,
            verbatim_kind: resourceType === "verbatim" ? verbatimKind : null,
            sentence_start: start,
            sentence_end: end,
            sentence_kind: sentenceKind,
            ...sourceFields,
            editor_note: editorNote.trim() || null,
            is_featured: isFeatured,
            weight,
            admin_notes: adminNotes.trim() || null,
            scope,
        };

        if (isEdit) {
            updateMutation.mutate({
                slug: bookSlug,
                id: initialData.id,
                data: editedLink ? payload : { ...payload, direction },
            });
        } else {
            createMutation.mutate({
                slug: bookSlug,
                data: { ...payload, direction },
            });
        }
    };

    const handleSourceCreated = (source: SourceResponse) => {
        setSourceId(source.id);
        setSourceLabel(source.title);
        setSourceSearch("");
        setSourceModalOpen(false);
    };

    return (
        <>
            <Dialog open={open} onClose={onClose} maxWidth="sm" fullWidth>
                <DialogTitle sx={{ fontSize: 16 }}>
                    {isEdit
                        ? isLink
                            ? "Edit Link"
                            : "Edit Resource"
                        : isLink
                          ? isSubmission
                              ? "Suggest a Link"
                              : "New Link"
                          : isSubmission
                            ? "Suggest a Reference"
                            : "New Reference"}
                </DialogTitle>
                <DialogContent
                    sx={{
                        display: "flex",
                        flexDirection: "column",
                        gap: 2,
                        pt: "8px !important",
                    }}
                >
                    {isSubmission && (
                        <p className="text-xs text-stone-500 bg-stone-50 rounded px-2 py-1.5">
                            Your suggestion will be reviewed by an editor before
                            it appears here.
                        </p>
                    )}

                    {linkEnds ? (
                        <LinkEndsCard
                            citing={linkEnds.citing}
                            cited={linkEnds.cited}
                            onSwap={
                                isEdit
                                    ? undefined
                                    : () =>
                                          setLinkEnds({
                                              citing: linkEnds.cited,
                                              cited: linkEnds.citing,
                                          })
                            }
                        />
                    ) : editedLink ? (
                        <LinkedPassageSummary passage={editedLink} />
                    ) : (
                        <>
                            <ToggleButtonGroup
                                exclusive
                                size="small"
                                fullWidth
                                value={direction}
                                onChange={(_e, v: ReferenceDirection | null) =>
                                    v && setDirection(v)
                                }
                                aria-label="Direction"
                            >
                                {(["referenced_by", "refers_to"] as const).map(
                                    (d) => (
                                        <ToggleButton
                                            key={d}
                                            value={d}
                                            sx={{
                                                textTransform: "none",
                                                "&.Mui-selected": {
                                                    color: DIRECTION_COLORS[d],
                                                    borderColor:
                                                        DIRECTION_COLORS[d],
                                                },
                                            }}
                                        >
                                            {DIRECTION_LABELS[d]}
                                        </ToggleButton>
                                    ),
                                )}
                            </ToggleButtonGroup>
                            <p className="-mt-1 text-xs text-stone-500">
                                {direction === "referenced_by"
                                    ? "Another work quotes, paraphrases or alludes to this passage."
                                    : "This passage quotes, paraphrases or alludes to another work."}
                            </p>
                            {!isEdit && isEditor && (
                                <ToggleButtonGroup
                                    exclusive
                                    size="small"
                                    fullWidth
                                    value={counterpart}
                                    onChange={(
                                        _e,
                                        v: "external" | "passage" | null,
                                    ) => v && setCounterpart(v)}
                                    aria-label="The other work"
                                >
                                    <ToggleButton
                                        value="external"
                                        sx={{ textTransform: "none" }}
                                    >
                                        Published source
                                    </ToggleButton>
                                    <ToggleButton
                                        value="passage"
                                        sx={{ textTransform: "none" }}
                                    >
                                        Passage on Scholia
                                    </ToggleButton>
                                </ToggleButtonGroup>
                            )}
                        </>
                    )}

                    {awaitingPassage ? (
                        <div className="rounded border border-stone-200 bg-stone-50 px-3 py-2.5 text-sm text-stone-600">
                            <p>
                                Pick the other passage in the reader: open it in
                                this pane or beside it, select it, and choose{" "}
                                <strong>Complete link</strong> in its resources
                                panel.
                            </p>
                            <Button
                                size="small"
                                variant="outlined"
                                sx={{ mt: 1.5 }}
                                disabled={!onStartLink}
                                onClick={() => onStartLink?.(direction)}
                            >
                                Link from this passage
                            </Button>
                        </div>
                    ) : (
                        <>
                            {/* Type */}
                            <div className="flex gap-2">
                                <FormControl size="small" sx={{ flex: 1 }}>
                                    <InputLabel>Type</InputLabel>
                                    <Select
                                        value={resourceType}
                                        onChange={(e) =>
                                            setResourceType(e.target.value)
                                        }
                                        label="Type"
                                    >
                                        {RESOURCE_TYPES.map((t) => (
                                            <MenuItem key={t} value={t}>
                                                {t.charAt(0).toUpperCase() +
                                                    t.slice(1)}
                                            </MenuItem>
                                        ))}
                                    </Select>
                                </FormControl>

                                {resourceType === "verbatim" && (
                                    <FormControl size="small" sx={{ flex: 1 }}>
                                        <InputLabel>Kind</InputLabel>
                                        <Select
                                            value={verbatimKind}
                                            onChange={(e) =>
                                                setVerbatimKind(e.target.value)
                                            }
                                            label="Kind"
                                        >
                                            {VERBATIM_KINDS.map((k) => (
                                                <MenuItem key={k} value={k}>
                                                    {k.charAt(0).toUpperCase() +
                                                        k.slice(1)}
                                                </MenuItem>
                                            ))}
                                        </Select>
                                    </FormControl>
                                )}
                            </div>

                            {!linkEnds && (
                                <div>
                                    <div className="flex gap-2">
                                        <TextField
                                            label="Sentence Start"
                                            value={sentenceStart}
                                            onChange={(e) =>
                                                setSentenceStart(e.target.value)
                                            }
                                            size="small"
                                            type="number"
                                            required
                                            sx={{ flex: 1 }}
                                        />
                                        <TextField
                                            label="Sentence End"
                                            value={sentenceEnd}
                                            onChange={(e) =>
                                                setSentenceEnd(e.target.value)
                                            }
                                            size="small"
                                            type="number"
                                            placeholder="Same as start"
                                            sx={{ flex: 1 }}
                                        />
                                        <FormControl
                                            size="small"
                                            sx={{ minWidth: 100 }}
                                        >
                                            <InputLabel>Kind</InputLabel>
                                            <Select
                                                value={sentenceKind}
                                                onChange={(e) =>
                                                    setSentenceKind(
                                                        e.target.value,
                                                    )
                                                }
                                                label="Kind"
                                            >
                                                <MenuItem value="body">
                                                    Body
                                                </MenuItem>
                                                <MenuItem value="footnote">
                                                    Footnote
                                                </MenuItem>
                                            </Select>
                                        </FormControl>
                                    </div>
                                    <p className="text-xs text-stone-400 mt-1">
                                        {sentenceEnd
                                            ? `Range: sentences ${sentenceStart}\u2013${sentenceEnd} (${sentenceKind})`
                                            : `Single sentence: ${sentenceStart} (${sentenceKind})`}
                                    </p>
                                </div>
                            )}

                            {/* Scope: what the resource claims to be about (ADR
                        0008). Display metadata only — never limits which
                        editions it appears on. */}
                            <FormControl size="small" fullWidth>
                                <InputLabel>Applies to</InputLabel>
                                <Select
                                    value={scope}
                                    onChange={(e) => setScope(e.target.value)}
                                    label="Applies to"
                                >
                                    {SCOPES.map((s) => (
                                        <MenuItem key={s.value} value={s.value}>
                                            {s.label}
                                        </MenuItem>
                                    ))}
                                </Select>
                            </FormControl>

                            {!isLink && (
                                <div className="border-t border-stone-200 pt-2">
                                    <div className="text-sm text-stone-600 mb-1.5 font-medium">
                                        Source
                                    </div>
                                    {sourceId ? (
                                        <div className="flex items-center justify-between px-2 py-1.5 bg-stone-50 rounded text-xs">
                                            <span className="text-stone-800">
                                                {sourceLabel}
                                            </span>
                                            <button
                                                type="button"
                                                onClick={() => {
                                                    setSourceId("");
                                                    setSourceLabel("");
                                                }}
                                                className="text-stone-400 hover:text-stone-600 ml-2"
                                            >
                                                &times;
                                            </button>
                                        </div>
                                    ) : (
                                        <div className="relative">
                                            <div className="flex gap-2">
                                                <TextField
                                                    label="Search source"
                                                    value={sourceSearch}
                                                    onChange={(e) =>
                                                        setSourceSearch(
                                                            e.target.value,
                                                        )
                                                    }
                                                    size="small"
                                                    fullWidth
                                                />
                                                <Button
                                                    size="small"
                                                    variant="outlined"
                                                    onClick={() =>
                                                        setSourceModalOpen(true)
                                                    }
                                                    sx={{
                                                        whiteSpace: "nowrap",
                                                    }}
                                                >
                                                    New
                                                </Button>
                                            </div>
                                            {Array.isArray(
                                                sourceResults?.data,
                                            ) &&
                                                sourceResults.data.length > 0 &&
                                                sourceSearch.length >= 3 && (
                                                    <ul className="absolute z-10 w-full border border-stone-200 rounded bg-white mt-0.5 max-h-32 overflow-y-auto shadow-sm">
                                                        {sourceResults.data.map(
                                                            (s) => (
                                                                <li key={s.id}>
                                                                    <button
                                                                        type="button"
                                                                        onClick={() => {
                                                                            setSourceId(
                                                                                s.id,
                                                                            );
                                                                            setSourceLabel(
                                                                                s.title,
                                                                            );
                                                                            setSourceSearch(
                                                                                "",
                                                                            );
                                                                        }}
                                                                        className="w-full text-left px-2 py-1 text-xs hover:bg-stone-50"
                                                                    >
                                                                        {
                                                                            s.title
                                                                        }
                                                                        {s.publication_year
                                                                            ? ` (${s.publication_year})`
                                                                            : ""}
                                                                        {s
                                                                            .persons
                                                                            .length >
                                                                        0
                                                                            ? ` \u2014 ${s.persons.map((p) => p.name).join(", ")}`
                                                                            : ""}
                                                                    </button>
                                                                </li>
                                                            ),
                                                        )}
                                                    </ul>
                                                )}
                                        </div>
                                    )}
                                </div>
                            )}

                            {!isLink && sourceId && (
                                <div>
                                    <FormControlLabel
                                        control={
                                            <Checkbox
                                                size="small"
                                                checked={useFreeformLocation}
                                                onChange={(e) =>
                                                    setUseFreeformLocation(
                                                        e.target.checked,
                                                    )
                                                }
                                            />
                                        }
                                        label="Freeform location"
                                        slotProps={{
                                            typography: {
                                                sx: { fontSize: 12 },
                                            },
                                        }}
                                    />
                                    {useFreeformLocation ? (
                                        <TextField
                                            label="Location"
                                            value={sourceLocationFreeform}
                                            onChange={(e) =>
                                                setSourceLocationFreeform(
                                                    e.target.value,
                                                )
                                            }
                                            size="small"
                                            fullWidth
                                            placeholder='e.g. "ch. 3", "lines 200-210"'
                                        />
                                    ) : (
                                        <div className="flex gap-2">
                                            <TextField
                                                label="Page Start"
                                                value={sourcePageStart}
                                                onChange={(e) =>
                                                    setSourcePageStart(
                                                        e.target.value,
                                                    )
                                                }
                                                size="small"
                                                type="number"
                                                sx={{ flex: 1 }}
                                            />
                                            <TextField
                                                label="Page End"
                                                value={sourcePageEnd}
                                                onChange={(e) =>
                                                    setSourcePageEnd(
                                                        e.target.value,
                                                    )
                                                }
                                                size="small"
                                                type="number"
                                                sx={{ flex: 1 }}
                                            />
                                        </div>
                                    )}
                                </div>
                            )}

                            {/* Content fields. For an allusion submission there is
                        neither a quoted body nor an editor note, so skip the
                        section entirely rather than render an empty divider. */}
                            {(resourceType !== "allusion" || !isSubmission) &&
                                !(isLink && isSubmission) && (
                                    <div className="border-t border-stone-200 pt-2">
                                        {resourceType === "verbatim" &&
                                            !isLink && (
                                                <>
                                                    <p className="text-xs text-stone-500 mb-1.5">
                                                        The quotation as it
                                                        appears in the source.{" "}
                                                        {isEdit
                                                            ? "It may differ from the reader's text (spelling, edition, or the cited fragment)."
                                                            : "Pre-filled from your selection — adjust it to match the source's exact wording (spelling, edition, or the cited fragment)."}
                                                    </p>
                                                    <TextField
                                                        label="Quoted Text"
                                                        value={quotedText}
                                                        onChange={(e) =>
                                                            setQuotedText(
                                                                e.target.value,
                                                            )
                                                        }
                                                        size="small"
                                                        multiline
                                                        rows={3}
                                                        fullWidth
                                                        sx={{ mb: 2 }}
                                                    />
                                                </>
                                            )}

                                        {resourceType === "paraphrase" &&
                                            !isLink && (
                                                <>
                                                    <p className="text-xs text-stone-500 mb-1.5">
                                                        How the source restates
                                                        this passage, in the
                                                        source's own words.
                                                    </p>
                                                    <TextField
                                                        label="Paraphrased Content"
                                                        value={quotedText}
                                                        onChange={(e) =>
                                                            setQuotedText(
                                                                e.target.value,
                                                            )
                                                        }
                                                        size="small"
                                                        multiline
                                                        rows={3}
                                                        fullWidth
                                                        sx={{ mb: 2 }}
                                                    />
                                                </>
                                            )}

                                        {/* Editor-facing annotation; not shown to submitters,
                            whose suggestion is judged from the proposed content. */}
                                        {!isSubmission && (
                                            <TextField
                                                label="Editor Note"
                                                value={editorNote}
                                                onChange={(e) =>
                                                    setEditorNote(
                                                        e.target.value,
                                                    )
                                                }
                                                size="small"
                                                multiline
                                                rows={2}
                                                fullWidth
                                            />
                                        )}
                                    </div>
                                )}

                            {!isSubmission && (
                                <div className="flex items-center gap-4">
                                    <FormControlLabel
                                        control={
                                            <Checkbox
                                                size="small"
                                                checked={isFeatured}
                                                onChange={(e) =>
                                                    setIsFeatured(
                                                        e.target.checked,
                                                    )
                                                }
                                            />
                                        }
                                        label="Featured"
                                        slotProps={{
                                            typography: {
                                                sx: { fontSize: 12 },
                                            },
                                        }}
                                    />
                                    <FormControl size="small" fullWidth>
                                        <InputLabel>Weight</InputLabel>
                                        <Select
                                            value={weight}
                                            onChange={(e) =>
                                                setWeight(
                                                    Number(e.target.value),
                                                )
                                            }
                                            label="Weight"
                                        >
                                            {WEIGHTS.map((w) => (
                                                <MenuItem
                                                    key={w.value}
                                                    value={w.value}
                                                >
                                                    {w.label}
                                                </MenuItem>
                                            ))}
                                        </Select>
                                    </FormControl>
                                </div>
                            )}

                            {isAdmin && (
                                <TextField
                                    label="Admin Notes"
                                    value={adminNotes}
                                    onChange={(e) =>
                                        setAdminNotes(e.target.value)
                                    }
                                    size="small"
                                    multiline
                                    rows={2}
                                    fullWidth
                                />
                            )}
                        </>
                    )}
                </DialogContent>
                <DialogActions>
                    <Button onClick={onClose} size="small">
                        Cancel
                    </Button>
                    <Button
                        onClick={handleSubmit}
                        variant="contained"
                        size="small"
                        disabled={
                            awaitingPassage ||
                            createMutation.isPending ||
                            updateMutation.isPending
                        }
                    >
                        {isEdit
                            ? "Update"
                            : isSubmission
                              ? "Submit for review"
                              : "Create"}
                    </Button>
                </DialogActions>
            </Dialog>

            <SourceFormModal
                open={sourceModalOpen}
                onClose={() => setSourceModalOpen(false)}
                onCreated={handleSourceCreated}
            />
        </>
    );
}

function LinkEndsCard({
    citing,
    cited,
    onSwap,
}: {
    citing: LinkEnd;
    cited: LinkEnd;
    onSwap?: () => void;
}) {
    return (
        <div className="flex flex-col gap-1.5">
            <LinkEndBox label="Citing passage" end={citing} />
            <div className="flex items-center gap-2 pl-3 text-xs text-stone-500">
                <span style={{ color: DIRECTION_COLORS.refers_to }}>
                    refers to
                </span>
                {onSwap && (
                    <button
                        type="button"
                        onClick={onSwap}
                        className="inline-flex cursor-pointer items-center gap-0.5 rounded-full border border-stone-200 bg-stone-50 px-2 py-0.5 text-stone-600 hover:bg-stone-100"
                    >
                        <SwapVertOutlined sx={{ fontSize: 14 }} />
                        Swap
                    </button>
                )}
            </div>
            <LinkEndBox label="Cited passage" end={cited} />
        </div>
    );
}

function LinkEndBox({ label, end }: { label: string; end: LinkEnd }) {
    return (
        <div className="rounded border border-stone-200 px-3 py-2">
            <div className="text-xs uppercase tracking-wide text-stone-400">
                {label}
            </div>
            <div className="text-sm text-stone-800">{linkEndLabel(end)}</div>
            <p className="mt-1 line-clamp-3 text-xs text-stone-500">
                {end.excerpt}
            </p>
        </div>
    );
}

function LinkedPassageSummary({ passage }: { passage: LinkedPassage }) {
    const last = passage.sentence_end_number ?? passage.sentence_start_number;
    const span =
        last === passage.sentence_start_number
            ? `${last}`
            : `${passage.sentence_start_number}–${last}`;
    return (
        <div className="rounded border border-stone-200 px-3 py-2">
            <div className="text-xs uppercase tracking-wide text-stone-400">
                Refers to
            </div>
            <div className="text-sm text-stone-800">
                {passage.book_title} · {passage.node_label} ·{" "}
                {passage.sentence_kind === "footnote" ? "fn. s." : "s."} {span}
            </div>
            <p className="mt-1 line-clamp-3 text-xs text-stone-500">
                {passage.excerpt}
            </p>
            <p className="mt-1 text-xs text-stone-400">
                To link a different passage, delete this link and make a new
                one.
            </p>
        </div>
    );
}
