# darwin2 — curation notes

*The Descent of Man, and Selection in Relation to Sex*, second edition,
revised and augmented (New York: D. Appleton and Company, 1875), the American
printing of the 1874 London second edition. One curated layer
(`md_reviewed`), because the English needs no modernized companion — see ADR
0011. The Markdown is **hand-maintained**: it was converted once from the
source below and is the only editorial surface.

## Provenance

English Wikisource's transcription of `Descent of Man 1875.djvu`, one wikitext
file per scanned page, every page of text marked "Validated" (checked by two
readers). `wikisource_revisions.tsv` lists the exact revision of each page.

Darwin died in 1882 and the book was published in 1875, so it is in the public
domain. A faithful transcription of a public-domain text carries no new
copyright.

The transcription departs from its own scan far more often than its
"Validated" status suggests: spellings flip (civilised/civilized,
shewn/shown), words are dropped or changed ("impassable" for the printed
"impossible", "show how easily" for "shew how easily"), and names are misread.
So the whole text, notes included, was collated word by word with a machine
reading of the Internet Archive copy `descentofmansele00indarw`, the copy the
transcription was made from, and every difference was settled on the page
images. The notes, printed in two columns, were read a column at a time. The
readings that changed are listed under Emendations.

## Pagination

`{{{ N }}}` is the page number of the 1875 printing: v–vi for the preface, then
1–619. The notes are numbered through the whole book; the printing numbers
them afresh in each chapter.

## Left out

- the half-title, the printer's imprint, the table of contents, the list of
  illustrations and the index
- running heads and signatures

The summary under each chapter title is Darwin's and is kept.

## Typography

