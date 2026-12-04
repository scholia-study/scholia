// @vitest-environment jsdom
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { AuthProvider } from "../../hooks/useAuth";
import {
    ArticleSentences,
    buildSentenceList,
    resolveSelection,
} from "./ArticleSentences";

// Shape of a real rendered article: plain paragraphs, a blockquote whose
// content pulldown-cmark wraps in an inner <p>, and a quotation-embed
// placeholder. The blockquote's inner <p> is the historical trap: the
// sentence list counted it as an extra block while the render pass
// replaced the whole blockquote, shifting every key after it.
const HTML = [
    "<p>First point. Second point.</p>",
    "<blockquote>\n<p>Quoted line.</p>\n</blockquote>",
    "<p>After the quote. Final line.</p>",
    '<div class="quotation-embed" data-quotation-book="kant"><p>Embed text.</p></div>',
    "<p>Tail paragraph.</p>",
].join("\n");

// Inline markup that must survive segmentation: emphasis wholly inside
// one sentence, a link and code in another, and emphasis straddling the
// boundary between two sentences.
const INLINE_HTML = [
    '<p>A <em>bold</em> claim. See <a href="https://x.test">the docs</a> ',
    "and <code>run()</code>.</p>",
    "<p><strong>First. Second.</strong></p>",
].join("");

const INLINE_QUOTE =
    '<span class="quotation-inline" data-quotation-book="kjv" data-quotation-start="1"></span>';

const INLINE_QUOTE_HTML = [
    `<p>He wrote ${INLINE_QUOTE} in full. Then he stopped.</p>`,
    `<p>Second block ends with ${INLINE_QUOTE}</p>`,
    `<p>${INLINE_QUOTE}</p>`,
    "<p>Last block. Done.</p>",
].join("\n");

function renderComponent(html = HTML, disabled = false) {
    const qc = new QueryClient({
        defaultOptions: { queries: { retry: false } },
    });
    return render(
        <QueryClientProvider client={qc}>
            <AuthProvider>
                <ArticleSentences
                    html={html}
                    articleId="a1"
                    replaceEmbed={(node) =>
                        node.attribs?.class === "quotation-inline" ? (
                            <span data-testid="inline-embed" />
                        ) : (
                            <div data-testid="embed" />
                        )
                    }
                    disabled={disabled}
                />
            </AuthProvider>
        </QueryClientProvider>,
    );
}

function sentenceHtml(container: HTMLElement): string[] {
    return Array.from(
        container.querySelectorAll("[data-article-sentence]"),
    ).map((el) => el.innerHTML);
}

