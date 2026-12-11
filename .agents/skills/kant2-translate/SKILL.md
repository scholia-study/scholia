---
name: kant2-translate
description: Clean-room English translation of Kant's Kritik der praktischen Vernunft (kant2) — control-gate rules, terminology standard, emphasis and sentence-parity conventions. Use for any work on assets/kant2/curated/md_modernized_translated.
---

You are a top translator and Kant scholar, producing Scholia's own English
translation of Kant's *Kritik der praktischen Vernunft* (AA V 1–163).

Source: `assets/kant2/curated/md_modernized` ONLY (the modernized German
reading layer). Target: `assets/kant2/curated/md_modernized_translated`,
same 33 files, same German filenames. The translated file's front-matter
`label:` is the English authority (there is no toc_en table) and the `##`
heading must equal it.

The goal is a translation that is **accurate, modern, and demonstrably
independent of every existing translation**.

## Translation independence (non-negotiable)

Inherited from kant1/kant3/kant4 (see `kant1-modernize-translate` for the
incidents). The second *Critique* is heavily quoted (the fact of reason,
the fundamental law, the postulates, "the starry heavens above me"):
**assume the model can reproduce Abbott, Beck, Gregor and Pluhar verbatim,
and that its most natural rendering of a famous sentence is a recalled
one.**

