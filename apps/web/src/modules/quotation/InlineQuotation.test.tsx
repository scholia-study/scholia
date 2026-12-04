// @vitest-environment jsdom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { cleanup, render, renderHook, within } from "@testing-library/react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { BatchSentenceResponseItem, SentenceData } from "../../api/model";
import {
    InlineQuotation,
    type InlineQuotationProps,
    inlineQuotationPropsFromAttribs,
    runInQuotationHtml,
    useInlineQuotationResolver,
} from "./InlineQuotation";
import { encodeEdits, makeEdit } from "./quotationEdits";

vi.mock("@tanstack/react-router", () => ({
    Link: ({
        children,
        search,
    }: {
        children: React.ReactNode;
        search: { s: string };
    }) => (
        <span data-link data-s={search.s}>
            {children}
        </span>
    ),
}));

const batchSentences = vi.hoisted(() => vi.fn());
vi.mock("../../api/sentences/sentences", () => ({ batchSentences }));

function sentence(n: number, html: string): SentenceData {
    return {
        id: `s${n}`,
        sentence_number: n,
        html,
        original_html: `<i>orig ${html}</i>`,
        speaker_html: "SPEAKER",
    };
}

const ITEM: BatchSentenceResponseItem = {
    book_slug: "kjv",
    book_title: "King James",
    language: "en",
    node_slug: "john-1",
    node_label: "John 1",
    citation: [],
    sentences: [
        sentence(1, "In the beginning<sup>1</sup> was the Word,"),
        sentence(2, "and the Word was God."),
    ],
};

function renderInline(
    item: BatchSentenceResponseItem | null,
    props: Partial<InlineQuotationProps> = {},
) {
    batchSentences.mockResolvedValue({
        data: { items: item ? [item] : [] },
    });
    const qc = new QueryClient({
        defaultOptions: { queries: { retry: false } },
    });
    return render(
        <QueryClientProvider client={qc}>
            <p>
                As written,{" "}
                <InlineQuotation
                    book="kjv"
                    node="john-1"
                    start={1}
                    end={2}
                    kind="body"
                    mode="translation"
                    {...props}
                />{" "}
                is the claim.
            </p>
        </QueryClientProvider>,
    );
}

