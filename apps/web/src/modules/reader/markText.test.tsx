import parse from "html-react-parser";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import { collectMarks, countsFor } from "./context/ReferenceMarks";
import { referenceMarkClass, underlineText } from "./markText";

const mark = (html: string) =>
    renderToStaticMarkup(
        <>{parse(html, { replace: underlineText("reference-mark") })}</>,
    );

describe("underlineText", () => {
    it("underlines text, nested text included, but not superscripts", () => {
        expect(mark("In <i>the</i> beginning<sup>1</sup>")).toBe(
            '<span class="reference-mark">In </span>' +
                '<i><span class="reference-mark">the</span></i>' +
                '<span class="reference-mark"> beginning</span><sup>1</sup>',
        );
    });
});

describe("referenceMarkClass", () => {
    it("gets stronger with the number of references", () => {
        const soft = "reference-mark";
        const full = "reference-mark reference-mark-full";
        const heavy = "reference-mark reference-mark-heavy";
        expect([undefined, 0, 1, 3, 4, 9, 10].map(referenceMarkClass)).toEqual([
            "",
            "",
            soft,
            soft,
            full,
            full,
            heavy,
        ]);
    });
});

describe("collectMarks", () => {
    it("expands ranges, adds up the directions and merges the sections that have arrived", () => {
        const marks = collectMarks([
            { body: [[3, 5, 1, 2]], footnote: [] },
            undefined,
            { body: [[9, 9, 0, 1]], footnote: [[1, 2, 4, 0]] },
        ]);
        expect([...marks.body]).toEqual([
            [3, 3],
            [4, 3],
            [5, 3],
            [9, 1],
        ]);
        expect([...marks.footnote]).toEqual([
            [1, 4],
            [2, 4],
        ]);
    });
});

describe("countsFor", () => {
    const marks = { body: [[3, 5, 1, 2]], footnote: [[4, 4, 0, 1]] };

    it("reads both directions from the sentence's own kind", () => {
        expect(countsFor(marks, "body", 5)).toEqual({
            referenced_by: 1,
            refers_to: 2,
        });
        expect(countsFor(marks, "footnote", 4)).toEqual({
            referenced_by: 0,
            refers_to: 1,
        });
    });

    it("gives zeros for an unmarked sentence", () => {
        expect(countsFor(marks, "body", 6)).toEqual({
            referenced_by: 0,
            refers_to: 0,
        });
    });
});
