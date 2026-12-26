import type { DOMNode } from "html-react-parser";
import type { ReactElement } from "react";

const FULL_FROM = 4;
const HEAVY_FROM = 10;

/** Underline class for a passage with `count` references: the more it has,
 *  the stronger the line. */
export function referenceMarkClass(count: number | undefined): string {
    if (!count) return "";
    if (count >= HEAVY_FROM) return "reference-mark reference-mark-heavy";
    if (count >= FULL_FROM) return "reference-mark reference-mark-full";
    return "reference-mark";
}

/** The text of `node`, unless it belongs to a verse or footnote number. */
export function bodyText(node: DOMNode): string | undefined {
    if (node.type !== "text" || !("data" in node)) return;
    for (let p = node.parent; p; p = p.parent) {
        if ("name" in p && p.name === "sup") return;
    }
    return node.data;
}

/**
 * `html-react-parser` replacement that underlines the text of a sentence with
 * references. It wraps each run of text rather than the whole sentence: an
 * underline set on the sentence would also run under the verse and footnote
 * numbers inside it, and CSS cannot switch it off for a descendant.
 */
export function underlineText(className: string) {
    return (node: DOMNode): ReactElement | undefined => {
        const text = bodyText(node);
        if (!text?.trim()) return;
        return <span className={className}>{text}</span>;
    };
}
