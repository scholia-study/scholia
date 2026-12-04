import { Skeleton, Tooltip } from "@mui/material";
import { useQueryClient } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import parse from "html-react-parser";
import { useCallback } from "react";
import type { BatchSentenceResponseItem } from "../../api/model";
import type { batchSentences } from "../../api/sentences/sentences";
import { formatInlineLocator, formatPassageCitation } from "./citation";
import {
    asSentenceKind,
    layerSentences,
    passageKeyAndLabel,
    type QuotationCardProps,
    quotationPassageQueryKey,
    trimmedLayer,
    useQuotationPassage,
} from "./QuotationCard";
import {
    decodeEdits,
    OMISSION_MARKER,
    type QuotationLayer,
} from "./quotationEdits";

export type InlineQuotationProps = Omit<QuotationCardProps, "layout">;

const LEADING_OMISSION = new RegExp(
    `^((?:<[^>]+>)*)${OMISSION_MARKER.replace(/[[\].]/g, "\\$&")}\\s*`,
);
/** The punctuation mark ending the quote, before any closing tags;
 *  an entity's `;` (`&amp;`) is not one. */
const TRAILING_PUNCTUATION = /(?<!&#?\w+)[.,;:]((?:\s|<\/[^>]+>)*)$/;

/** Chicago punctuation for a run-in quotation: no omission marker opens it,
 *  and when a parenthetical citation follows, the quote's closing period,
 *  comma, semicolon or colon gives way to the author's own punctuation
 *  after the citation. `?` and `!` belong to the quote and stay. */
export function runInQuotationHtml(html: string, cited: boolean): string {
    const opened = html.replace(LEADING_OMISSION, "$1");
    return cited ? opened.replace(TRAILING_PUNCTUATION, "$1") : opened;
}

/** The quoted layer's trimmed sentence HTML, joined by a space and
 *  punctuated as a run-in quotation, with its parenthetical citation;
 *  null when there is nothing to quote inline. Source mode falls back to
 *  the translation for a passage without a source layer. */
function inlineQuotationBody(
    item: BatchSentenceResponseItem | undefined,
    mode: InlineQuotationProps["mode"],
    edits: string | undefined,
) {
    if (!item || item.figure_html) return null;
    const layer: QuotationLayer =
        mode === "source" && layerSentences(item.sentences, "source").length > 0
            ? "source"
            : "translation";
    const trimmed = trimmedLayer(item.sentences, layer, decodeEdits(edits));
    const html = trimmed.sentences
        .map((s) => s.html)
        .filter(Boolean)
        .join(" ");
    if (!html) return null;
    const citation = [
        layer === "source" ? item.source_author_date : item.author_date,
        formatInlineLocator({
            citation: item.citation,
            parentNodeLabel: item.parent_node_label,
            nodeLabel: item.node_label,
        }),
    ]
        .filter(Boolean)
        .join(", ");
    return {
        layer,
        html: runInQuotationHtml(html, !!citation),
        citation,
        trimFailed: !!edits && trimmed.failed,
    };
}

/** Resolves an inline quotation to its quoted HTML (typographic quotes
 *  included) from passages already fetched for display; undefined until
 *  the passage has loaded. */
export function useInlineQuotationResolver() {
    const queryClient = useQueryClient();
    return useCallback(
        (props: InlineQuotationProps) => {
            const data = queryClient.getQueryData<
                Awaited<ReturnType<typeof batchSentences>>
            >(quotationPassageQueryKey(props));
            const body = inlineQuotationBody(
                data?.data?.items?.[0],
                props.mode,
                props.edits,
            );
            return body ? `\u201c${body.html}\u201d` : undefined;
        },
        [queryClient],
    );
}

export function InlineQuotation({
    book,
    node,
    start,
    end,
    sid,
    sidEnd,
    kind,
    mode,
    edits,
    showTrimWarning = false,
}: InlineQuotationProps) {
    const { data, isPending } = useQuotationPassage({
        book,
        node,
        start,
        end,
        sid,
        sidEnd,
        kind,
    });
    const item = data?.data?.items?.[0];

    if (isPending) {
        return (
            <Skeleton
                component="span"
                variant="text"
                width="8em"
                sx={{ display: "inline-block", verticalAlign: "baseline" }}
            />
        );
    }

    const body = inlineQuotationBody(item, mode, edits);
    if (!item || !body) {
        return (
            <span className="text-red-400 italic">[quotation not found]</span>
        );
    }
    const { layer, html, citation, trimFailed } = body;

    const srcBook =
        layer === "source" && item.source
            ? item.source
            : {
                  book_slug: book,
                  book_title: item.book_title,
                  node_slug: node,
                  node_label: item.node_label,
                  language: item.language,
              };
    const { sentenceKey, sentenceLabel } = passageKeyAndLabel({
        sid,
        start,
        end,
        kind,
        figureNumber: item.figure_number,
        isFigure: false,
    });
    const passageLocation = formatPassageCitation({
        citation: item.citation,
        parentNodeLabel: item.parent_node_label,
        nodeLabel: item.node_label,
        sentenceLabel,
    });

    return (
        <>
            <Tooltip
                title={`${srcBook.book_title} · ${passageLocation}`}
                describeChild
            >
                <Link
                    to="/books/$bookSlug/$nodeSlug"
                    params={{
                        bookSlug: srcBook.book_slug,
                        nodeSlug: srcBook.node_slug,
                    }}
                    search={{ s: sentenceKey }}
                    target="_blank"
                    lang={srcBook.language}
                    className="!text-inherit !no-underline hover:!underline"
                >
                    {"“"}
                    {parse(html)}
                    {"”"}
                </Link>
            </Tooltip>
            {citation && ` (${citation})`}
            {showTrimWarning && trimFailed && (
                <span className="text-xs text-amber-700">
                    {" "}
                    [trim no longer matches]
                </span>
            )}
        </>
    );
}

/** Inline-quotation props from a rendered embed's `data-quotation-*`
 *  attributes. */
export function inlineQuotationPropsFromAttribs(
    attrs: Record<string, string | undefined>,
): InlineQuotationProps {
    return {
        book: attrs["data-quotation-book"] ?? "",
        node: attrs["data-quotation-node"] ?? "",
        sid: attrs["data-quotation-sid"],
        sidEnd: attrs["data-quotation-sid_end"],
        start: Number(attrs["data-quotation-start"]) || 0,
        end: attrs["data-quotation-end"]
            ? Number(attrs["data-quotation-end"])
            : undefined,
        kind: asSentenceKind(attrs["data-quotation-kind"]),
        mode:
            attrs["data-quotation-mode"] === "source"
                ? "source"
                : "translation",
        edits: attrs["data-quotation-edits"],
    };
}
