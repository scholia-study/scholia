# 0015. Inline quotations are live placeholders with a Chicago citation

**Status**: Accepted
**Date**: 2026-12-04

## Context

Articles quote corpus passages as block cards (`::quotation{…}`). Authors
also want to quote *inside* their own sentence, with the same features where
they make sense: source or translation layer, trimming, bibliography entry,
the "articles quoting this passage" backlink, a deep link into the reader.

Two shapes were possible: bake the quoted text into the stored article HTML
at save time, or store only a placeholder and resolve the text in the
browser the way block cards do. Baked text freezes at save time, while
corpus reconciles keep editing the text it was copied from, and it would
need a second, server-side implementation of trimming for every render.

## Decision

1. **`:quote{…}` is a text directive with the block directive's attributes
   (minus `layout`), and renders as an empty placeholder.**
   `render_article_markdown` emits `<span class="quotation-inline"
   data-quotation-…>` in place, sharing `quotation_data_attrs` with the block
   embed. It feeds the bibliography and `article_passage_references` exactly
   like a block quotation. The browser (`InlineQuotation`) fetches the
   passage with the block card's query and applies the trim edits with the
   same `quotationEdits` code, so the text always follows the corpus. Modes
   are `translation` and `source` only. Figures cannot be quoted inline: a
   figure is not run-in text.

2. **The fabricated-quote guard re-expands inline quotes on the server.**
   A saved article quotation that spans an inline quote carries its text,
   which the stored HTML lacks. When the plain check fails, the guard
   (`article_quotations/inline.rs`) fills every placeholder with the text
   readers see: same passage, same layer fallback, the directive's own trim
   edits re-applied. That module is a text-level port of `applyEdits` (UTF-16
   offsets, the same entity table, `String.fromCodePoint` semantics), so a
   quote that does not match its trimming is rejected. An article with more
   than 100 inline quotes is not expanded.

3. **Every inline quote is followed by a Chicago author-date citation**,
   e.g. `“…” (Kant [1787] 2026, B7)`. There is no per-quote opt-out.
   - *Author-date* comes from the passage response (`author_date` /
     `source_author_date`, chosen by the layer shown). It is computed with the
     article bibliography's own source resolution (`resolve_cited_sources`:
     per-essay sources, translation vs. original), so the citation, the
     bibliography and the editor preview agree.
   - *Locator*: each citation system's `inline_cite_template`, falling back to
     its card `cite_template`, with the parts joined by a bare `/` (`A51/B75`).
     A book without citation systems gets author-date alone.
   - The card and the in-text citation keep separate templates. The card
     labels a passage next to the book title, where a chapter name and `p.`
     help (`Leviathan · Introduction · p. 3`). Chicago wants the bare locator
     in text (`Hobbes 1651, 3`).
   - Templates are corpus data. They are set in the importers (`meta.rs`
     constants, corpus configs), and the citation code renders them verbatim
     with no per-book fixes.

4. **Run-in punctuation follows Chicago, in display only.** A leading `[...]`
   is dropped. When a citation follows, a closing `.` `,` `;` `:` gives way to
   the author's own punctuation after the parenthesis (`?` and `!` stay).
   A `[...]` inside the quote stays. The stored trim edits are unchanged, and
   block cards are unaffected.

## Consequences

- Inline quotes cost a passage fetch each when an article is read, the same
  as block cards. The text is never stale.
- `inline.rs` and `quotationEdits.ts` must change together. Any drift makes
  the guard reject genuine saved quotations, or accept quotations that don't
  match their trimming.
- The importer writes reference-system templates only when it creates a
  book; a reconcile never updates them. A template change therefore needs a
  migration for existing books as well as the `meta.rs` change, as with
  migrations 0036 and 0037.
- Every passage response now resolves author-date, including for block
  cards that never display it.
- The saved snapshot of an article sentence includes an inline quote's text
  but not its citation. A quote whose passage had not loaded yet is saved as
  `“[…]”`.
