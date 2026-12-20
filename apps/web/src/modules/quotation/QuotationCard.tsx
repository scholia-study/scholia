import { Paper, Skeleton } from "@mui/material";
import { useQuery } from "@tanstack/react-query";
import { Link } from "@tanstack/react-router";
import parse from "html-react-parser";
import { Fragment } from "react";
import type { SentenceData, SentenceKind } from "../../api/model";
import { batchSentences } from "../../api/sentences/sentences";
import { formatPassageCitation } from "./citation";
import { BOOK_PICTURE_CLASSES } from "./FigureEmbed";
import {
    applyEdits,
    decodeEdits,
    type QuotationEdit,
    type QuotationLayer,
} from "./quotationEdits";

/** A run of consecutive quoted sentences belonging to one drama speech.
 *  Outside drama every sentence carries a null `speech_id`, so the whole
 *  passage collapses into a single unlabelled run. */
interface SpeechRun {
    key: string;
    speakerHtml: string | null;
    html: string;
}

/** A layer's sentences in the shape the trimming overlay works on. */
/** Footnote markers are dropped: the card never shows the footnotes they
 *  point to. Trim offsets already ignore them, so saved edits still fit. */
export function layerSentences(
    sentences: SentenceData[],
    layer: QuotationLayer,
) {
    return sentences.flatMap((s) => {
        const raw = layer === "source" ? s.original_html : s.html;
        if (!raw) return [];
        const html = raw.replace(/<sup\b[^>]*>.*?<\/sup>/gs, "");
        return [{ sentence: s, passage: { id: s.id, html } }];
    });
}

/** A layer's sentence HTML with its trim edits applied. A wholly cut
 *  sentence comes back empty, and with it any speaker label of a speech
 *  cut entirely. */
export function trimmedLayer(
    sentences: SentenceData[],
    layer: QuotationLayer,
    edits: QuotationEdit[] | null,
) {
    const entries = layerSentences(sentences, layer);
    const layerEdits = edits?.filter((e) => e.layer === layer) ?? [];
    const { htmls, failed } = edits
        ? applyEdits(
              entries.map((e) => e.passage),
              layerEdits,
          )
        : { htmls: entries.map((e) => e.passage.html), failed: true };
    return {
        sentences: entries.map((e, i) => ({
            sentence: e.sentence,
            html: htmls[i],
        })),
        failed,
    };
}

function speechRuns(
    sentences: { sentence: SentenceData; html: string }[],
    layer: QuotationLayer,
): SpeechRun[] {
    const runs: SpeechRun[] = [];
    let lastSpeechId: string | null = null;
    for (const { sentence: s, html } of sentences) {
        if (!html) continue;
        const speechId = s.speech_id ?? null;
        const previous = runs.at(-1);
        if (previous && speechId === lastSpeechId) {
            previous.html += ` ${html}`;
            continue;
        }
        lastSpeechId = speechId;
        runs.push({
            key: speechId ?? `run-${runs.length}`,
            speakerHtml:
                (layer === "source"
                    ? (s.speaker_original_html ?? s.speaker_html)
                    : s.speaker_html) ?? null,
            html,
        });
    }
    return runs;
}

/** The quoted passage for one layer: a figure's verbatim markup, or the
 *  speech runs with the curated speaker line heading each one — so a range
 *  crossing several speeches reads as a play excerpt, not run-on prose. */
function PassageBody({
    figureHtml,
    runs,
}: {
    figureHtml?: string | null;
    runs: SpeechRun[];
}) {
    if (figureHtml) return <>{parse(figureHtml)}</>;
    return (
        <>
            {runs.map((run, i) =>
                run.speakerHtml ? (
                    <div key={run.key} className={i > 0 ? "mt-3" : ""}>
                        <p className="mb-0.5 font-bold uppercase tracking-wide text-stone-500 leading-snug [&_i]:font-normal [&_i]:normal-case">
                            {parse(run.speakerHtml)}
                        </p>
                        {parse(run.html)}
                    </div>
                ) : (
                    <Fragment key={run.key}>{parse(run.html)}</Fragment>
                ),
            )}
        </>
    );
}

