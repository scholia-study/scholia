# 0016. Reference direction is the primary axis; passage links are resources

**Status**: Accepted; how link rows are identified is superseded by ADR 0017
**Date**: 2026-12-15

## Context

The reader's resources panel grouped references by closeness (Verbatim,
Paraphrase, Allusion) plus a separate Articles entry, and every row was
implicitly inbound: "work S cites this passage". Two things were missing.
A passage could not record what *it* cites, and a reference could not point
at another passage on Scholia: Hegel quoting Kant was an external source
record even when both texts were on the shelf. The unused
`cross_references` table had been meant to cover that.

A reference, seen from the passage being read, answers two independent
questions: which way it points, and whether the other end is on Scholia.

|                   | other end on Scholia   | other end external     |
|-------------------|------------------------|------------------------|
| **Refers to**     | Hegel ¶73 → Kant B 75  | Hegel ¶73 → Spinoza    |
| **Referenced by** | Kant B 75 ← Hegel ¶73  | Hegel ¶73 ← Hyppolite  |

The left column is one fact seen from both ends.

## Decision

1. **Direction is the panel's primary axis.** The menu offers *Referenced by*
   and *Refers to*, each with its own colour (`--color-referenced-by`,
   `--color-refers-to`). Closeness stays as a chip and filter on each entry,
   and articles quoting the passage join the Referenced by list as an
   *Article* kind rather than having a view of their own. An origin filter
   (All / On Scholia / External) separates passage links from published
   sources. Old `rv=verbatim|paraphrase|allusion|articles` URLs open
   Referenced by, filtered to that kind.

2. **A passage link is a `resources` row with a target, stored once.**
   `target_sentence_start_id` / `target_sentence_end_id` point at the cited
   sentences. The row is anchored at the citing passage and lists on both
   ends: as `refers_to` on the anchor and as `referenced_by` on the target.
   The target carries only sentence ids, because book, node and kind come from
   the sentences themselves and so cannot go stale. Reconcile carries targets
   across edits as it does anchors. `cross_references` is dropped.

3. **`direction` is a NOT NULL enum on every row, pinned on links.** On an
   external row it is the only record of which side cites the other. On a
   link it is redundant with the shape, and a CHECK
   (`chk_resource_link_direction`) pins it to `refers_to`, so one uniform
   column never contradicts the structure. A link carries no source fields
   (`chk_resource_counterpart`). Converting an external reference into a link,
   or back, is not offered: delete and recreate.

4. **Scope applies to the citing end; the cited end projects at work level.**
   Both ends follow canonical passages to the other editions of their work
   (ADR 0008).

5. **No links within one work.** A link between a book and itself, or between
   editions of one work (Kant's diplomatic and modernized German and the
   English), is refused with HTTP 400. This is enforced in the API, not the
   database, so the rule can be relaxed without a migration.

6. **A linked passage is shown in the reader's language.** When the other
   work has an edition in the reading book's language, the link's citation,
   excerpt and "open" target use that edition (the oldest, if several).
   Otherwise the stored edition is shown. The submissions queue shows links
   exactly as stored.

7. **Editors make links in the reader; the community suggests references.**
   An editor starts a link on one passage ("Link passage"), selects the other
   passage in any pane or book, and chooses "Complete link". The pending end
   lives in sessionStorage. The form shows both ends and can swap which one
   cites. Other readers see no linking controls, because picking two ends is
   too involved for casual use; they can still suggest published sources. The
   API accepts links from any logged-in user: a non-editor's link enters the
   review queue, which shows both passages' text so a reviewer can approve or
   reject it without opening the reader.

8. **Bulk links are curated files, applied by an importer.** Links found in
   bulk (for example by an agent reading one work against another) live in
   `assets/links/internal/<citing>--<cited>.yaml`, one block per link. Each block gives
   both ends as sentence kind, number and range, plus a fingerprint (the
   opening words of the start sentence), the closeness type and a note.
   They are reviewed as a git diff, not through the submissions queue.
   `link_import` (`just links`, also the last step of `just db-reload`)
   applies each file as approved editorial rows named by
   `resources.import_key` (`<file stem>:<citing>><cited>`). A re-run inserts,
   updates and removes only that file's rows, and never touches references
   made in the reader. Rows are keyed by sentence number rather than UUID,
   because UUIDs differ between databases. The fingerprint check refuses the
   whole file if a renumbered text no longer matches. A file whose two books
   are not both imported is skipped. It is not a migration: migrations change
   the schema, while link files keep growing and are applied wherever the
   corpora are.

   On the clusters the files are applied by an Argo-managed Job that follows
   ADR 0007: CI uploads them under their content hash, and the Job runs in
   sync-wave 2, after the migrations (wave 0) and every corpus Job (wave 1).
   Its name covers all corpus hashes as well as the link files, because a
   replaced book loses its links and a renumbered one must be checked again.
   A file that fails leaves its own links as they were, the other files are
   still applied, and the Job ends red. The Bible import is manual and does
   not trigger the Job.

   References between a book and a work not on Scholia use the same importer
   and the same ownership rule. They live in
   `assets/links/external/<author>/<citing>--<cited>.yaml`, ordered like the
   internal files: `<source key>--<book>` when the source cites the book,
   `<book>--<source key>` when the book cites the source. Both ends are
   hyphenated slugs, so a double hyphen marks the boundary. One folder per
   author of the source. Rows are keyed by the file name alone, not its
   folder, so a name must stay unique across folders and must not change once
   applied. Each block gives one
   passage, pages or a location in the source, and optionally the quoted
   text; the file gives the direction. Page numbers cannot be checked by
   machine, so a person checks them against the edition. Sources and persons
   are declared in `assets/links/external/bibliography.yaml`, and a file's
   source, with its parents and persons, is written in that file's own
   transaction. `assets/links/external/` is a clone of the private `catena`
   repository; without it only the internal links are applied.
   `sources.import_key` holds the bibliography key, so a corrected title
   updates the source instead of adding a second one. An existing source
   with the same title, type and year and no key is adopted: it takes the
   key and the entry's fields, and the importer warns that one time. Fields
   an entry omits are left as they are, persons are matched by exact name,
   and the importer never deletes a source or a person. A source that
   belongs to a text on Scholia is refused, since that is a passage link.

## Consequences

- A link is one row, so it has one review status and one scope, and it
  disappears from both ends when either end's sentences are deleted (the
  target FK cascades).
- An editor's change to an imported link lasts only until the next import;
  the file is its source of truth. An editor's delete (archive) does stay,
  and the importer reports it.
- A link can be edited only from its citing end. The cited end offers delete
  only.
- The panel shows two colours for direction and four for kind. Changing
  either set touches only CSS variables in `styles.css`.