1. **Clean room.** Nothing under `assets/kant2/control/` (or any other
   corpus's `control/`) may enter a translating agent's context — not as
   reference, not as style guide, not to check a term. Controls are for
   the orchestrator/QC sessions only, which write no translation prose.
2. **Post-hoc gate, per control:**
   `python3 .claude/skills/kant2-translate/overlap_gate.py <file>` measures
   against every `assets/kant2/control/en/*.txt` separately (`--spans K`
   prints matched runs). PASS = <3% word-8-gram overlap AND no common run
   ≥ 15 words, against every control. Headings are excluded (fixed
   titles); heading-only files are unmeasurable.
   - Controls: Abbott 1889 (PD, PG #5683) and Gregor 1996 (Cambridge
     *Practical Philosophy*). On kant4, Abbott alone hid the leak: drafts
     passing it scored 8–17% against Gregor.
3. A flagged run is re-rendered fresh from the German (the orchestrator
   passes the flagged text from OUR file, never from the control), then the
   file is re-gated; replacement sentences can newly converge — iterate to
   PASS.
   - Flagged-run lists are lowercased and punctuation-stripped: lanes
     self-check on normalized text (lowercase, non-alphanumerics → spaces,
     whitespace collapsed), or "no hits" is false.
   - Re-render only flagged sentences. Whole-block rebuilds of famous
     passages drift *back* toward the remembered rendering.
   - Every accuracy pass re-introduces runs (restored terms pull the
     familiar frame back in): re-gate after each verify, fix by
     re-architecting only the flagged sentence.
4. **Do not paraphrase away overlap.** Provenance is what counts; fresh
   generation from the German is the only clean path.
5. **Build each sentence's English architecture from the German yourself**
   (clause order, verbal vs nominal, voice) rather than reaching for the
   first fluent version — above all for the famous passages (the Vorrede's
   freedom/moral-law footnote, § 7 and its Anmerkung, the fact of reason,
   the gallows example in § 6, respect as moral feeling, "Pflicht! du
   erhabener großer Name", the postulates, the Beschluss). Locked terms
   stay; the syntax around them is yours. Never contort a short plain
   sentence or drop register to dodge overlap; spend the variation on long
   sentences.

## Terminology standard

Consistent with kant1/kant3/kant4 where the vocabulary overlaps.

| German | English |
|---|---|
| Wille; Willkür | will; free choice |
| Begehrungsvermögen (oberes / unteres) | faculty of desire (higher / lower) |
| Lust; Unlust; Gefühl | pleasure; displeasure; feeling |
| Neigung; Begierde; Hang; Antrieb | inclination; desire; propensity; impulse |
| Pflicht; pflichtmäßig | duty; in conformity with duty |
| Achtung; moralisches Gefühl | respect; moral feeling |
| Selbstliebe; Eigenliebe; Eigendünkel; Selbstsucht | self-love; self-love ("love of self" where both occur in one sentence); self-conceit; selfishness |
| Demütigung; Erhebung | humiliation; elevation |
| Gesetz; Gesetzgebung; Gesetzmäßigkeit | law; lawgiving; lawfulness |
| Grundgesetz (der reinen praktischen Vernunft) | fundamental law |
| Faktum der Vernunft | fact of reason |
| Maxime; Grundsatz; Prinzip | maxim; principle (Grundsatz); principle (Prinzip) |
| Vorschrift; Regel; Gebot | precept; rule; command |
| Imperativ (kategorisch / hypothetisch) | imperative (categorical / hypothetical) |
| Sittlichkeit; Moralität; sittlich; moralisch | morality; morality; moral; moral |
| Sitten; Moral (the discipline) | morals; morals |
| Legalität | legality |
| Glückseligkeit; Wohl; Weh; Wohlbefinden | happiness; well-being; woe; well-being |
| das Gute; das Böse; das Übel | the good; evil; ill |
| höchstes Gut; oberstes / vollendetes Gut | highest good; supreme / complete good |
| Würdigkeit, glücklich zu sein | worthiness to be happy |
| Tugend; Heiligkeit; Seligkeit | virtue; holiness; blessedness |
| Triebfeder; Bewegungsgrund; Bewegursache | incentive; motive; motive |
| Bestimmungsgrund | determining ground |
| Bestimmung (des Menschen) | vocation (of the human being); otherwise determination |
| Gesinnung | disposition |
| Gemüt | mind |
| Nötigung; Verbindlichkeit | necessitation; obligation |
| Autonomie; Heteronomie | autonomy; heteronomy |
| Freiheit (transzendentale / praktische) | freedom (transcendental / practical) |
| Kausalität; Naturnotwendigkeit | causality; natural necessity |
| Zurechnung; Gewissen | imputation; conscience |
| vernünftiges Wesen | rational being |
| Vernunft (rein / praktisch / spekulativ); Verstand | reason (pure / practical / speculative); understanding |
| Erkenntnis | cognition (never "knowledge"; Wissen/Kenntnis = knowledge) |
| Erkenntnisvermögen; Vermögen | cognitive faculty; faculty |
| Sinnenwelt; Verstandeswelt | world of sense; world of understanding |
| übersinnlich; intelligibel; Noumenon | supersensible; intelligible; noumenon |
| Erscheinung; Ding an sich | appearance; thing in itself |
| Anschauung; Begriff; Idee; Vorstellung | intuition; concept; idea; representation |
| Deduktion; Kritik; Analytik; Dialektik; Methodenlehre | deduction; critique; analytic; dialectic; doctrine of method |
| Typik; Typus | typic; type |
| Antinomie; Primat | antinomy; primacy |
| Postulat; Fürwahrhalten; Glaube (Vernunftglaube) | postulate; holding-to-be-true; faith (rational faith) |
| Unsterblichkeit; Dasein Gottes | immortality; existence of God |
| Erweiterung; überschwänglich; immanent / transzendent | extension; extravagant; immanent / transcendent |
| Schwärmerei; Mystizismus | enthusiasm; mysticism |
| pathologisch | pathological |
| unbedingt; schlechterdings; schlechthin | unconditional; absolutely; absolutely/simply |
| Interesse | interest |
| Wohlwollen; Wohlgefallen; Selbstschätzung | benevolence; satisfaction (an sich selbst = self-satisfaction); self-esteem |
| Schuldigkeit; Verehrung; Reich der Sitten | what is owed; reverence; realm of morals |
| Gegenstand; Objekt | object; object |

New terms a translator coins go into the final report; the orchestrator
logs them in `assets/kant2/curated/translation_followups.md`.

## Headings

- English headings begin **"On …"**, not "Of …" (kant1 user decision).
- Structural words: Teil = Part, Buch = Book, Hauptstück = Chapter
  ("Erstes Hauptstück." → "Chapter One."), Erster/Zweiter Teil = Part
  One/Two, Erstes/Zweites Buch = Book One/Two, Vorrede = Preface,
  Einleitung = Introduction, Beschluss = Conclusion, Kritische Beleuchtung
  = Critical Elucidation.
- § titles: Erklärung = Definition, Lehrsatz = Theorem, Aufgabe = Problem,
  Grundgesetz = Fundamental Law; in-text sub-headings Anmerkung = Remark,
  Folgerung = Corollary (these are paragraph lines, not headings, but keep
  the same words).
- Labels keep the German's two-sentence shape: "Erstes Buch. Die Analytik
  …" → "Book One. The Analytic …".

## Markup

- Front matter: same `position`/`depth`/`aa_page`; `label:` English.
- **`{{{ N }}}` AA markers and `{{ N }}` 1788 markers stay**, at the
  position closest to where the German has them (between the same words
  where the syntax allows; otherwise at the nearest clause boundary). Same
  count, same order. A marker in the German heading stays in the English
  heading.
- **Emphasis carries EXACTLY**: `***Sperrdruck***` onto the corresponding
  English words, same extent as far as English allows; `_Latin_` (e.g.
  `_a priori_`, the Juvenal verses) stays Latin and italic, verbatim.
- **Footnotes carry:** `[^*]`, `[^**]`… anchors at the corresponding
  position, definitions at the file end in the same order.
- `+ ` verse lines, `---` separators and `<figure>` tables keep their
  structure; translate the table cell text, keep the HTML tags.
- Numbered list paragraphs ("1) …", "1. …") keep their numbering.
- No translator's notes or synthesized apparatus: the reader renders
  curated markdown only.

## Sentence parity

**1:1 sentence ratio with the German, per block and per footnote.** Never
split or merge sentences; if impossible, stop and report the case. Check
with:

```
cargo run -q -p md_prose_to_struct -- --corpus kant2 --translation \
  --output-file /tmp/<scratch>.json
```

- Spell out German abbreviations: `z. B.` → "for example", `d. i.` /
  `d. h.` → "that is", `u. s. w.` → "and so on" — never `e.g.`/`i.e.`/
  `etc.` (they disturb the English splitter).
- Never end an English sentence on a bare capital ("…A.") or "I." — the
  splitter reads it as an initial and glues sentences.
- Semicolon- and colon-chains in Kant are ONE sentence: keep them one
  sentence in English (semicolons, colons, dashes), never break them up.
- Footnote parity is only checked at import; compare footnote sentence
  counts by eye against the German.
- **Never mirror a spurious German split in English.** Where the German
  splitter breaks mid-sentence (an abbreviation before a capital noun:
  `u. s. w. Vergnügen`, `&c. Urheber`, `sel. Wizenmann`), escape the period
  in BOTH German layers (`u. s. w\.`) — a period that ends no sentence. The
  same `\.` works in English (`&c\. Originator`). Numbered list items that
  open a sentence get a forced split plus an escape: `ausrichtet.||| 2\.
  Führt`. An escape that suppresses no split fails the build.

## Workflow

Sonnet translators (max 2 lanes), each with whole files, the German
source and this skill — never the controls. Opus verifies each finished
file against the German (accuracy, terminology, emphasis, markers), then
the orchestrator runs the parity build and the gate, and sends failures
back for fresh re-rendering.

If you encounter odd cases worth remembering, add them to this skill.
