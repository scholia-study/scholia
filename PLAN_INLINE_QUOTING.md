# Plan: inline quotations

Status: proposal, not started.

## Goal

Let an author put a quotation *inside* their own sentence, rendered as inline
quoted text, instead of only as a separate block card (`::quotation{…}`). It
should still be anchored and trimmable like the block quotation is.

## Where things are today

| Layer | Block quotation `::quotation{…}` | Inline citation `:cite{…}` |
|---|---|---|
| Editor (`apps/web/src/modules/article/components/MdxEditor.tsx`) | `leafDirective` → `QuotationCard` + Trim/mode popover | text directive → inline chip |
| Render (`apps/api/src/modules/writing/articles/db.rs`) | placeholder → `<div class="quotation-embed" data-…>` | regex → placeholder → `<span class="citation">` |
| Sanitizer (`apps/api/src/system/sanitize.rs`) | `quotation-embed` allowlisted | `span.citation` |
| Reader (`apps/web/src/routes/articles.$slug.tsx` `replaceEmbed`) | `<QuotationCard>` (fetches text on the client) | static text |

`:cite` already proves the inline-directive path end to end. An inline
quotation is a hybrid: it renders inline like `:cite` but is anchored and
trimmable like `::quotation`.

## Proposed design

1. **Directive**: a new text directive, e.g. `:q{book node sid sid_end kind edits}`
   (or `start`/`end` for the legacy form). It has no `mode` or `layout`: inline
   is single-layer only, and side-by-side doesn't apply. Figures are excluded.
2. **Editor**: a `textDirective` descriptor rendering the passage as an inline
   span in the paragraph, with a popover that reuses `QuotationTrimDialog`
   as is. Insertion: an "Inline" option in `QuotationPickerModal`, and/or a
   block ⇄ inline toggle on an embedded quotation that rewrites the directive.
3. **Backend render**: follow the `:cite` regex path in `articles/db.rs`
   to produce `<span class="quotation-inline" data-…>`. Feed it into the same
   `QuotationRef` bibliography collection so inline quotes still produce
   bibliography entries. Optionally add an automatic locator, e.g. "…" (A51/B75),
   from the `cite_template` reference systems.
4. **Sanitizer + reader**: allowlist `quotation-inline`. In `replaceEmbed`, render
   an `<InlineQuotation>`: “trimmed text” in typographic quotes, linking
   to the passage in the reader, using the same `edits` decoding as
   `QuotationCard`.
5. **Review snapshots**: `apps/api/src/modules/writing/article_reviews/snapshot.rs`
   special-cases quotation embeds and needs the inline variant too.

## Open decisions

- **Click-to-quote of the article itself (`ArticleSentences`)**: an inline
  quote lives inside one of the author's sentences. When a reader quotes that
  sentence, the snapshot should contain the resolved quoted text, not an
  empty span. Today the quoted text is fetched client-side.
  *Leaning*: resolve inline-quote text on the server at render time. That also
  avoids layout shift and the SEO problem of text appearing late mid-sentence.
- **Length cap**: limit inline quotes to one sentence, or a few, before the
  editor suggests a block?
- **Locator**: generate the citation after the quote automatically, or
  leave it to the author's `:cite`?
- **Cheap alternative (stopgap only)**: a "paste as plain text + `:cite`"
  button. It's much less work but loses anchoring, so it doesn't follow
  reconcile edits or cross-translation projection.

## Recommendation

The full anchored version, with inline text resolved on the server. Settle the
open decisions (e.g. via `/struct-spec`) before implementing.
