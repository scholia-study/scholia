# 0017. Passage links are ordered by editorial weight and reader upvotes

**Status**: Accepted
**Date**: 2026-12-18

## Context

Curated passage links (ADR 0016) are arriving in volume. Two batches of
commentary references alone hold about 10,000 rows, and a much-discussed
passage can collect dozens of them. Some links are a commentator's central
quotation; others are passing mentions. The resources panel lists them
without telling the two apart.

The rows were also unstable. Each was identified by an `import_key` built as
`<file stem>:<citing>><cited>`, so correcting a link's passage or page
changed its key. The importer then deleted the old row and inserted a new
one, and anything attached to the old row was lost. Verification of one commentary retargeted about 200 links in a
day, so corrections are routine.

## Decision

1. **Every curated link has a permanent natural key.** Each YAML entry
   carries an `id`: a UUIDv7 that `scripts/links_ids.py` writes when the
   entry is drafted. Nobody edits it by hand. `resources` keeps its own
   surrogate `id`, and the natural key goes in a new unique column, empty for links
   created in the editor UI. `link_import` updates the row with the entry's
   key, or inserts a row if the key is new. Correcting a passage, page or
   note therefore updates the row in place, and so does moving the entry to
   another file. The file a row came from is stored in its own column, so a
   re-run still removes the rows that have disappeared from that file. A
   missing key is an error. So is a key used twice across the link files:
   `scripts/links.sh` passes every file to one `link_import` run, which
   checks all of them before writing anything. A row is removed only when
   no file of the run lists its key, so a link moved between files is never
   deleted. Internal and external links follow the same rule.

2. **Editorial weight is set at draft, on a three-step scale.** The scale
   is 1 for a passing mention, 2 for substantive use and 3 for a passage
   central to the citing author's argument. It is stored as `weight` in the
   YAML and imported with the link. Existing links are backfilled from their
   type: verbatim links, whether entirety or fragmentary, get 2 and
   paraphrases get 1. Links are raised to 3 by editorial judgement, book by
   book.

3. **Readers can only upvote.** An upvote ("helpful") is the only reader
   signal. Votes affect order and nothing else. One vote is allowed per
   account and link, and only signed-in accounts with a verified email can
   vote. Vote counts are not shown; readers see only their own mark.

4. **Correctness is not voted on.** A link that is wrong, because the
   passage, page or quotation does not match, is reported through the
   existing feedback queue. An editor then fixes or drops it in the YAML. A
   wrong link must not just drop down the list.

5. **Score = weight + upvotes ÷ k.** The constant `k`, about 5 to 10, is
   how many upvotes equal one step of weight. It is tuned in one place. A
   link nobody has voted on keeps its editorial rank, and early voters
   cannot reorder a passage's list on their own.

6. **Citation density is not part of the score.** How many works cite a
   passage is the same for every link listed with that passage, so it cannot
   order that list. It belongs to features that rank whole passages.

## Consequences

- The YAML gains `id` and `weight` on every entry. A one-time backfill
  (`links_ids.py --weights-from-type`) wrote both into the existing files
  before any votes existed.
- `import_key` is gone. `link_key` identifies a row and `link_file` records
  which file owns it.
- The panel orders each direction's list by score, then by citing work. A
  long list can collapse after the top entries without anything being
  hidden for good.
- Drafting tools must give each new link a rubric-based `weight` and run
  `links_ids.py` to give it an id.
