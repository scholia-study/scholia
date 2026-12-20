# Darwin: three books from Wikisource

Status: raw texts fetched 2026-12-19; everything else awaits approval.

## Fetched

Scan-page transcriptions in `assets/darwin{1,2,3}/raw/` (gitignored), one file
per page, with the Wikisource revision of each in `revisions.tsv`.
"Validated" means two people checked the page against the scan.

| Id | Work | Printing | Pages validated | Words* | Notes | Illustrations |
|---|---|---|---|---|---|---|
| `darwin1` | *On the Origin of Species* | 1st ed., London: Murray, 1859 | 513 of 513 | 158k | 0 | 1 diagram |
| `darwin2` | *The Descent of Man* | 2nd ed., New York: Appleton, 1875 | 701 of 701 | 315k | ~1,220 | ~50 or more woodcuts |
| `darwin3` | *Journal of Researches* (*Voyage of the Beagle*) | 2nd ed., tenth thousand, London: Murray, 1860 | 532 of 535 | 215k | 180 | ~14 woodcuts and maps |

*Raw count, including markup and the indexes. Blank pages are left out of the
validated figures.

29 scan pages of `darwin3` (546–574) have no transcription. They come after the
text and the index.

Darwin's text is public domain, and so are the five illustrations spot-checked.
Wikisource's own contributions are CC BY-SA; peirce1 set the precedent for
using them.

Not fetched: *Origin*, 6th ed. (14 pages unfinished), *Vegetable Mould* (1881,
proofread once, usable later), *Variation* (not transcribed), *Expression of
the Emotions* (no transcription found).

## Proposed

- One separate book per work, under "Charles Darwin". `genre.ts` already maps
  him to science.
- English, one curated layer (`--single`, ADR 0011), no modernized layer.
- One page system per book: the printed page, cited `p. {ref}`. Descent's is
  labelled Appleton 1875, because its pages need not match the London printing.
- One file per chapter, plus the Introduction and any preface or other
  front matter. Printed contents and indexes are omitted, as
  Leviathan's contents were.
- Chapter summaries printed under the headings are kept as text.
- One converter crate, `darwin_wikisource_to_md`, for all three. It stops on
  any markup it does not know. Run once; after that the Markdown is edited by
  hand.

## Illustrations

No curated text in the repo contains an `<img>` or `<svg>`, so woodcuts need a
new capability: image storage, a figure form that refers to it, and reader
support.

- `darwin1` needs only the diagram of divergence. It can be an inline SVG in a
  `<figure>`, redrawn smaller than the 155 KB Commons file and checked against
  the scan. I still have to confirm the parser, importer and reader pass SVG
  through.
- `darwin2` and `darwin3` wait for the image design, which gets its own plan.

## Order

1. `darwin1`: converter, curated Markdown, review against the scan.
2. `common::darwin1`, parser arm, `.gitignore`, the three scripts, the Job
   manifests, docs.
3. `just struct darwin1`, a sentence-split audit, then an import into a
   throwaway database. No commit.
4. Image design, then `darwin3`, then `darwin2`.

Step 2 touches `packages/common/src/lib.rs` and `Cargo.lock`, which already
carry uncommitted kant0 work, so the two need separating at commit time.
