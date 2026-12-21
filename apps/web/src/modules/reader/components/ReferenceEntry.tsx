import ExpandLessOutlined from "@mui/icons-material/ExpandLessOutlined";
import ExpandMoreOutlined from "@mui/icons-material/ExpandMoreOutlined";
import OpenInNewOutlined from "@mui/icons-material/OpenInNewOutlined";
import StarOutlined from "@mui/icons-material/StarOutlined";
import ThumbUp from "@mui/icons-material/ThumbUp";
import ThumbUpOutlined from "@mui/icons-material/ThumbUpOutlined";
import VerticalSplitOutlined from "@mui/icons-material/VerticalSplitOutlined";
import { Link } from "@tanstack/react-router";
import { useState } from "react";
import type {
    LinkedPassage,
    ReferenceDirection,
    ResourceResponse,
} from "../../../api/model";
import { KIND_LABELS, kindAccent } from "../references";
import {
    KindChip,
    LanguageChip,
    OtherEditionChip,
    PendingChip,
} from "./ReferenceChips";

/** Where a linked passage opens: its node, with the range selected when it
 *  is in the body (footnote selections hang off a body sentence). */
export interface PassageFocus {
    bookSlug: string;
    nodeSlug: string;
    sentenceKey: string | undefined;
    /** The view to open there: the reverse direction, so the reader lands
     *  on the reference they came from. */
    resourceView: ReferenceDirection;
}

interface ReferenceEntryProps {
    resource: ResourceResponse;
    isEditor: boolean;
    /** Language of the book being read, for the cross-language badge. */
    bookLanguage?: string;
    onEdit: (resource: ResourceResponse) => void;
    onDelete: (resource: ResourceResponse) => void;
    /** Opens a linked passage in a new reader pane; absent when no pane can
     *  be added. */
    onOpenBeside?: (focus: PassageFocus) => void;
    /** Marks the reference helpful or withdraws that; absent for readers
     *  who are not signed in. */
    onToggleUpvote?: (resource: ResourceResponse) => void;
    upvotePending?: boolean;
}

const ACTION_BUTTON =
    "inline-flex cursor-pointer items-center gap-1 rounded-full border border-stone-200 bg-stone-50 px-2.5 py-1 text-xs text-stone-600 transition-colors hover:bg-stone-100";

function scopeLabel(scope: string, isProjected: boolean): string | null {
    if (scope === "language") {
        return isProjected
            ? "about its language's translation layer"
            : "about this translation layer";
    }
    if (scope === "edition") {
        return isProjected
            ? "specific to its edition's text"
            : "specific to this edition's text";
    }
    return null;
}

function rangeLabel(start: number, end: number | null | undefined): string {
    return end != null && end !== start ? `${start}–${end}` : `${start}`;
}

function passageLabel(passage: LinkedPassage): string {
    const prefix = passage.sentence_kind === "footnote" ? "fn. s." : "s.";
    return `${passage.node_label} · ${prefix} ${rangeLabel(
        passage.sentence_start_number,
        passage.sentence_end_number,
    )}`;
}

function passageFocus(
    passage: LinkedPassage,
    direction: ReferenceDirection,
): PassageFocus {
    const start = passage.sentence_start_number;
    const end = passage.sentence_end_number;
    return {
        bookSlug: passage.book_slug,
        nodeSlug: passage.node_slug,
        sentenceKey:
            passage.sentence_kind !== "body"
                ? undefined
                : end != null && end !== start
                  ? `${start}-${end}`
                  : String(start),
        resourceView: direction === "refers_to" ? "referenced_by" : "refers_to",
    };
}