// Quotation text renders in the serif reading face regardless of the
// surrounding article typography. Polytonic Greek has no coverage in
// Libre Baskerville, so it needs Gentium Plus ahead of it — the inline
// style would otherwise beat the global `[lang="grc"]` rule.
const fontFor = (lang: string) =>
    lang === "grc"
        ? "'Gentium Plus', 'Libre Baskerville', serif"
        : "'Libre Baskerville', serif";

export interface QuotationCardProps {
    book: string;
    node: string;
    start: number;
    end?: number;
    /** Sentence-UUID addressing for anchors without a sentence number
     *  (figure captions, headings); wins over start/end. */
    sid?: string;
    sidEnd?: string;
    kind: SentenceKind;
    mode: "source" | "translation" | "source+translation";
    layout:
        | "stacked"
        | "side-by-side-source-left"
        | "side-by-side-source-right";
    /** The directive's encoded trim edits (`edits` attribute). */
    edits?: string;
    /** Tell the author when the edits no longer match the text. */
    showTrimWarning?: boolean;
}

export type QuotationPassageRef = Pick<
    QuotationCardProps,
    "book" | "node" | "start" | "end" | "sid" | "sidEnd" | "kind"
>;

export function quotationPassageQueryKey({
    book,
    node,
    start,
    end,
    sid,
    sidEnd,
    kind,
}: QuotationPassageRef) {
    return ["quotation-card", book, node, start, end, sid, sidEnd, kind];
}

/** The embed's sentences; shared by the card and the trim dialog. */
export function useQuotationPassage(ref: QuotationPassageRef) {
    const { book, node, start, end, sid, sidEnd, kind } = ref;
    return useQuery({
        queryKey: quotationPassageQueryKey(ref),
        queryFn: () =>
            batchSentences({
                items: [
                    sid
                        ? {
                              book_slug: book,
                              node_slug: node,
                              start_id: sid,
                              end_id: sidEnd,
                              kind,
                          }
                        : {
                              book_slug: book,
                              node_slug: node,
                              start_number: start,
                              end_number: end,
                              kind,
                          },
                ],
            }),
        staleTime: 5 * 60 * 1000,
    });
}

/** Reader deep-link key and display label of a passage. Figures use
 *  `fig{N}`, sid-addressed anchors fall back to the sentence UUID (the
 *  reader matches ids too), and numbered ranges use `start[-end]`. */
export function passageKeyAndLabel({
    sid,
    start,
    end,
    kind,
    figureNumber,
    isFigure,
}: {
    sid?: string;
    start: number;
    end?: number;
    kind: SentenceKind;
    figureNumber?: number | null;
    isFigure: boolean;
}) {
    const prefix = kind === "footnote" ? "fn. s." : "s.";
    const isRange = !!end && end !== start;
    if (sid) {
        return figureNumber != null
            ? {
                  sentenceKey: `fig${figureNumber}`,
                  sentenceLabel: `fig. ${figureNumber}`,
              }
            : {
                  sentenceKey: sid,
                  sentenceLabel: isFigure ? "figure" : "heading",
              };
    }
    return isRange
        ? {
              sentenceKey: `${start}-${end}`,
              sentenceLabel: `${prefix} ${start}\u2013${end}`,
          }
        : { sentenceKey: String(start), sentenceLabel: `${prefix} ${start}` };
}