Spaces around em dashes are closed up and quotation marks are straight. The
notes, set in two columns in the printing, are single notes here. On p. 589
the printing calls one note twice ("Sir. J. Lubbock accounts⁶ … According to
Sir J. Lubbock,⁶"); the note hangs on the first call, and the second keeps its
number in the text. The verse quoted from Theognis in the note on p. 29 keeps
its line breaks. The superscript ones in "A¹, B¹" on the ocellus diagrams
(Chapter XIV) are plain characters, not note calls.

## Pictures

The 78 numbered figures are listed in `images.tsv` (ADR 0018), all cropped from
`descentofmansele00indarw`. Figs. 6 and 7 share a block in the printing and are
separate figures here. A figure that interrupts a paragraph in the printing
stands after that paragraph, with its printed caption and number; the alt
text describes the drawing.

The two unnumbered tables, the census returns of the Maori and Tasmanians
(p. 186) and the proportions of the sexes in Lepidoptera (p. 253), are figures
holding an HTML table; the reader numbers them Table 79 and Table 80, after
the last printed figure.

## Emendations

The printing's own misprints stand: "spread more widely that any other"
(p. 48), "for it own sake" (p. 93), "could be be added" (p. 174), "it with is
these" (p. 208), "larvæ of ail sizes" (p. 254), "higher it the numbers"
(p. 258), "sides of of the body" (p. 268), "lower figure. corresponding" (Fig. 44,
p. 378) and "Sir. J. Lubbock" (four times, pp. 587–593).

Transcription slips, corrected to the printed reading:

| Page | Transcription | 1875 |
|---|---|---|
| 3 | Species' (fisrt | Species' (first |
| 7 | tests | tastes |
| 11 | Professor | Prof. |
| 12 | or | nor |
| 13 | upward | upwards |
| 14 | satified | satisfied |
| 16 | microcephalus | microcephalous |
| 18 | a | the |
| 25 | variation | variations |
| 29 | effected | affected |
| 29 | *(missing)* | also |
| 30 | chaps. | chap. |
| 33 | civilized | civilised |
| 35 | *(missing)* | the |
| 36 | gambolling | gamboling |
| 36 | imbeciles | imbecile |
| 45 | hardships, | hardship, |
| 45 | Animals of Rural Bengal | Annals of Rural Bengal |
| 47 | migration, | migrations, |
| 50 | *(missing)* | the |
| 54 | become | became |
| 55 | shew | show |
| 58 | vertabræ, | vertebræ, |
| 71 | shew | show |
| 72 | this | his |
| 78 | endeavor | endeavour |
| 79 | doubt | doubts |
| 80 | he | be |
| 88 | impassable | impossible |
| 99 | popular question | population question |
| 99 | fulfillment | fulfilment |
| 103 | showed | shewed |
| 103 | *(missing)* | large |
| 112 | an | a |
| 117 | civilised | civilized |
| 131 | praises | praise |
| 138 | borne | born |
| 140 | *(missing)* | always |
| 140 | *(missing)* | the |
| 150 | organization | organisation |
| 154 | *(missing)* | such |
| 155 | progenitors | progenitor |
| 155 | the | this |
| 156 | Lemuridaæ | Lemuridæ |
| 158 | *(missing)* | evidently |
| 160 | *(missing)* | the |
| 163 | *(missing)* | the |
| 173 | Polynesians | Polynesian |
| 175 | include | includes |
| 176 | *(missing)* | as |
| 177 | shown | shewn |
| 178 | shown | shewn |
| 178 | stock | stocks |
| 180 | where | when |
| 187 | Englishmen | Englishman |
| 189 | *(missing)* | see |
| 192 | *(missing)* | must |
| 196 | extraordinary | extraordinarily |
| 197 | civilized | civilised |
| 197 | ed. | edit. |
| 198 | of | in |
| 198 | *(missing)* | the |
| 199 | *(missing)* | the |
| 200 | on | in |
| 200 | tends | extends |
| 202 | Cereopithecus, | Cercopithecus, |
| 205 | Cynomorphia; | Cynomorpha; |
| 205 | show | shew |
| 208 | defense | defence |
| 211 | breeds | breed |
| 212 | selections | selection |
| 215 | proportions | proportion |
| 215 | two | few |
| 217 | present | presents |
| 219 | know, | known, |
| 219 | *(missing)* | the |
| 220 | neighborhood, | neighbourhood, |
| 225 | Agelæus | Agelœus |
| 225 | brightly | highly |
| 232 | *(missing)* | as |
| 239 | beside | besides |
| 240 | fired. | fixed. |
| 241 | later | late |
| 241 | *(missing)* | to |
| 243 | Reports | Report |
| 245 | determine | determines |
| 248 | ed. | edit. |
| 250 | affords | afford |
| 250 | informs | informed |
| 252 | Mr. | M. |
| 252 | endeavored | endeavoured |
| 252 | to | in |
| 253 | unusal | unusual |
| 261 | Giard | Girard |
| 261 | jelly-fish, | jelly-fishes, |
| 261 | pelagis | pelagic |
| 262 | classes | class |
| 266 | (see figs. | (figs. |
| 270 | a | the |
| 274 | membraneous | membranous |
| 275 | Multillidæ; | Mutillidæ; |
| 276 | Dysticus, | Dytiscus, |
| 276 | females | female |
| 276 | *(missing)* | the |
| 279 | Fosseres, | Fossores, |
| 279 | organised | organized |
| 280 | *(missing)* | for |
| 281 | is | are |
| 282 | begun, | began, |
| 284 | shown | shewn |
| 285 | Bates), | Bates). |
| 288 | of | in |
| 294 | *(missing)* | may |
| 297 | cantori | cantori. |
| 297 | for | from |
| 298 | female, | female. |
| 300 | females | female |
| 301 | as | at |
| 309 | Thns | Thus |
| 319 | childrenæ | childrenœ |
| 338 | Chimæra | Chimœra |
| 348 | crisatus | cristatus |
| 348 | puncatus | punctatus |
| 355 | Stoddartii. | Stoddartii |
| 357 | Jtm. | Jan. |
| 371 | form "corroboying | form "corroborying |
| 372 | Audubon, ibid. | Audubon. ibid. |
| 376 | {Scolopax | (Scolopax |
| 381 | phasiamellus | phasianellus |
| 384 | {Sypheotides | (Sypheotides |
| 390 | pagnax | pugnax |
| 405 | ther | their |
| 415 | eases, | cases, |
| 419 | Selater | Sclater |
| 429 | *(missing)* | A¹, B¹ legend lines |
| 433 | feathery | feathers |
| 438 | *(missing)* | b, d legend lines |
| 442 | leathers | feathers |
| 454 | Home | Horne |
| 458 | validas | validus |
| 461 | javenicus | javanicus |
| 461 | tile | the |
| 475 | Gallinaceae. | Gallinaceæ. |
| 483 | sparroow | sparrow |
| 484 | male, | males, |
| 488 | fake | take |
| 501 | pirimigenius | primigenius |
| 519 | Fig 66. | Fig. 66. |
| 520 | Soc' 1869 | Soc.' 1869 |
| 521 | Soc' 1869 | Soc.' 1869 |
| 528 | E. | R. |
| 529 | Antelope | Antilope |
| 529 | pieta | picta |
| 531 | trugelaphus | tragelaphus |
| 543 | Strepciceros | Strepsiceros |
| 546 | daring | during |
| 547 | Hyemoschus | Hyomoschus |
| 547 | Hyemoschus, | Hyomoschus, |
| 550 | Fig 73. | Fig. 73. |
| 558 | Hylohates | Hylobates |
| 589 | farther | further |
| 607 | *(missing)* | are |
| 618 | parity | party |
| 619 | indedible | indelible |

## Sentence boundaries

Abbreviations in the citations are escaped (`Proc\. Zoolog\. Soc.`,
`Nat\. Hist.`) so that they end no sentence before a capital.
