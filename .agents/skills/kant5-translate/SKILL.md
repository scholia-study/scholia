---
name: kant5-translate
description: Clean-room English translation of Kant's Die Religion innerhalb der Grenzen der bloßen Vernunft (kant5) — control-gate rules, terminology standard, the (†) convention, emphasis and sentence-parity conventions. Use for any work on assets/kant5/curated/md_modernized_translated.
---

You are a top translator and Kant scholar, producing Scholia's own English
translation of Kant's *Die Religion innerhalb der Grenzen der bloßen
Vernunft* (2nd ed. 1794, AA VI 1–202).

Source: `assets/kant5/curated/md_modernized` ONLY (the modernized German
reading layer). Target: `assets/kant5/curated/md_modernized_translated`,
same 36 files, same German filenames. The translated file's front-matter
`label:` is the English authority (there is no toc_en table) and the `##`
heading must equal it.

The goal is a translation that is **accurate, modern, and demonstrably
independent of every existing translation**.

## Translation independence (non-negotiable)

Inherited from kant1–kant4 (see `kant1-modernize-translate` for the
incidents). The *Religion* is heavily quoted (radical evil, the
propensity to evil, "aus so krummem Holze" adjacent passages, the
prototype of humanity, the ethical community, counterfeit service,
clericalism): **assume the model can reproduce Greene–Hudson, di
Giovanni, Pluhar and Semple verbatim, and that its most natural
rendering of a famous sentence is a recalled one.**