export function QuotationCard({
    book,
    node,
    start,
    end,
    sid,
    sidEnd,
    kind,
    mode,
    layout,
    edits,
    showTrimWarning = false,
}: QuotationCardProps) {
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
            <Paper
                variant="outlined"
                sx={{
                    p: 2,
                    my: 2,
                    borderLeft: "3px solid var(--color-stone-300)",
                }}
            >
                <Skeleton variant="text" width="40%" height={16} />
                <Skeleton
                    variant="text"
                    width="100%"
                    height={20}
                    sx={{ mt: 1 }}
                />
                <Skeleton variant="text" width="80%" height={20} />
            </Paper>
        );
    }

    if (!item || (item.sentences.length === 0 && !item.figure_html)) {
        return (
            <Paper
                variant="outlined"
                sx={{ p: 2, my: 2, borderLeft: "3px solid rgb(239 68 68)" }}
            >
                <p className="text-sm text-red-400 italic">
                    Quotation not found
                </p>
            </Paper>
        );
    }

    // Determine which content to show based on mode
    const showTranslation =
        mode === "translation" || mode === "source+translation";
    const showSource = mode === "source" || mode === "source+translation";

    // Build sentence HTML blocks. A figure quotation renders the block's
    // verbatim <figure> markup (caption included) instead of its anchor
    // sentence — the same markup the reader shows. `not-prose` keeps the
    // article's typography from re-adding list bullets, and the figcaption
    // is pinned bottom-right and muted exactly like the reader's figure box.
    const figureClasses = item.figure_html
        ? ` ${BOOK_PICTURE_CLASSES} not-prose whitespace-normal [&_figure]:relative [&_figure]:pb-8 [&_figcaption]:absolute [&_figcaption]:right-2 [&_figcaption]:bottom-0 [&_figcaption]:text-right [&_figcaption]:text-sm [&_figcaption]:text-stone-400 [&_ul]:list-none [&_ul]:m-0 [&_ul]:p-0 [&_li]:m-0 [&_li]:p-0`
        : "";
    const decodedEdits = decodeEdits(edits);
    const translation = trimmedLayer(
        item.sentences,
        "translation",
        decodedEdits,
    );
    const source = trimmedLayer(item.sentences, "source", decodedEdits);
    const translationRuns = speechRuns(translation.sentences, "translation");
    const sourceRuns = speechRuns(source.sentences, "source");
    const trimFailed =
        !!edits &&
        !item.figure_html &&
        ((showTranslation && translation.failed) ||
            (showSource && source.failed));
    const hasSource =
        item.figure_original_html != null || sourceRuns.length > 0;

    const { sentenceKey, sentenceLabel } = passageKeyAndLabel({
        sid,
        start,
        end,
        kind,
        figureNumber: item.figure_number,
        isFigure: !!item.figure_html,
    });

    // Passage locator (after the book title): the book's declared citation
    // systems drive it (e.g. "Romans 13:2", "Paradise Lost \u00b7 Book I \u00b7 42"),
    // falling back to "Node \u00b7 s. N" for books with no default system.
    const passageLocation = formatPassageCitation({
        citation: item.citation,
        parentNodeLabel: item.parent_node_label,
        nodeLabel: item.node_label,
        sentenceLabel,
    });

    const srcBook = item.source ?? {
        book_slug: book,
        book_title: item.book_title,
        node_slug: node,
        node_label: item.node_label,
        language: item.language,
    };
    const sourceAttribution = showSource && (
        <div className="flex justify-end mt-1">
            <Link
                to="/books/$bookSlug/$nodeSlug"
                params={{
                    bookSlug: srcBook.book_slug,
                    nodeSlug: srcBook.node_slug,
                }}
                search={{ s: sentenceKey }}
                target="_blank"
                lang={srcBook.language}
                className="!text-xs !text-stone-400 !no-underline hover:!underline !transition-colors"
            >
                {srcBook.book_title} &middot; {srcBook.node_label} &middot;{" "}
                {sentenceLabel}
            </Link>
        </div>
    );

    const translationAttribution = showTranslation && (
        <div className="flex justify-end mt-1">
            <Link
                to="/books/$bookSlug/$nodeSlug"
                params={{ bookSlug: book, nodeSlug: node }}
                search={{ s: sentenceKey }}
                target="_blank"
                lang={item.language}
                className="!text-xs !text-stone-400 !no-underline hover:!underline !transition-colors"
            >
                {item.book_title} &middot; {passageLocation}
            </Link>
        </div>
    );

    return (
        <Paper
            variant="outlined"
            sx={{
                p: 2,
                my: 2,
                borderLeft: "3px solid var(--color-stone-400)",
            }}
        >
            {showTrimWarning && trimFailed && (
                <p className="mb-2 text-xs text-amber-700">
                    Trimming no longer matches the text, so the full passage is
                    shown. Open Trim to fix it.
                </p>
            )}
            {mode === "source+translation" &&
            layout !== "stacked" &&
            hasSource ? (
                <div
                    className="grid grid-cols-2 gap-4"
                    style={{
                        direction:
                            layout === "side-by-side-source-right"
                                ? "rtl"
                                : "ltr",
                    }}
                >
                    <div className="flex flex-col" style={{ direction: "ltr" }}>
                        <div
                            lang={srcBook.language}
                            className={`text-sm leading-relaxed text-stone-600${figureClasses}`}
                            style={{
                                fontFamily: fontFor(srcBook.language),
                            }}
                        >
                            <PassageBody
                                figureHtml={item.figure_original_html}
                                runs={sourceRuns}
                            />
                        </div>
                        <div className="mt-auto">{sourceAttribution}</div>
                    </div>
                    <div className="flex flex-col" style={{ direction: "ltr" }}>
                        <div
                            lang={item.language}
                            className={`text-sm leading-relaxed text-stone-700${figureClasses}`}
                            style={{
                                fontFamily: fontFor(item.language),
                            }}
                        >
                            <PassageBody
                                figureHtml={item.figure_html}
                                runs={translationRuns}
                            />
                        </div>
                        <div className="mt-auto">{translationAttribution}</div>
                    </div>
                </div>
            ) : (
                <div>
                    {showSource && hasSource && (
                        <>
                            <div
                                lang={srcBook.language}
                                className={`text-sm leading-relaxed ${
                                    mode === "source+translation"
                                        ? "text-stone-600"
                                        : "text-stone-700"
                                }${figureClasses}`}
                                style={{
                                    fontFamily: fontFor(srcBook.language),
                                }}
                            >
                                <PassageBody
                                    figureHtml={item.figure_original_html}
                                    runs={sourceRuns}
                                />
                            </div>
                            {sourceAttribution}
                        </>
                    )}
                    {showTranslation &&
                        mode === "source+translation" &&
                        hasSource && <hr className="my-2 border-stone-200" />}
                    {showTranslation && (
                        <>
                            <div
                                lang={item.language}
                                className={`text-sm leading-relaxed text-stone-700${figureClasses}`}
                                style={{
                                    fontFamily: fontFor(item.language),
                                }}
                            >
                                <PassageBody
                                    figureHtml={item.figure_html}
                                    runs={translationRuns}
                                />
                            </div>
                            {translationAttribution}
                        </>
                    )}
                </div>
            )}
        </Paper>
    );
}

/** Card props from a rendered embed's `data-quotation-*` attributes. */
export function quotationCardPropsFromAttribs(
    attrs: Record<string, string | undefined>,
): QuotationCardProps {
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
            (attrs["data-quotation-mode"] as QuotationCardProps["mode"]) ??
            "translation",
        layout:
            (attrs["data-quotation-layout"] as QuotationCardProps["layout"]) ??
            "stacked",
        edits: attrs["data-quotation-edits"],
    };
}

/**
 * Boundary guard for kind strings parsed out of article HTML/markdown
 * attributes — anything unknown renders as a body anchor.
 */
export function asSentenceKind(value: string | null | undefined): SentenceKind {
    return value === "footnote" || value === "figure" ? value : "body";
}
