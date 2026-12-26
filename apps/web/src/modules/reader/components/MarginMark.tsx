import type { DOMNode } from "html-react-parser";
import { type ReactElement, type ReactNode, useRef } from "react";
import type { PageMarkerResponse, SentenceResponse } from "../../../api/model";
import { useMarginRow } from "../marginRows";
import { markerCitation } from "../markerCitation";
import {
    type MarginSide,
    type MarkersBySide,
    markerWord,
    type Word,
} from "../markerPlacement";
import { bodyText } from "../markText";

/**
 * Page and line numbers beside the line of the word they are rendered at. The
 * outer box keeps the size of the text around it, so that the small numbers
 * share its baseline.
 */
function MarginMark({
    markers,
    side,
}: {
    markers: PageMarkerResponse[];
    side: MarginSide;
}) {
    const ref = useRef<HTMLSpanElement>(null);
    useMarginRow(ref);
    return (
        <span
            ref={ref}
            data-margin-mark={side}
            className={`absolute whitespace-nowrap select-none font-normal not-italic normal-case tracking-normal [text-indent:0] ${
                side === "left" ? "right-full mr-2" : "left-full ml-2"
            }`}
        >
            {markers.map((pm) => (
                <span
                    key={`${pm.system_slug}-${pm.ref_value}`}
                    className="text-[10px] text-stone-400 mr-1 last:mr-0"
                    title={markerCitation(pm)}
                >
                    {(pm.margin_prefix ?? "") + pm.ref_value}
                </span>
            ))}
        </span>
    );
}

interface PlacedMarkers {
    word: Word;
    markers: MarkersBySide;
}

function placeMarkers(
    sentence: SentenceResponse,
    bySide: MarkersBySide,
    inOriginal: boolean,
): PlacedMarkers[] {
    const byStart = new Map<number, PlacedMarkers>();
    for (const side of ["left", "right"] as const) {
        for (const pm of bySide[side] ?? []) {
            const word = markerWord(sentence, pm.char_offset, inOriginal);
            const placed = byStart.get(word.start) ?? { word, markers: {} };
            placed.markers[side] = [...(placed.markers[side] ?? []), pm];
            byStart.set(word.start, placed);
        }
    }
    return [...byStart.values()].sort((a, b) => a.word.start - b.word.start);
}

/**
 * `html-react-parser` replacement that sets each marker down at its word. The
 * two are kept from wrapping apart, or a mark whose word opens a line would
 * be left on the line before.
 */
export function insertMarkers(
    sentence: SentenceResponse,
    bySide: MarkersBySide,
    inOriginal: boolean,
    wrapText: (text: string) => ReactNode = (text) => text,
) {
    const placed = placeMarkers(sentence, bySide, inOriginal);
    let position = 0;

    return (node: DOMNode): ReactElement | undefined => {
        const text = bodyText(node);
        if (text === undefined) return;
        const from = position;
        position += text.length;
        const here = placed.filter(
            ({ word }) => word.start >= from && word.start < position,
        );
        if (here.length === 0) return;

        const pieces: ReactNode[] = [];
        let done = 0;
        for (const { word, markers } of here) {
            const start = word.start - from;
            const end = Math.min(word.end - from, text.length);
            pieces.push(
                wrapText(text.slice(done, start)),
                <span key={start} className="whitespace-nowrap">
                    {markers.left && (
                        <MarginMark markers={markers.left} side="left" />
                    )}
                    {markers.right && (
                        <MarginMark markers={markers.right} side="right" />
                    )}
                    {wrapText(text.slice(start, end))}
                </span>,
            );
            done = end;
        }
        pieces.push(wrapText(text.slice(done)));
        return <>{pieces}</>;
    };
}
