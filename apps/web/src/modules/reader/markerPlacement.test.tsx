import parse from "html-react-parser";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { PageMarkerResponse, SentenceResponse } from "../../api/model";
import { insertMarkers } from "./components/MarginMark";
import { markerWord, visibleMarkers } from "./markerPlacement";

const marker = (
    ref_value: string,
    char_offset: number,
    system_slug = "page",
): PageMarkerResponse => ({
    ref_value,
    char_offset,
    system_slug,
    system_label: system_slug,
    sort_order: 0,
});

const wordAt = (text: string, offset: number) => {
    const { start, end } = markerWord({ text }, offset, false);
    return text.slice(start, end);
};

describe("markerWord", () => {
    it("finds the word at, or around, the offset", () => {
        expect(wordAt("one two three", 0)).toBe("one");
        expect(wordAt("one two three", 4)).toBe("two");
        expect(wordAt("one two three", 6)).toBe("two");
    });

    it("keeps an offset at or past the end on the last word", () => {
        expect(wordAt("one two. ", 9)).toBe("two.");
        expect(wordAt("one two.", 12)).toBe("two.");
    });

    it("starts a word after a dash, where a line can break", () => {
        expect(wordAt("one—two", 4)).toBe("two");
    });

    it("counts offsets in code points", () => {
        expect(wordAt("𝔄𝔅 two", 3)).toBe("two");
    });

    it("finds the same word in the original spelling", () => {
        const text = "alle Teile sind gleich";
        const original_text = "alle Theile ſind gleich";
        const at = text.indexOf("gleich");
        const { start } = markerWord({ text, original_text }, at, true);
        expect(original_text.slice(start)).toBe("gleich");
    });
});

describe("visibleMarkers", () => {
    it("sorts the enabled systems by side, right by default", () => {
        const bySide = visibleMarkers(
            [marker("1", 0, "a"), marker("2", 0, "b"), marker("3", 0, "c")],
            { enabledSystems: new Set(["a", "b"]), systemSides: { a: "left" } },
        );
        expect(bySide.left?.map((m) => m.ref_value)).toEqual(["1"]);
        expect(bySide.right?.map((m) => m.ref_value)).toEqual(["2"]);
    });
});

describe("insertMarkers", () => {
    const render = (
        html: string,
        text: string,
        markers: PageMarkerResponse[],
    ) =>
        renderToStaticMarkup(
            <p>
                {parse(html, {
                    replace: insertMarkers(
                        { text } as SentenceResponse,
                        { right: markers },
                        false,
                    ),
                })}
            </p>,
        )
            .replace(
                /<span[^>]*data-margin-mark[^>]*><span[^>]*>(.*?)<\/span><\/span>/g,
                "{$1}",
            )
            .replace(/<\/?span[^>]*>/g, "");

    it("sets markers down inside nested text, past footnote numbers", () => {
        expect(
            render(
                "One<sup>1</sup> two <i>three four</i> five",
                "One two three four five",
                [marker("7", 14), marker("8", 19)],
            ),
        ).toBe("<p>One<sup>1</sup> two <i>three {7}four</i> {8}five</p>");
    });

    it("leaves the text as it was", () => {
        const text = "One two three";
        const html = render(text, text, [marker("7", 0), marker("8", 13)]);
        expect(html.replace(/{\d}|<\/?p>/g, "")).toBe(text);
    });
});
