import type {
    FootnoteSentenceResponse,
    SentenceKind,
    SentenceResponse,
} from "../../api/model";

/** The panel's current selection: one sentence or a contiguous range. */
export type ReaderSelection =
    | SentenceResponse
    | FootnoteSentenceResponse
    | (SentenceResponse | FootnoteSentenceResponse)[]
    | undefined;

export function getSentenceRange(
    selectedSentence: ReaderSelection,
): { start: number; end: number; kind: SentenceKind } | null {
    if (!selectedSentence) return null;

    if (Array.isArray(selectedSentence)) {
        const numbers = selectedSentence
            .map((s) => s.sentence_number)
            .filter((n): n is number => n != null);
        if (numbers.length === 0) return null;
        const start = Math.min(...numbers);
        const end = Math.max(...numbers);
        const first = selectedSentence[0];
        const kind = "page_markers" in first ? "body" : "footnote";
        return { start, end, kind };
    }

    // Figure anchors sit outside the body enumeration (sentence_number is
    // null); they are addressed by the block's figure_number instead.
    if (
        "figure_number" in selectedSentence &&
        selectedSentence.figure_number != null
    ) {
        const fig = selectedSentence.figure_number;
        return { start: fig, end: fig, kind: "figure" };
    }

    const num = selectedSentence.sentence_number;
    if (num == null) return null;
    const kind = "page_markers" in selectedSentence ? "body" : "footnote";
    return { start: num, end: num, kind };
}