describe("InlineQuotation", () => {
    beforeEach(() => {
        batchSentences.mockReset();
    });
    afterEach(cleanup);

    it("quotes the sentences in typographic quotes, joined by a space", async () => {
        const { container } = renderInline(ITEM);
        await within(container).findByText(/In the beginning/);
        const link = container.querySelector("[data-link]");
        expect(link?.textContent).toBe(
            "“In the beginning was the Word, and the Word was God.”",
        );
        expect(link?.getAttribute("data-s")).toBe("1-2");
        expect(container.querySelector("sup")).toBeNull();
        expect(container.textContent).not.toContain("SPEAKER");
    });

    it("renders only inline elements inside the paragraph", async () => {
        const { container } = renderInline(ITEM);
        await within(container).findByText(/In the beginning/);
        expect(container.querySelector("p div, p p, p figure")).toBeNull();
    });

    it("shows an inline skeleton while loading", () => {
        batchSentences.mockReturnValue(new Promise(() => {}));
        const { container } = render(
            <QueryClientProvider client={new QueryClient()}>
                <p>
                    <InlineQuotation
                        book="kjv"
                        node="john-1"
                        start={1}
                        kind="body"
                        mode="translation"
                    />
                </p>
            </QueryClientProvider>,
        );
        expect(
            container.querySelector("p span.MuiSkeleton-root"),
        ).not.toBeNull();
        expect(container.querySelector("p div")).toBeNull();
    });

    it("renders [quotation not found] for a missing passage", async () => {
        const { container } = renderInline(null);
        await within(container).findByText("[quotation not found]");
    });

    it("applies trim edits", async () => {
        const passage = [
            { id: "s1", html: "In the beginning was the Word," },
            { id: "s2", html: "and the Word was God." },
        ];
        const edit = makeEdit(
            passage,
            "translation",
            { sid: "s2", offset: 17 },
            { sid: "s2", offset: 21 },
            "",
        );
        const { container } = renderInline(ITEM, {
            edits: encodeEdits(edit ? [edit] : []),
        });
        await within(container).findByText(/In the beginning/);
        const text = container.querySelector("[data-link]")?.textContent;
        expect(text).toContain("[...]");
        expect(text).not.toContain("God");
    });

    it("shows the untrimmed text, and a warning only when asked, if edits no longer match", async () => {
        const stale = encodeEdits([
            {
                layer: "translation",
                from: { sid: "s2", offset: 0 },
                to: { sid: "s2", offset: 3 },
                exact: "Vanished words",
                text: "",
            },
        ]);
        const quiet = renderInline(ITEM, { edits: stale });
        await within(quiet.container).findByText(/In the beginning/);
        expect(quiet.container.textContent).toContain("God.");
        expect(quiet.container.textContent).not.toContain("trim");
        quiet.unmount();

        const loud = renderInline(ITEM, {
            edits: stale,
            showTrimWarning: true,
        });
        await within(loud.container).findByText(/In the beginning/);
        expect(loud.container.textContent).toContain("trim no longer matches");
    });

    it("renders the source layer in source mode and falls back to translation without one", async () => {
        const { container, unmount } = renderInline(ITEM, { mode: "source" });
        await within(container).findByText(/orig In the beginning/);
        unmount();

        const noSource = {
            ...ITEM,
            sentences: ITEM.sentences.map((s) => ({
                ...s,
                original_html: null,
            })),
        };
        const second = renderInline(noSource, { mode: "source" });
        await within(second.container).findByText(/In the beginning/);
    });

    it("reads its props from the embed attributes", () => {
        expect(
            inlineQuotationPropsFromAttribs({
                "data-quotation-book": "kjv",
                "data-quotation-node": "john-1",
                "data-quotation-start": "3",
                "data-quotation-end": "4",
                "data-quotation-mode": "source+translation",
                "data-quotation-edits": "abc",
            }),
        ).toEqual({
            book: "kjv",
            node: "john-1",
            sid: undefined,
            sidEnd: undefined,
            start: 3,
            end: 4,
            kind: "body",
            mode: "translation",
            edits: "abc",
        });
    });

    it("resolves a fetched passage to its quoted html for saving", async () => {
        batchSentences.mockResolvedValue({ data: { items: [ITEM] } });
        const qc = new QueryClient({
            defaultOptions: { queries: { retry: false } },
        });
        const wrapper = ({ children }: { children: React.ReactNode }) => (
            <QueryClientProvider client={qc}>{children}</QueryClientProvider>
        );
        const props: InlineQuotationProps = {
            book: "kjv",
            node: "john-1",
            start: 1,
            end: 2,
            kind: "body",
            mode: "translation",
        };
        const { result } = renderHook(() => useInlineQuotationResolver(), {
            wrapper,
        });
        expect(result.current(props)).toBeUndefined();

        const { container } = render(<InlineQuotation {...props} />, {
            wrapper,
        });
        await within(container).findByText(/In the beginning/);
        expect(result.current(props)).toBe(
            "\u201cIn the beginning was the Word, and the Word was God.\u201d",
        );
        expect(result.current({ ...props, mode: "source" })).toBe(
            "\u201c<i>orig In the beginning was the Word,</i> <i>orig and the Word was God.</i>\u201d",
        );
    });

    it("follows the quote with a Chicago author-date citation and slash-joined locator", async () => {
        const { container } = renderInline({
            ...ITEM,
            author_date: "Kant [1781] 1998",
            citation: [
                { template: "A{ref}", first_ref: "51" },
                { template: "B{ref}", first_ref: "75", last_ref: "76" },
            ],
        });
        await within(container).findByText(/In the beginning/);
        expect(container.textContent).toContain(
            "God” (Kant [1781] 1998, A51/B75\u201376) is the claim.",
        );
    });

    it("cites author and date alone for a book without citation systems", async () => {
        const { container } = renderInline({
            ...ITEM,
            author_date: "Kant 1781",
        });
        await within(container).findByText(/In the beginning/);
        expect(container.textContent).toContain("God” (Kant 1781) is");
    });

    it("cites the original edition in source mode", async () => {
        const { container } = renderInline(
            {
                ...ITEM,
                author_date: "Kant [1787] 2026",
                source_author_date: "Kant 1911",
            },
            { mode: "source" },
        );
        await within(container).findByText(/orig In the beginning/);
        expect(container.textContent).toContain("(Kant 1911)");
    });

    it("adds no citation when there is neither author-date nor locator", async () => {
        const { container } = renderInline(ITEM);
        await within(container).findByText(/In the beginning/);
        expect(container.textContent).toContain("God.” is the claim.");
    });

    it("drops a leading omission marker", () => {
        expect(runInQuotationHtml("[...] science, however", false)).toBe(
            "science, however",
        );
        expect(runInQuotationHtml("<em>[...] science</em>", false)).toBe(
            "<em>science</em>",
        );
        expect(runInQuotationHtml("the [...] science", false)).toBe(
            "the [...] science",
        );
    });

    it("gives a closing period, comma, semicolon or colon way to the citation", () => {
        for (const mark of [".", ",", ";", ":"]) {
            expect(runInQuotationHtml(`equal to it${mark}`, true)).toBe(
                "equal to it",
            );
        }
        expect(runInQuotationHtml("is <b>dogmatic</b>.</em> ", true)).toBe(
            "is <b>dogmatic</b></em> ",
        );
    });

    it("keeps a closing question or exclamation mark, an entity and an end omission", () => {
        expect(runInQuotationHtml("is it?", true)).toBe("is it?");
        expect(runInQuotationHtml("alas!", true)).toBe("alas!");
        expect(runInQuotationHtml("Smith &amp;", true)).toBe("Smith &amp;");
        expect(runInQuotationHtml("and so [...]", true)).toBe("and so [...]");
    });

    it("keeps the closing period when no citation follows", () => {
        expect(runInQuotationHtml("equal to it.", false)).toBe("equal to it.");
    });

    it("prefers a citation system's inline template over its card template", async () => {
        const { container } = renderInline({
            ...ITEM,
            node_label: "Sonnet 1",
            author_date: "Shakespeare 1609",
            citation: [
                {
                    template: "{self} · {ref}",
                    inline_template: "{self}, {ref}",
                    first_ref: "10",
                },
            ],
        });
        await within(container).findByText(/In the beginning/);
        expect(container.textContent).toContain(
            "God” (Shakespeare 1609, Sonnet 1, 10) is",
        );
    });
});
