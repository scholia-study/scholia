import { describe, expect, it } from "vitest";
import {
    applyEdits,
    decodeEdits,
    encodeEdits,
    makeEdit,
    type PassageSentence,
    passageText,
    plainText,
    type QuotationEdit,
} from "./quotationEdits";

const S1: PassageSentence = {
    id: "s1",
    html: 'At this point the <span class="sperrdruck">archaeologist</span> of nature stands at liberty to derive that vast family of creatures from the surviving vestiges of nature\'s most ancient upheavals, following every mechanism of hers that he knows or conjectures (for thus one would be obliged to conceive them, should the pervasive, interconnected kinship already spoken of be meant to rest on a ground).',
};
const S2: PassageSentence = {
    id: "s2",
    html: "Yet even so he must, to that end, ascribe to this universal mother an organization purposively set up with regard to all these creatures, since otherwise the end-directed shape cannot be thought as possible at all.<sup>28</sup>",
};
const S3: PassageSentence = {
    id: "s3",
    html: "But then he has merely pushed the ground of explanation back a stage.",
};
const PASSAGE = [S1, S2, S3];

/** Edit spanning the first occurrence of `needle` (within `sid` when
 *  given), built the way the editor builds it. */
function cut(needle: string, text = "", sentences = PASSAGE): QuotationEdit {
    const full = passageText(sentences);
    const at = full.indexOf(needle);
    if (at < 0) throw new Error(`not in passage: ${needle}`);
    return edit(at, at + needle.length, text, sentences);
}

function edit(
    from: number,
    to: number,
    text: string,
    sentences = PASSAGE,
): QuotationEdit {
    const point = (global: number) => {
        let start = 0;
        for (const s of sentences) {
            const len = plainText(s.html).length;
            if (global <= start + len) {
                return { sid: s.id, offset: global - start };
            }
            start += len + 1;
        }
        throw new Error("offset past passage end");
    };
    const e = makeEdit(sentences, "translation", point(from), point(to), text);
    if (!e) throw new Error("makeEdit failed");
    return e;
}

function rendered(edits: QuotationEdit[], sentences = PASSAGE) {
    const { htmls, failed } = applyEdits(sentences, edits);
    return { html: htmls.filter(Boolean).join(" "), failed };
}

describe("plainText", () => {
    it("drops tags and footnote markers, decodes entities", () => {
        expect(plainText("a <b>b</b> &amp; c.<sup>28</sup>")).toBe("a b & c.");
    });
});

describe("encode / decode", () => {
    it("round-trips, including non-Latin text", () => {
        const edits = [cut("archaeologist", "the ἀρχαιολόγος")];
        expect(decodeEdits(encodeEdits(edits))).toEqual(edits);
    });

    it("omits the attribute for no edits", () => {
        expect(encodeEdits([])).toBeUndefined();
        expect(decodeEdits(undefined)).toEqual([]);
    });

    it("treats garbage and unknown versions as unreadable", () => {
        expect(decodeEdits("%%%")).toBeNull();
        expect(decodeEdits(btoa('{"v":2,"e":[]}'))).toBeNull();
        expect(decodeEdits(btoa('{"v":1,"e":[{"layer":"x"}]}'))).toBeNull();
    });
});

describe("omissions", () => {
    it("trims the end, absorbing the comma before final punctuation", () => {
        const { html } = rendered([
            cut(
                " following every mechanism of hers that he knows or conjectures (for thus one would be obliged to conceive them, should the pervasive, interconnected kinship already spoken of be meant to rest on a ground)",
            ),
        ]);
        expect(html).toContain("most ancient upheavals [...].");
    });

    it("trims the start of the passage", () => {
        const { html } = rendered([cut("At this point the ")]);
        expect(html.startsWith('[...] <span class="sperrdruck">')).toBe(true);
    });

    it("cuts the middle with one space either side", () => {
        const { html } = rendered([cut("to that end,")]);
        expect(html).toContain("he must, [...] ascribe");
    });

    it("spans sentences and drops wholly cut ones", () => {
        const { html } = rendered([
            cut(
                "(for thus one would be obliged to conceive them, should the pervasive, interconnected kinship already spoken of be meant to rest on a ground).\nYet even so he must, to that end, ascribe to this universal mother an organization purposively set up with regard to all these creatures, since otherwise the end-directed shape cannot be thought as possible at all.",
            ),
        ]);
        expect(html).toContain("knows or conjectures [...] But then");
        expect(html).not.toContain("<sup>28</sup>");
    });

    it("drops a footnote marker only with the text it follows", () => {
        const kept = rendered([cut("But then he has merely")]).html;
        expect(kept).toContain("at all.<sup>28</sup>");
        const dropped = rendered([cut("possible at all.")]).html;
        expect(dropped).not.toContain("<sup>28</sup>");
    });

    it("keeps the bracket outside a following styled span", () => {
        const { html } = rendered([cut("At this point the ")]);
        expect(html).toMatch(/^\[\.\.\.\] <span/);
    });
});

describe("alterations and insertions", () => {
    it("replaces exactly the selected span", () => {
        const { html } = rendered([cut("Y", "y")]);
        expect(html).toContain("[y]et even so");
    });

    it("inserts with seam spacing", () => {
        const at = passageText(PASSAGE).indexOf(" that vast");
        const { html } = rendered([edit(at, at, "sic")]);
        expect(html).toContain("to derive [sic] that vast");
    });

    it("escapes bracket text", () => {
        const { html } = rendered([cut("Yet", "<b>x</b>")]);
        expect(html).toContain("[&lt;b&gt;x&lt;/b&gt;]");
    });
});

describe("anchoring", () => {
    it("re-finds a span whose offsets drifted", () => {
        const e = cut("to that end,");
        const edited = { ...S2, html: `Indeed: ${S2.html}` };
        const { html, failed } = rendered([e], [S1, edited, S3]);
        expect(failed).toBe(false);
        expect(html).toContain("he must, [...] ascribe");
    });

    it("renders untrimmed when the cut text is gone", () => {
        const e = cut("to that end,");
        const edited = {
            ...S2,
            html: S2.html.replace("to that end", "thereto"),
        };
        const result = applyEdits([S1, edited, S3], [e]);
        expect(result.failed).toBe(true);
        expect(result.htmls).toEqual([S1.html, edited.html, S3.html]);
    });

    it("re-finds an insertion by its context", () => {
        const at = passageText(PASSAGE).indexOf(" that vast");
        const e = edit(at, at, "sic");
        const edited = { ...S1, html: `Thus: ${S1.html}` };
        expect(rendered([e], [edited, S2, S3]).html).toContain(
            "to derive [sic] that vast",
        );
    });

    it("fails all edits of a layer when any one fails", () => {
        const good = cut("to that end,");
        const bad = { ...cut("Yet"), exact: "nowhere to be found" };
        expect(applyEdits(PASSAGE, [good, bad]).failed).toBe(true);
    });

    it("rejects overlapping edits", () => {
        expect(
            applyEdits(PASSAGE, [cut("he must, to"), cut("to that end")])
                .failed,
        ).toBe(true);
    });
});

describe("preview style", () => {
    it("keeps cut text visible and tags edits by index", () => {
        const { htmls } = applyEdits(PASSAGE, [cut("to that end,")], "preview");
        expect(htmls[1]).toContain(
            'must,<del data-edit="0"> to that end, </del><ins data-edit="0">[...]</ins>ascribe',
        );
    });
});
