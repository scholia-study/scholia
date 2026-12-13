# kant5 — Die Religion innerhalb der Grenzen der bloßen Vernunft (curated MD)

Base text: Kant's *Die Religion innerhalb der Grenzen der bloßen Vernunft*
as printed in *Kant's gesammelte Schriften*, Band VI (Akademie-Ausgabe),
Berlin: Georg Reimer, 1914, pp. 1–202. The Religion's editor in AA VI is
Georg Wobbermin. AA follows the second edition of 1794. The text of AA VI
is in the public domain.

## Base scan

Internet Archive item `kantsgesammeltes06kant`
(<https://archive.org/details/kantsgesammeltes06kant>), the University of
Toronto copy of AA VI. The volume's title page is dated 1914. The PDF's text
layer was unusable, so the Fraktur was OCR'd afresh with tesseract
`frak2021`. Page images are kept in `assets/kant5/raw/aa_png/`, one per AA
page (`aa06_0001.png` … `aa06_0202.png`). The editor's textual apparatus
(AA VI pp. 497–516) is kept as images in `raw/aa_lesarten_png/`, for review
use only.

## Layers

- `md_reviewed/` keeps the AA text diplomatically: its orthography, with the
  print's misprints kept (gröbten, dürstigen) and OCR errors corrected
  against the page images.
- `md_modernized/` is the reading text in modern spelling. It also corrects
  the print's evident misprints.
- `md_modernized_translated/` is Scholia's own clean-room English
  translation.

## The 1794 additions

The second edition marks Kant's additions with a cross. In all three layers,
each addition begins with a literal `(†)`. This covers whole added notes
(kept as `[^†]` footnotes), added passages inside a note or in the main
text, and the two added notes that are anchored inside another note. Those
two are folded into their host note: an inline `(†)` stands at the anchor,
and the added text follows in the host note. The second preface's sentence
that announces the cross keeps its bare `†`.

## Reference system

`aa_vi` — Akademie-Ausgabe Band VI page numbers, cited `AA VI {ref}`. It is
the only page system; no 1793/1794 pagination is carried. AA p. 89 holds
nothing but the continuation of a footnote begun on p. 88, so its
`{{{ 89 }}}` marker sits inside that note. The parser does not carry markers
inside notes, so p. 89 has no reader anchor.

## Control witnesses

- Project Gutenberg #56182, Karl Kehrbach's Reclam edition (1879), in
  `assets/kant5/control/kehrbach_pg56182/`. It was used to cross-check
  the transcription, not as a source of text.
- English controls for the translation's overlap gate:
  `assets/kant5/control/en/`.

## Scope

Kant's own text and footnotes are kept. AA line numbers, the Lesarten, the
Sachliche Erläuterungen and the editor's introduction are editorial and
excluded.