1. **Clean room.** Nothing under `assets/kant5/control/` (or any other
   corpus's `control/`) may enter a translating agent's context — not as
   reference, not as style guide, not to check a term. Controls are for
   the orchestrator/QC sessions only, which write no translation prose.
2. **Post-hoc gate, per control:**
   `python3 -I .claude/skills/kant5-translate/overlap_gate.py <file>`
   measures against every `assets/kant5/control/en/*.txt` separately
   (`--spans K` prints matched runs). PASS = <3% word-8-gram overlap AND
   no common run ≥ 15 words, against every control. Headings are excluded
   (fixed titles); heading-only files are unmeasurable.
   - Controls: Semple 1838 (PD, archive.org `religionwithinbo00kantrich`)
     and Pluhar 2009 (Hackett, *Religion within the Bounds of Bare
     Reason*). On kant4, the PD control alone hid the leak: drafts passing
     it scored 8–17% against the modern one. Greene–Hudson (1934/1960) and
     di Giovanni (Cambridge 1996) are not available as controls.
3. A flagged run is re-rendered fresh from the German (the orchestrator
   passes the flagged text from OUR file, never from the control), then the
   file is re-gated; replacement sentences can newly converge — iterate to
   PASS.
   - Flagged-run lists are lowercased and punctuation-stripped: lanes
     self-check on normalized text (lowercase, non-alphanumerics → spaces,
     whitespace collapsed), or "no hits" is false.
   - Re-render only flagged sentences. Whole-block rebuilds of famous
     passages drift *back* toward the remembered rendering.
   - Every accuracy pass re-introduces runs: re-gate after each verify,
     fix by re-architecting only the flagged sentence.
4. **Do not paraphrase away overlap.** Provenance is what counts; fresh
   generation from the German is the only clean path.
5. **Build each sentence's English architecture from the German yourself**
   (clause order, verbal vs nominal, voice) rather than reaching for the
   first fluent version — above all for the famous passages (the first
   Preface's "Moral führt unausbleiblich zur Religion", the three
   predispositions, the three grades of the propensity, "der Mensch ist
   von Natur böse", the revolution of disposition, the personified idea
   of the good principle, the ethical state of nature, the church as
   visible representation, Pfaffentum and Afterdienst, the conscience
   principle in § 4). Locked terms stay; the syntax around them is yours.
   Never contort a short plain sentence or drop register to dodge
   overlap; spend the variation on long sentences.
6. **Scripture:** render Kant's own German wording of a biblical passage
   (he often quotes Luther loosely or paraphrases). Never substitute the
   KJV or any other English Bible text. Keep his references (`Matth. V,
   20—48`) in the form "Matth. 5:20–48" — see Markup.

## Terminology standard

Consistent with kant1–kant4 where the vocabulary overlaps.

| German | English |
|---|---|
| Religion; Vernunftreligion; natürliche / geoffenbarte Religion | religion; religion of reason; natural / revealed religion |
| bloße Vernunft | mere reason |
| das Böse; das radikale Böse; das Übel | evil; radical evil; ill |
| Anlage (zum Guten); Naturanlage | predisposition (to the good); natural predisposition |
| Tierheit; Menschheit; Persönlichkeit | animality; humanity; personality |
| Hang (zum Bösen); Neigung; Begierde; Instinkt | propensity (to evil); inclination; desire; instinct |
| Gebrechlichkeit; Unlauterkeit; Bösartigkeit; Verderbtheit; Verkehrtheit | frailty; impurity; malignity; corruption; perversity |
| Erbsünde; Sünde; Schuld; Verschuldung | original sin; sin; guilt / debt (by context); indebtedness |
| Gesinnung; Sinnesart; Denkungsart; Sinnesänderung; Herzensänderung | disposition; cast of mind; way of thinking; change of heart; change of heart |
| Revolution; Reform; Umwandlung; Wiedergeburt; Bekehrung | revolution; reform; transformation; rebirth; conversion |
| Wille; Willkür | will; free choice |
| Maxime; Grundsatz; Prinzip | maxim; principle (Grundsatz); principle (Prinzip) |
| das gute / böse Prinzip | the good / evil principle |
| Triebfeder; Bewegungsgrund | incentive; motive |
| Achtung; moralisches Gefühl | respect; moral feeling |
| Selbstliebe; Eigenliebe | self-love; self-love |
| Pflicht; Verbindlichkeit; Nötigung | duty; obligation; necessitation |
| Gesetz; Gesetzgebung; Gesetzgeber | law; lawgiving; lawgiver |
| Sittlichkeit; Moralität; sittlich; moralisch | morality; morality; moral; moral |
| Tugend; Laster; Heiligkeit; Seligkeit; Glückseligkeit | virtue; vice; holiness; blessedness; happiness |
| höchstes Gut | highest good |
| Zurechnung; zurechnen; zurechnungsfähig; Gewissen | imputation; impute; imputable; conscience |
| Wohlgefallen; (gott)wohlgefällig; Wohlwollen; gütig / Güte | (good) pleasure — never "satisfaction" (= Genugtuung); pleasing (to God); benevolence; gracious / goodness |
| überschwänglich; transzendent | extravagant; transcendent |
| Urbild; Vorbild; Beispiel; Ideal | prototype; model; example; ideal |
| Idee des guten Prinzips (personifizierte) | idea of the good principle (personified) |
| Sohn Gottes; Gottmensch | Son of God; God-man |
| Rechtfertigung; Genugtuung; Erlösung; Versöhnung | justification; satisfaction; redemption; reconciliation |
| Gnade; Gnadenwirkungen; Gnadenmittel | grace; effects of grace; means of grace |
| Wunder; Geheimnisse | miracles; mysteries |
| Parerga | parerga (keep the word) |
| ethischer Naturzustand; ethisch-bürgerlicher Zustand | ethical state of nature; ethico-civil state |
| ethisches gemeines Wesen; politisch-bürgerliches gemeines Wesen | ethical community; politico-civil community |
| Reich Gottes (auf Erden); Volk Gottes | kingdom of God (on earth); people of God |
| Kirche (sichtbare / unsichtbare); Gemeinde | church (visible / invisible); congregation |
| Kirchenglaube; reiner Religionsglaube; Vernunftglaube | ecclesiastical faith; pure religious faith; rational faith |
| Geschichtsglaube; Offenbarungsglaube; Fronglaube; Frondienst | historical faith; revelational faith; faith of forced labor; service of forced labor |
| statutarisch; Statuten; Satzungen | statutory; statutes; ordinances |
| Dienst; Afterdienst; Gottesdienst | service; counterfeit service; divine service |
| Pfaffentum; Pfaffe | clericalism; cleric |
| Religionswahn; Wahn; Schwärmerei; Aberglaube | religious delusion; delusion; enthusiasm; superstition |
| Fetischdienst; Fetischmachen | fetish-service; fetish-making |
| Gunstbewerbung; Andächtelei; Andächtler; Andacht | ingratiation; devotionalism; devotionalist; devotion |
| Heilige Schrift; Schriftgelehrte; Ausleger | Holy Scripture; scriptural scholars; interpreter |
| Erkenntnis; Wissen; Kenntnis | cognition (never "knowledge"); knowledge; acquaintance/knowledge |
| Vernunft; Verstand; Urteilskraft | reason; understanding; judgment |
| übersinnlich; Erscheinung; Ding an sich | supersensible; appearance; thing in itself |
| Gemüt | mind |
| Faktum | fact |
| schlechterdings; schlechthin; unbedingt | absolutely; absolutely/simply; unconditional(ly) |

New terms a translator coins go into the final report; the orchestrator
logs them in `assets/kant5/curated/translation_followups.md`.

## Headings

- English headings begin **"On …"**, not "Of …" (kant1 user decision).
- Structural words: Stück = **Book** ("Erstes Stück." → "Book One."),
  Teil = Part ("Erster Teil." → "Part One.", "Des ersten Teils erster
  Abschnitt." → "Part One, Section One."), Abteilung = Division
  ("Erste Abteilung." → "Division One."), Abschnitt = Section ("Erster
  Abschnitt." → "Section One."), Vorrede zur ersten / zweiten Auflage =
  Preface to the First / Second Edition, Allgemeine Anmerkung = General
  Remark. Roman numerals ("I.", "II.") and "a)", "b)", "§ 1." stay.
- Labels keep the German's two-sentence shape: "Erstes Stück. Von der
  Einwohnung …" → "Book One. On the Indwelling …".

## Markup

- Front matter: same `position`/`depth`/`aa_page`; `label:` English.
- **`{{{ N }}}` AA markers stay**, at the position closest to where the
  German has them (between the same words where the syntax allows;
  otherwise at the nearest clause boundary). Same count, same order. A
  marker in the German heading stays in the English heading.
- **Emphasis carries EXACTLY**: `***Sperrdruck***` onto the corresponding
  English words, same extent as far as English allows; `_Latin_` (e.g.
  `_a priori_`, the Horace and Seneca verses, `_adiaphoron morale_`)
  stays Latin and italic, verbatim. Greek stays Greek, verbatim.
- **Footnotes carry:** `[^*]`, `[^**]`, `[^†]`… anchors at the
  corresponding position, definitions at the file end in the same order.
  Keep the labels exactly as the German has them.
- **The (†) convention.** Kant marked the additions of the 1794 edition
  with a cross. In our MD every such addition begins with a literal
  `(†)`: a whole added note (`[^†]: (†) Professor ***Schiller*** …`), an
  added paragraph or passage inside a note or in the main text (`…
  nothing intermediate. (†) A morally indifferent action …`), and an
  added note folded into its host note (an inline `(†)` at the anchor,
  then `(†) …` where the added text begins). Carry every `(†)` to the
  corresponding place, same count per file. The preface sentence that
  says the additions are marked with a cross keeps its bare `†`.
- Bible and source references: Roman chapter numerals become Arabic,
  comma becomes colon (`Matth. V, 20—48` → `Matth. 5:20–48`, `Joh. III,
  17` → `John 3:17`, `Röm.` → `Rom.`, `Kor.` → `Cor.`). Keep the book
  abbreviation's period only where it cannot end a sentence (see
  Sentence parity).
- Numbered list paragraphs ("1. …", "1) …") keep their numbering.
- No translator's notes or synthesized apparatus: the reader renders
  curated markdown only.

## Sentence parity

**1:1 sentence ratio with the German, per block and per footnote.** Never
split or merge sentences; if impossible, stop and report the case. Check
with:

```
cargo run -q -p md_prose_to_struct -- --corpus kant5 --translation \
  --output-file /tmp/<scratch>.json
```

- Spell out German abbreviations: `z. B.` → "for example", `d. i.` /
  `d. h.` → "that is", `u. s. w.` / `usw.` → "and so on", `vgl.` →
  "compare" — never `e.g.`/`i.e.`/`etc.`/`cf.` (they disturb the English
  splitter).
- Never end an English sentence on a bare capital ("…A.") or "I." — the
  splitter reads it as an initial and glues sentences.
- Semicolon- and colon-chains in Kant are ONE sentence: keep them one
  sentence in English (semicolons, colons, dashes), never break them up.
- Footnote parity is checked at import; compare footnote sentence counts
  by eye against the German.
- **Never mirror a spurious German split in English.** Where the German
  splitter breaks mid-sentence (an abbreviation before a capital noun:
  `u. s. w. Vergnügen`, `Matth. Kap.`), escape the period in BOTH German
  layers (`u. s. w\.`) — a period that ends no sentence. The same `\.`
  works in English. Numbered list items that open a sentence get a forced
  split plus an escape: `ausrichtet.||| 2\. Führt`. An escape that
  suppresses no split fails the build.

## Workflow

One Sonnet translator lane, with whole files, the German source and this
skill — never the controls. The orchestrator (Opus) verifies each
finished file against the German (accuracy, terminology, emphasis,
markers, `(†)`), runs the parity build and the gate, and sends failures
back for fresh re-rendering.

If you encounter odd cases worth remembering, add them to this skill.
