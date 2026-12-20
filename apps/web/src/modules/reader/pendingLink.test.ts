import { describe, expect, it } from "vitest";
import {
    citingAndCited,
    type LinkEnd,
    linkEndLabel,
    sameLinkEnd,
} from "./pendingLink";

const hegel: LinkEnd = {
    bookSlug: "encyclopaedia-of-the-philosophical-sciences",
    bookTitle: "Encyclopaedia",
    start: 384,
    kind: "body",
    excerpt: "Kant made use of the awkward expression…",
};
const kant: LinkEnd = {
    bookSlug: "critique-of-pure-reason-b",
    bookTitle: "Critique of Pure Reason",
    start: 802,
    end: 803,
    kind: "body",
    excerpt: "It must be possible for the I think…",
};

describe("citingAndCited", () => {
    it("keeps the first end as citing when it refers to the second", () => {
        expect(
            citingAndCited({ from: hegel, direction: "refers_to" }, kant),
        ).toEqual({ citing: hegel, cited: kant });
    });

    it("makes the second end citing when the first is referenced by it", () => {
        expect(
            citingAndCited({ from: kant, direction: "referenced_by" }, hegel),
        ).toEqual({ citing: hegel, cited: kant });
    });
});

describe("sameLinkEnd", () => {
    it("treats a missing end as a single sentence", () => {
        expect(sameLinkEnd(hegel, { ...hegel, end: 384 })).toBe(true);
        expect(sameLinkEnd(hegel, { ...hegel, end: 385 })).toBe(false);
    });

    it("tells footnote and body sentences apart", () => {
        expect(sameLinkEnd(hegel, { ...hegel, kind: "footnote" })).toBe(false);
    });
});

describe("linkEndLabel", () => {
    it("labels single sentences, ranges and footnotes", () => {
        expect(linkEndLabel(hegel)).toBe("Encyclopaedia · s. 384");
        expect(linkEndLabel(kant)).toBe("Critique of Pure Reason · s. 802–803");
        expect(linkEndLabel({ ...hegel, kind: "footnote" })).toBe(
            "Encyclopaedia · fn. s. 384",
        );
    });
});