export function ReferenceEntry({
    resource,
    isEditor,
    bookLanguage,
    onEdit,
    onDelete,
    onOpenBeside,
    onToggleUpvote,
    upvotePending = false,
}: ReferenceEntryProps) {
    const [expanded, setExpanded] = useState(false);
    const source = resource.source;
    const passage = resource.linked_passage;

    // Projected entries live on a sibling edition of this work. Language
    // difference is the prominent signal; same-language projection gets a
    // subtle edition note (ADR 0008).
    const crossLanguage =
        resource.is_projected &&
        !!resource.origin_language &&
        resource.origin_language !== bookLanguage;

    const firstAuthor = source?.persons?.find((p) => p.role === "author");
    const authorName = firstAuthor?.name ?? source?.persons?.[0]?.name;
    const year = source?.publication_year;
    const citation = [authorName, year ? `(${year})` : null]
        .filter(Boolean)
        .join(" ");

    const pageRef = resource.source_page_start
        ? resource.source_page_end &&
          resource.source_page_end !== resource.source_page_start
            ? `pp. ${resource.source_page_start}–${resource.source_page_end}`
            : `p. ${resource.source_page_start}`
        : (resource.source_location_freeform ?? null);

    const title = passage ? passage.book_title : citation || "Unknown source";
    const subtitle = passage
        ? [authorName, passageLabel(passage)].filter(Boolean).join(" \u00b7 ")
        : [source?.title, pageRef].filter(Boolean).join(", ");

    // A link read from its cited end is stored on the citing passage, so it
    // is edited from there; archiving works from either end.
    const editableHere =
        !resource.is_projected &&
        !(passage && resource.direction === "referenced_by");

    const focus = passage && passageFocus(passage, resource.direction);

    return (
        <div
            className="relative rounded border border-l-[5px] border-stone-200 text-sm"
            style={kindAccent(resource.resource_type)}
        >
            <button
                type="button"
                onClick={() => setExpanded(!expanded)}
                className="flex w-full items-center gap-2 px-3 py-2 text-left transition-colors hover:bg-stone-50"
            >
                <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-1.5">
                        {resource.is_featured && (
                            <StarOutlined
                                sx={{ fontSize: 14, color: "rgb(202 138 4)" }}
                            />
                        )}
                        <span className="sr-only">
                            {KIND_LABELS[resource.resource_type]}:
                        </span>
                        <span
                            className="truncate text-stone-800"
                            lang={passage?.language}
                        >
                            {title}
                        </span>
                        {resource.review_status === "pending" && (
                            <PendingChip />
                        )}
                        {crossLanguage && resource.origin_language && (
                            <LanguageChip
                                language={resource.origin_language}
                                title={`From the ${resource.origin_book_slug} edition`}
                            />
                        )}
                        {resource.is_projected && !crossLanguage && (
                            <OtherEditionChip
                                title={`From the ${resource.origin_book_slug} edition`}
                            />
                        )}
                    </div>
                    <div
                        className="mt-0.5 truncate text-xs text-stone-400"
                        lang={passage?.language}
                    >
                        {subtitle}
                    </div>
                </div>
                {expanded ? (
                    <ExpandLessOutlined
                        fontSize="small"
                        className="shrink-0 text-stone-400"
                    />
                ) : (
                    <ExpandMoreOutlined
                        fontSize="small"
                        className="shrink-0 text-stone-400"
                    />
                )}
            </button>

            {expanded && (
                <div className="space-y-2 border-t border-stone-100 px-3 pt-2 pb-3">
                    <KindChip kind={resource.resource_type} />
                    {(resource.is_projected || resource.scope !== "work") && (
                        <p className="rounded bg-stone-50 px-2 py-1 text-xs text-stone-500">
                            {resource.is_projected && (
                                <>
                                    From the{" "}
                                    <span className="uppercase">
                                        {resource.origin_language}
                                    </span>{" "}
                                    edition{" "}
                                    <span className="text-stone-400">
                                        ({resource.origin_book_slug})
                                    </span>
                                    {resource.scope !== "work" ? " — " : ""}
                                </>
                            )}
                            {resource.scope !== "work" &&
                                (scopeLabel(
                                    resource.scope,
                                    resource.is_projected,
                                ) ??
                                    resource.scope)}
                        </p>
                    )}

                    {passage && focus && (
                        <Field label="Passage">
                            <blockquote
                                className="border-l-2 border-stone-300 pl-2 text-xs text-stone-700"
                                lang={passage.language}
                            >
                                {passage.excerpt}
                            </blockquote>
                            <div className="mt-2 flex flex-wrap gap-1.5">
                                <Link
                                    to="/books/$bookSlug/$nodeSlug"
                                    params={{
                                        bookSlug: focus.bookSlug,
                                        nodeSlug: focus.nodeSlug,
                                    }}
                                    search={{
                                        s: focus.sentenceKey,
                                        r: "1",
                                        rv: focus.resourceView,
                                    }}
                                    target="_blank"
                                    rel="noopener"
                                    className={`${ACTION_BUTTON} !text-stone-600 !no-underline`}
                                >
                                    <OpenInNewOutlined sx={{ fontSize: 14 }} />
                                    Open in new tab
                                </Link>
                                {onOpenBeside && (
                                    <button
                                        type="button"
                                        onClick={() => onOpenBeside(focus)}
                                        className={ACTION_BUTTON}
                                    >
                                        <VerticalSplitOutlined
                                            sx={{ fontSize: 14 }}
                                        />
                                        Open beside
                                    </button>
                                )}
                            </div>
                        </Field>
                    )}

                    {resource.quoted_text && (
                        <Field
                            label={
                                resource.verbatim_kind === "fragmentary"
                                    ? "Fragment"
                                    : "Quote"
                            }
                        >
                            <blockquote className="border-l-2 border-stone-300 pl-2 text-xs italic text-stone-700">
                                {resource.quoted_text}
                            </blockquote>
                        </Field>
                    )}

                    {resource.editor_note && (
                        <Field label="Editor Note">
                            <p className="text-xs text-stone-700">
                                {resource.editor_note}
                            </p>
                        </Field>
                    )}

                    {source && !passage && (
                        <>
                            <Field label="Source">
                                <p className="text-xs font-medium text-stone-800">
                                    {source.title}
                                </p>
                                {source.parent && (
                                    <p className="mt-0.5 text-xs text-stone-500">
                                        in{" "}
                                        <span className="italic">
                                            {source.parent.title}
                                        </span>
                                    </p>
                                )}
                            </Field>

                            {source.persons.length > 0 && (
                                <Field label="Contributors">
                                    <ul className="space-y-0.5 text-xs text-stone-700">
                                        {source.persons.map((p) => (
                                            <li
                                                key={`${p.person_id}-${p.role}`}
                                            >
                                                {p.name}
                                                <span className="ml-1 text-stone-400">
                                                    ({p.role})
                                                </span>
                                            </li>
                                        ))}
                                    </ul>
                                </Field>
                            )}

                            {source.publisher && (
                                <Field label="Publisher">
                                    <p className="text-xs text-stone-700">
                                        {source.publisher}
                                        {source.publication_year
                                            ? `, ${source.publication_year}`
                                            : ""}
                                    </p>
                                </Field>
                            )}

                            {source.doi && (
                                <Field label="DOI">
                                    <a
                                        href={`https://doi.org/${source.doi}`}
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        className="text-xs text-blue-600 hover:underline"
                                    >
                                        {source.doi}
                                    </a>
                                </Field>
                            )}

                            {source.url && (
                                <Field label="URL">
                                    <a
                                        href={source.url}
                                        target="_blank"
                                        rel="noopener noreferrer"
                                        className="block truncate text-xs text-blue-600 hover:underline"
                                    >
                                        {source.url}
                                    </a>
                                </Field>
                            )}
                        </>
                    )}

                    {pageRef && !passage && (
                        <Field label="Location in source">
                            <p className="text-xs text-stone-700">{pageRef}</p>
                        </Field>
                    )}

                    <Field label="Sentences">
                        <p className="text-xs text-stone-700">
                            {resource.is_projected &&
                            resource.projected_sentence_start_number != null ? (
                                <>
                                    {rangeLabel(
                                        resource.projected_sentence_start_number,
                                        resource.projected_sentence_end_number,
                                    )}{" "}
                                    ({resource.sentence_kind})
                                    <span className="text-stone-400">
                                        {" · anchored at "}
                                        {rangeLabel(
                                            resource.anchor_sentence_start_number,
                                            resource.anchor_sentence_end_number,
                                        )}{" "}
                                        in the origin edition
                                    </span>
                                </>
                            ) : (
                                <>
                                    {rangeLabel(
                                        resource.anchor_sentence_start_number,
                                        resource.anchor_sentence_end_number,
                                    )}{" "}
                                    ({resource.sentence_kind})
                                </>
                            )}
                        </p>
                    </Field>

                    {onToggleUpvote &&
                        resource.review_status === "approved" && (
                            <button
                                type="button"
                                aria-pressed={resource.viewer_upvoted}
                                aria-label="Helpful"
                                disabled={upvotePending}
                                onClick={() => onToggleUpvote(resource)}
                                title="Helpful references are listed higher"
                                className="cursor-pointer text-stone-400 transition-colors hover:text-stone-600 disabled:cursor-default disabled:opacity-60"
                            >
                                {resource.viewer_upvoted ? (
                                    <ThumbUp
                                        sx={{ fontSize: 16 }}
                                        className="text-stone-600"
                                    />
                                ) : (
                                    <ThumbUpOutlined sx={{ fontSize: 16 }} />
                                )}
                            </button>
                        )}

                    {isEditor && !resource.is_projected && (
                        <div className="flex gap-2 pt-1">
                            {editableHere && (
                                <button
                                    type="button"
                                    onClick={() => onEdit(resource)}
                                    className="text-xs text-stone-500 transition-colors hover:text-stone-700"
                                >
                                    Edit
                                </button>
                            )}
                            <button
                                type="button"
                                onClick={() => onDelete(resource)}
                                className="text-xs text-red-400 transition-colors hover:text-red-600"
                            >
                                Delete
                            </button>
                        </div>
                    )}
                </div>
            )}
        </div>
    );
}

function Field({
    label,
    children,
}: {
    label: string;
    children: React.ReactNode;
}) {
    return (
        <div>
            <dt className="mb-0.5 text-xs text-stone-400">{label}</dt>
            <dd>{children}</dd>
        </div>
    );
}
