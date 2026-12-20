# darwin4 — curation notes

*The Foundations of the Origin of Species: Two Essays Written in 1842 and 1844*
by Charles Darwin, edited by Francis Darwin (Cambridge: at the University
Press, 1909). One curated layer (`md_reviewed`), because the English needs no
modernized companion — see ADR 0011. The Markdown is **hand-maintained**:
it was converted once from the source below and is the only editorial surface.

## Provenance

Project Gutenberg's transcription, ebook 22728, which keeps the page numbers,
the notes and the editor's signs of the 1909 printing.

Charles Darwin died in 1882 and Francis Darwin in 1925, and the book was
published in 1909, so it is in the public domain. A faithful transcription of a
public-domain text carries no new copyright.

The text was collated word by word and stop by stop with the OCR of two
Internet Archive copies, `foundatorigin00darwuoft` and
`foundationsofori0000darw`, and the differences were settled on the page images.

## Signs

As printed, and explained on p. xxx:

- `[ ]` encloses words erased in the manuscript. A few square brackets are the
  author's or the editor's own.
- `⟨ ⟩` encloses the editor's insertions. `⟨?⟩` marks a doubtful reading and
  `⟨illegible⟩` a word that could not be read.

## Pagination

`{{{ N }}}` is the page number of the 1909 printing: v, vi and xi–xxx, then
1–255. Pages 54 and 56 are blank and have no marker.

## Notes

The 525 notes are Francis Darwin's, apart from those he marks as the author's.
They are numbered through the whole book; the printing starts again at 1 on each
page. A cross-reference such as "p. 17, note 4" therefore counts the notes on
that page. The text of every such reference is as printed.

Twelve notes run to several paragraphs in print and are run together here,
because a note holds one paragraph: 72, 124, 127, 130, 131, 134, 158, 164, 223,
248, 294, 340.

## Left out

- the half-title, the printed table of contents and the index
- the portrait
- running heads

The title page was transcribed by hand from the facsimile, without its line
breaks.

## Picture

The facsimile of a manuscript page, a plate facing p. 50 in the printing, stands
under the heading "Conclusion", above the paragraph it shows. It was cropped
from the copy `foundatorigin00darwuoft` and is listed in `images.tsv` (ADR 0018).

## Sections

Labels follow the printed table of contents, headings in the text follow the
text. In the sketch of 1842 the opening words of § VI ("§ VI. Let us consider
the absolute state of distribution…", p. 29) are printed as ordinary text and
are kept so.

## Emendations

Misprints of 1909, corrected in our text:

| Page | 1909 | Here |
|---|---|---|
| 130 | simplication | simplification |
| 135 | (differing no more … seed-capsule, | (differing no more … seed-capsule,) |
| 191, note 3 | pp. 498 559 | pp. 498, 559 |
| 232 | The care of rudimentary organs | The case of rudimentary organs |
| 250 | apparant | apparent |

All were already corrected in the transcription.

Transcription slips, corrected to the printed reading:

| Page | Transcription | 1909 |
|---|---|---|
| xvii | my fathers Diary | my father's Diary |
| xxv | in place of the Origin | in place of the *Origin* |
| 5 | animal"s existence | animal's existence |
| 74 | deends | depends |
| 198, note 1 | (*i.e.* the natural grouping of organisms) | ⟨*i.e.* the natural grouping of organisms⟩ |
| 223, note 1 | See p. 42, note 5. | See p. 42, note. |
| 224 | during the *egg* state | during the egg state |

Note 337 breaks off at "the *Origin*, Ed." in the printing too.

## Sentence boundaries

The parser ends no sentence before an opening bracket or after a closing one, so
those boundaries are forced with `|||`. Abbreviations before a capital are
escaped (`vol\. II.`, `Ch\. IV`) so that they end no sentence. The sketch of
1842 was checked by hand; where Darwin's jottings run on without a stop, the
sentence runs on too.