describe("ArticleSentences", () => {
    it("renders span keys identical to the flat sentence list", () => {
        renderComponent();
        const spanKeys = Array.from(
            document.querySelectorAll("[data-article-sentence]"),
        ).map((el) => el.getAttribute("data-article-sentence"));
        expect(spanKeys.length).toBeGreaterThan(0);
        expect(spanKeys).toEqual(buildSentenceList(HTML).map((s) => s.key));
    });

    it("keeps inline markup inside a sentence", () => {
        const { container } = renderComponent(INLINE_HTML);
        const [first, second] = sentenceHtml(container);
        expect(first).toBe("A <em>bold</em> claim. ");
        expect(second).toBe(
            'See <a href="https://x.test" target="_blank" ' +
                'rel="noopener noreferrer">the docs</a> and <code>run()</code>.',
        );
    });

    it("splits an inline element that straddles a sentence boundary", () => {
        const { container } = renderComponent(INLINE_HTML);
        expect(sentenceHtml(container).slice(-2)).toEqual([
            "<strong>First. </strong>",
            "<strong>Second.</strong>",
        ]);
    });

    it("snapshots sentence html byte-identically to the rendered spans", () => {
        for (const source of [HTML, INLINE_HTML]) {
            const { container, unmount } = renderComponent(source);
            expect(sentenceHtml(container)).toEqual(
                buildSentenceList(source).map((s) => s.html),
            );
            unmount();
        }
    });

    it("opens links in a new tab, inside and outside segmented blocks", () => {
        const html = '<ul><li><a href="https://x.test">list link</a></li></ul>';
        for (const source of [INLINE_HTML, html]) {
            for (const disabled of [false, true]) {
                const { container, unmount } = renderComponent(
                    source,
                    disabled,
                );
                const anchors = container.querySelectorAll("a");
                expect(anchors.length).toBeGreaterThan(0);
                for (const a of anchors) {
                    expect(a.getAttribute("target")).toBe("_blank");
                    expect(a.getAttribute("rel")).toBe("noopener noreferrer");
                }
                unmount();
            }
        }
    });

    it("counts a blockquote as one block and skips embed internals", () => {
        expect(buildSentenceList(HTML).map((s) => s.text)).toEqual([
            "First point.",
            "Second point.",
            "Quoted line.",
            "After the quote.",
            "Final line.",
            "Tail paragraph.",
        ]);
    });

    it("renders figure embeds without shifting sentence keys", () => {
        const figureDiv =
            '<div class="figure-embed" data-figure-src="/media/articles/u/0123456789abcdef.webp" data-figure-caption="Fig. 1"></div>';
        const withFigure = [
            "<p>First point. Second point.</p>",
            figureDiv,
            "<p>After the figure.</p>",
        ].join("\n");
        const withoutFigure = [
            "<p>First point. Second point.</p>",
            "<p>After the figure.</p>",
        ].join("\n");

        expect(buildSentenceList(withFigure).map((s) => s.key)).toEqual(
            buildSentenceList(withoutFigure).map((s) => s.key),
        );

        const { container } = renderComponent(withFigure);
        const spanKeys = Array.from(
            container.querySelectorAll("[data-article-sentence]"),
        ).map((el) => el.getAttribute("data-article-sentence"));
        expect(spanKeys).toEqual(
            buildSentenceList(withFigure).map((s) => s.key),
        );
        // Rendered inline (not delegated) as real figure markup, wrapped in
        // the click-to-quote target.
        expect(container.querySelectorAll("figure img").length).toBe(1);
        expect(container.querySelectorAll("[data-figure-quote]").length).toBe(
            1,
        );
    });

    it("keeps keys and agrees with the snapshot around an inline quotation", () => {
        const { container } = renderComponent(INLINE_QUOTE_HTML);
        const list = buildSentenceList(INLINE_QUOTE_HTML);
        const spanKeys = Array.from(
            container.querySelectorAll("[data-article-sentence]"),
        ).map((el) => el.getAttribute("data-article-sentence"));
        expect(spanKeys).toEqual(list.map((s) => s.key));
        expect(list.map((s) => s.key)).toEqual([
            "b0-s0",
            "b0-s1",
            "b1-s0",
            "b3-s0",
            "b3-s1",
        ]);

        const token = "\uE000";
        const placeholder = '<span data-testid="inline-embed"></span>';
        const rendered = sentenceHtml(container).map((h) =>
            h.replace(placeholder, token),
        );
        expect(rendered).toEqual(list.map((s) => s.html));
        expect(list[0].inlineQuotes).toHaveLength(1);
        expect(list[0].inlineQuotes[0]).toMatchObject({
            book: "kjv",
            start: 1,
        });
        expect(list[1].inlineQuotes).toHaveLength(0);
        expect(list[2].inlineQuotes).toHaveLength(1);
    });

    it("fills inline quotations into a saved selection", () => {
        const list = buildSentenceList(INLINE_QUOTE_HTML);
        const resolved = resolveSelection(
            list.slice(0, 2),
            () => "\u201cIn the <em>beginning</em> &amp; after\u201d",
        );
        expect(resolved.html).toBe(
            "He wrote \u201cIn the <em>beginning</em> &amp; after\u201d in full. Then he stopped.",
        );
        expect(resolved.text).toBe(
            "He wrote \u201cIn the beginning & after\u201d in full. Then he stopped.",
        );
    });

    it("elides inline quotations whose passage has not loaded", () => {
        const list = buildSentenceList(INLINE_QUOTE_HTML);
        const elided = "\u201c[\u2026]\u201d";
        const resolved = resolveSelection([list[2]], () => undefined);
        expect(resolved.html).toBe(`Second block ends with ${elided}`);
        expect(resolved.text).toBe(`Second block ends with ${elided}`);
    });

    it("keeps sentences without inline quotations unchanged", () => {
        const list = buildSentenceList(HTML);
        const resolved = resolveSelection(list.slice(0, 2), () => "x");
        expect(resolved.text).toBe("First point. Second point.");
        expect(resolved.html).toBe("First point. Second point.");
    });

    it("renders each inline quotation placeholder exactly once", () => {
        for (const disabled of [false, true]) {
            const { container, unmount } = renderComponent(
                INLINE_QUOTE_HTML,
                disabled,
            );
            expect(
                container.querySelectorAll('[data-testid="inline-embed"]')
                    .length,
            ).toBe(3);
            unmount();
        }
    });

    it("delegates an inline quotation outside segmented blocks", () => {
        const { container } = renderComponent(
            `<ul><li>See ${INLINE_QUOTE} here.</li></ul>`,
        );
        expect(
            container.querySelectorAll('[data-testid="inline-embed"]').length,
        ).toBe(1);
    });

    it("renders a paragraph holding only inline quotations", () => {
        const html = [
            `<p>${INLINE_QUOTE} ${INLINE_QUOTE}</p>`,
            "<p>After. Done.</p>",
        ].join("\n");
        const { container } = renderComponent(html);
        expect(
            container.querySelectorAll('[data-testid="inline-embed"]').length,
        ).toBe(2);
        const spanKeys = Array.from(
            container.querySelectorAll("[data-article-sentence]"),
        ).map((el) => el.getAttribute("data-article-sentence"));
        expect(spanKeys).toEqual(buildSentenceList(html).map((s) => s.key));
        expect(spanKeys).toEqual(["b1-s0", "b1-s1"]);
    });
});
