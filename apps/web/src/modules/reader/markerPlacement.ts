import type { PageMarkerResponse, SentenceResponse } from "../../api/model";
import { lineMarkerHidden } from "./lineMarkers";

export type MarginSide = "left" | "right";

export type MarkersBySide = Partial<Record<MarginSide, PageMarkerResponse[]>>;

interface MarkerSettings {
    enabledSystems: Set<string>;
    systemSides: Record<string, MarginSide>;
    lineNumberInterval?: number;
}

/** The markers the reader has switched on, by the margin they stand in. */
export function visibleMarkers(
    markers: PageMarkerResponse[] | undefined,
    settings: MarkerSettings | undefined,
): MarkersBySide {
    const bySide: MarkersBySide = {};
    if (!markers || !settings) return bySide;
    for (const pm of markers) {
        if (!settings.enabledSystems.has(pm.system_slug)) continue;
        if (lineMarkerHidden(pm, settings.lineNumberInterval ?? 1)) continue;
        const side = settings.systemSides[pm.system_slug] ?? "right";
        bySide[side] = [...(bySide[side] ?? []), pm];
    }
    return bySide;
}

export interface Word {
    start: number;
    end: number;
}

/** Splits where a line can break: at spaces and after dashes. */
const WORD = /[^\s—–-]+[—–-]*|[—–-]+/g;

function wordsOf(text: string): Word[] {
    return Array.from(text.matchAll(WORD), (m) => ({
        start: m.index,
        end: m.index + m[0].length,
    }));
}

/** `char_offset` counts code points; string indexes count UTF-16 units. */
function toStringIndex(text: string, codePoints: number): number {
    return Array.from(text).slice(0, codePoints).join("").length;
}

/**
 * The word a marker stands at, in the text on display. Offsets are recorded
 * against the modernized text, so in the original spelling the word is found
 * by its place in the sentence, scaled where the two count words differently.
 */
export function markerWord(
    sentence: Pick<SentenceResponse, "text" | "original_text">,
    charOffset: number | null | undefined,
    inOriginal: boolean,
): Word {
    const words = wordsOf(sentence.text);
    const at = toStringIndex(sentence.text, charOffset ?? 0);
    const index = Math.max(0, words.filter((w) => w.start <= at).length - 1);
    const none = { start: 0, end: 0 };
    if (!inOriginal || !sentence.original_text) return words[index] ?? none;

    const original = wordsOf(sentence.original_text);
    const scaled = Math.round((index * original.length) / words.length);
    return original[Math.min(scaled, original.length - 1)] ?? none;
}
