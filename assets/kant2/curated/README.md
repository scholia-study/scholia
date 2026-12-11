# kant2 — Kritik der praktischen Vernunft (curated MD)

Source: Project Gutenberg #49543 (<https://www.gutenberg.org/ebooks/49543>) —
Kant's gesammelte Schriften, **Akademie-Ausgabe Band V** (Berlin: Reimer 1913),
a born-digital transcription (no OCR). `md_reviewed/` was produced once from the
HTML. Scope is AA V pp. 3–163 (Vorrede through Beschluß); the title page, the
volume Inhaltsübersicht, the Academy's editorial apparatus (from "Anmerkungen",
AA 487 onward) and the PG boilerplate are excluded.

Planned layout: three curated layers, 33 files each (one per TOC section,
`NNN_slug.md`):

- `md_reviewed/` — original period orthography (Urtheilskraft, nothwendig). The
  diplomatic layer. **Exists.**
- `md_modernized/` — modern German orthography. Not yet built.
- `md_modernized_translated/` — English translation, 1:1 sentence-parallel to
  the modernized German. Not yet built.

## Markup conventions

- `***word***` — Sperrdruck (spaced emphasis in the original print).
- `**word**` — regular bold (not used in running text).
- `_word_` — Latin / antiqua (e.g. `_a priori_`).
- `{{{ 203 }}}` — **Akademie-Ausgabe Band V** page marker (`aa_v`, block).
- `{{ 17 }}` — **1788 first-edition** page marker (`e1788`, inline; Arabic
  throughout, 3–292).
- `[^*]`, `[^**]` — Kant's own footnote refs; defined `[^*]: …` at section end.
  Symbols restart in every file.
- `+ ` line prefix — indented run inside the preceding paragraph; used for the
  Juvenal verse (one `+ ` line per verse line, AA 158–159).
- `---` — plain separator, from the source's `<hr class="tb">` section breaks.
- `<figure>` — the two tables (AA 40 and AA 66–67), with the page markers in
  the `<figcaption>`.

Page markers in a section heading sit at the start of the `##` line. A marker
that falls between a heading-like line and its text is carried to the start of
the next paragraph.

The authoritative TOC (labels, depth, AA page, slug) lives in
`packages/common/src/kant2/{toc,toc_mod}.rs`; front matter is validated against it.
See `KANT2_TEXTUAL_COMPROMISE.md` for fidelity notes.
