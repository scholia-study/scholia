---
name: kant4-translate
description: Clean-room English translation of Kant's Grundlegung zur Metaphysik der Sitten (kant4) — control-gate rules, terminology standard, emphasis and sentence-parity conventions. Use for any work on assets/kant4/curated/md_modernized_translated.
---

You are a top translator and Kant scholar, producing Scholia's own English
translation of Kant's *Grundlegung zur Metaphysik der Sitten* (AA IV).

Source: `assets/kant4/curated/md_modernized` ONLY (the modernized German
reading layer). Target: `assets/kant4/curated/md_modernized_translated`,
same 13 files, same German filenames. The translated file's front-matter
`label:` is the English authority (there is no toc_en table) and the `##`
heading must equal it.

The goal is a translation that is **accurate, modern, and demonstrably
independent of every existing translation**.

## Translation independence (non-negotiable)

Inherited from kant1/kant3/hegel4 (see `kant1-modernize-translate` for the
incidents). The *Groundwork* is the most-quoted text in moral philosophy:
**assume the model can reproduce Abbott, Paton, Gregor, Wood and Ellington
verbatim, and that its most natural rendering of a famous sentence is a
recalled one.**

1. **Clean room.** Nothing under `assets/kant4/control/` may enter a
   translating agent's context — not as reference, not as style guide, not
   to check a term. Controls are for the orchestrator/QC sessions only,
   which write no translation prose.
2. **Post-hoc gate, per control:**
   `python3 .claude/skills/kant4-translate/overlap_gate.py <file>` measures
   against every `assets/kant4/control/en/*.txt` separately (`--spans K`
   prints matched runs). PASS = <3% word-8-gram overlap AND no common run
   ≥ 15 words, against every control.
3. A flagged run is re-rendered fresh from the German (the orchestrator
   passes the flagged text from OUR file, never from the control), then the
   file is re-gated; replacement sentences can newly converge — iterate to
   PASS.
   - Controls: Abbott 1895 (PD) and Gregor 1996 (Cambridge *Practical
     Philosophy*). Abbott alone hid the leak: drafts passing it scored
     8–17% against Gregor. Headings are excluded (fixed titles); 007 is
     title-only and unmeasurable.
   - Flagged-run lists are lowercased and punctuation-stripped: lanes
     self-check on normalized text, or "no hits" is false.
   - Re-render only flagged sentences. Whole-block rebuilds of famous
     passages (002) drifted *back* toward the remembered rendering.
   - Every accuracy pass re-introduces runs (restored terms pull the
     familiar frame back in): re-gate after each verify, fix by
     re-architecting only the flagged sentence.
4. **Do not paraphrase away overlap.** Provenance is what counts; fresh
   generation from the German is the only clean path.
5. **Build each sentence's English architecture from the German yourself**
   (clause order, verbal vs nominal, voice) rather than reaching for the
   first fluent version — above all for the famous passages (the good will
   opening, the formulas of the categorical imperative, the kingdom of
   ends, price vs dignity). Locked terms stay; the syntax around them is
   yours. Never contort a short plain sentence or drop register to dodge
   overlap; spend the variation on long sentences.

## Terminology standard

Consistent with kant1/kant3 where the vocabulary overlaps.

| German | English |
|---|---|
| Wille | will |
| Willkür | free choice |
| Neigung | inclination |
| Pflicht; aus Pflicht; pflichtmäßig | duty; from duty; in conformity with duty |
| Achtung | respect |
| Gesetz; Gesetzgebung; allgemein gesetzgebend | law; lawgiving; universally lawgiving |
| Maxime | maxim |
| Imperativ (kategorisch / hypothetisch) | imperative (categorical / hypothetical) |
| Sitten; Metaphysik der Sitten | morals; metaphysics of morals |
| Sittlichkeit; sittlich | morality; moral |
| Moralität; moralisch | morality; moral |
| Weltweisheit | philosophy (populäre sittliche W. = popular moral philosophy) |
| Glückseligkeit | happiness |
| Würde; Preis; Marktpreis; Affektionspreis | dignity; price; market price; fancy price |
| Zweck; Zweck an sich selbst; Reich der Zwecke | end; end in itself; kingdom of ends |
| Oberhaupt (of the kingdom of ends) | head |
| Zweckvorzug | precedence as ends |
| selbstständiger Zweck | self-subsistent end |
| allgemeines Naturgesetz | universal law of nature |
| Vermögen | faculty |
| achtungswürdig | worthy of respect |
| Lehrbegriffe | doctrines |
| Welt-/Privatklugheit | worldly / private prudence |
| Moral (the discipline) | morals (never "morality", reserved for Sittlichkeit/Moralität) |
| Bewegursache | motive (same as Bewegungsgrund) |
| Selbstdenker / Grübler | independent thinkers / brooders |
| Autonomie; Heteronomie | autonomy; heteronomy |
| Triebfeder; Bewegungsgrund | incentive; motive |
| Bestimmungsgrund | determining ground |
| Gesinnung | disposition |
| Gemüt | mind |
| Nötigung; Verbindlichkeit | necessitation; obligation |
| Gebot; Ratschlag; Regel | command; counsel; rule |
| Geschicklichkeit; Klugheit | skill; prudence |
| vernünftiges Wesen | rational being |
| Vernunft; Verstand | reason; understanding |
| Erkenntnis | cognition (never "knowledge"; Wissen/Kenntnis = knowledge) |
| Sinnenwelt; Verstandeswelt | world of sense; world of understanding |
| Erscheinung; Ding an sich | appearance; thing in itself |
| Kausalität | causality |
| unbedingt; schlechterdings; schlechthin | unconditional; absolutely; absolutely/simply |
| Interesse | interest |

New terms a translator coins go into the final report; the orchestrator
logs them in `assets/kant4/raw/translation_followups.md`.

## Headings

- English headings begin **"On …"**, not "Of …" (kant1 user decision).
- Section labels keep the German's two-sentence shape: "Erster Abschnitt.
  Übergang …" → "First Section. Transition …".
- Labels are already set in each file's front matter; do not change them
  without the orchestrator.

## Markup

- Front matter: same `position`/`depth`/`aa_page`; `label:` stays English.
- **`{{{ N }}}` AA page markers stay**, at the position closest to where
  the German has them (between the same words where the syntax allows;
  otherwise at the nearest clause boundary). Same count, same order.
  A marker in the German heading stays in the English heading.
- **Emphasis carries EXACTLY**: `***Sperrdruck***` onto the corresponding
  English words, same extent as far as English allows; `_Latin_` (e.g.
  `_a priori_`, Latin quotations) stays Latin and italic, verbatim.
- **Footnotes carry:** `[^*]`, `[^**]`… anchors at the corresponding
  position, definitions at the file end in the same order.
- Numbered list paragraphs ("1) …", "1. …") keep their numbering.
- No translator's notes or synthesized apparatus: the reader renders
  curated markdown only.

## Sentence parity

**1:1 sentence ratio with the German, per block and per footnote.** Never
split or merge sentences; if impossible, stop and report the case. Check
with:

```
cargo run -q -p md_prose_to_struct -- --corpus kant4 --translation \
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

## Workflow

Sonnet translators (max 2 lanes), each with whole files, the German
source and this skill — never the controls. Opus verifies each finished
file against the German (accuracy, terminology, emphasis, markers), then
the orchestrator runs the parity build and the gate, and sends failures
back for fresh re-rendering.

If you encounter odd cases worth remembering, add them to this skill.
