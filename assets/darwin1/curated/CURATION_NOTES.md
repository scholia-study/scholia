# darwin1 — curation notes

*On the Origin of Species*, the first edition (London: John Murray, 1859). One
curated layer (`md_reviewed`), because the English needs no modernized
companion — see ADR 0011. The Markdown is
**hand-maintained**: it was converted once from the source below and is the
only editorial surface.

## Provenance

English Wikisource's transcription of the 1859 facsimile, one wikitext file per
scanned page, every page of text marked "Validated" (checked by two readers).
`wikisource_revisions.tsv` lists the exact revision of each page.

Darwin died in 1882 and the book was published in 1859, so it is in the public
domain. A faithful transcription of a public-domain text carries no new
copyright.

The text was collated word by word and stop by stop with the OCR of two
Internet Archive copies, `onoriginofspecie1859darw` and
`onoriginspecies00darwa`, and the differences both shared were settled on the
page images of the first. A stretch of some 325 words near p. 198 could be
compared with the first copy only.

## Pagination

`{{{ N }}}` is the page number of the 1859 printing, 1–490. It is derived from
the scan number and checked against every running head the transcribers
recorded; a disagreement aborts the conversion.

## Left out

- the half-title, the printer's imprint, the printed table of contents and the
  index
- running heads, and the drop title with its rule on p. 1
- "[DIAGRAM OF DIVERGENCE OF TAXA]", which is the transcribers' caption for the
  plate and not in the book

The summary under each chapter title is Darwin's and is kept. The title page
was transcribed by hand from the facsimile, without its line breaks.

## Typography

Spaces around em dashes are closed up. The extra space the printing sets before
run-in subheadings is not reproduced. Fractions are written `64/87`. The table
of strata on p. 284 is a figure holding an HTML table.

## The plate

The folded diagram, which is folded in between pp. 117 and 118, is redrawn as an inline SVG from the
lithograph in `onoriginofspecie1859darw` and was checked by laying it over the
scan. It stands before the paragraph that introduces it ("The accompanying
diagram will aid us…", p. 116), so that it does not break a paragraph.

## Emendations

Transcription slips, corrected to the printed reading:

| Page | Transcription | 1859 |
|---|---|---|
| 31 | agriculturalists | agriculturists |
| 40 | noticed—namely that | noticed—namely, that |
| 58 | 6.9, 7.7, 14.3 | 6·9, 7·7, 14·3 |
| 163 | legs of a zebra | legs of the zebra |
| 210–11 | dockplant | dock-plant |
| 311 | widely separated formations | widely separated, formations |
| 324 | latter tertiary stages | later tertiary stages |
| 404 | worldranging | world-ranging |
| 460 | grafted together, but | grafted together; but |

Misprints of 1859, corrected in our text:

| Page | 1859 | Here |
|---|---|---|
| 20 | speceies | species |
| 101 | hemaphrodites | hermaphrodites |
| 249 | conviced | convinced |
| 443 | embyro | embryo |
| 457 | inumerable | innumerable |

All but the first were already corrected, without notice, in the transcription.

## Sentence boundaries

Twelve abbreviations before a capital are escaped (`Alph\. De Candolle`,
`viz\. Cetacea`) so that they end no sentence. One boundary is forced with
`|||`: "with the parent I.", where I is a letter of the diagram (p. 421).
