# kant2 — textual compromises & provenance notes

Deliberate deviations from a perfectly diplomatic edition, recorded so they
aren't mistaken for errors.

## Source orthography (md_reviewed)

- **No long-s (ſ).** PG #49543 normalizes ſ→s, so kant2's "original
  orthography" is period *spelling* (Urtheilskraft, nothwendig, Erkenntniß)
  **without** Fraktur typography.
- **Sperrdruck IS preserved** — the source tags it (`<em class="gesperrt">`).
- **PG transcriber corrections are taken.** Four `<ins>` corrections of
  printer's typos in the PG file (AA 22 *Wirklichkeit*, 35 *rechtfertigen*,
  39 *formalen*, 51 *Nun ist*) are used in their corrected form.
- **One emendation of our own.** AA 24: the PG text reads "in *alten*
  Sätteln gerecht"; both curated layers read *allen* ("in allen Sätteln
  gerecht", at home in every saddle) — the idiom, and the reading the
  Akademie-based translations render.
- **AA editorial apparatus dropped.** Only Kant's own footnotes are kept (18).
  The PG file numbers 19 footnotes; the 19th belongs to the Academy's
  "Anmerkungen" (modern spelling, editorial) and is excluded with them.
- **AA line numbers** (`<span class="ln">`) are dropped (apparatus, not content).
- **Running half-titles dropped.** The printed headers "Der Kritik der
  praktischen Vernunft" (AA 17, AA 149) and "Der Analytik der praktischen
  Vernunft" (before the Zweites Hauptstück) are not text; their page markers
  are kept and attached to the next heading.
- **Blank pages.** AA 18 and 150 carry no marker in the source; they are
  absent from the sequence.

## Labels and structure

- The source prints "§2."; the TOC label normalises it to "§ 2.".
- Inner sub-headings ("Anmerkung.", "Anmerkung I.", "Folgerung.") are plain
  paragraph lines, not headings.
- The Juvenal quotation (`class="poem"`) is rendered as `+ ` lines, each
  wrapped in `_…_`.
- `<hr class="tb">` section breaks inside the text become `---` separators.
- The two tables become `<figure>` blocks; emphasis inside cells uses
  `<em>`/`<i>`/`<b>`, and the table's own heading is the figcaption.

## Reference systems

- `aa_v` (Akademie-Ausgabe Band V, block) and `e1788` (1788 first edition,
  inline) are both extracted from the source's `pb`/`opn` spans.
