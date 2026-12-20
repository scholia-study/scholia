---
name: kant0-translate
description: Modernising the first edition (A, 1781) of Kant's Critique of Pure Reason (kant0) and, from that, its clean-room English translation — reuse of kant1's sentences, the print-first rule, misprints, emphasis and parity. Use for any work on assets/kant0/curated/md_modernized or md_modernized_translated.
---

# kant0: the A edition of the Critique of Pure Reason

`assets/kant0/curated/md_reviewed` is the 1781 text as printed. `md_modernized` is the German reading
text. `alignment/alignment.tsv` says for each sentence how it relates to kant1 (the B edition):

| class | German | 
|---|---|
| same | kant1's modernised sentence, with A's emphasis, punctuation, paragraphs and page markers |
| near | revise kant1's modernised sentence to say what A prints |
| new | modernise from A |

## Modernising

Change spelling, not wording. A reader comparing the result with the 1781 print must find the same
words in the same order.

**Change:** spelling (Erkentniß → Erkenntnis, seyn → sein, iederzeit → jederzeit, Principien →
Prinzipien, Critik → Kritik), old word forms (kömmt, fodern → fordern, denn → dann where it means
"then", vor → für where it means "for", sahe → sah, zween → zwei), inflections kant1 modernises (andern → anderen),
words now written together (so fern → sofern, eben so → ebenso, fest stehen → feststehen) or apart
(schlechthinnothwendig → schlechthin notwendig), -ism → -ismus. `spelling_pairs.tsv`,
`spelling_pairs_multiword.tsv` and `spelling_spacing.tsv` are the checked list. For anything not listed,
see how `assets/kant1/curated/md_modernized` writes it (`grep -rn`).

Endings are the commonest thing missed: A writes strong endings after an article or pronoun (alle ihre
helle Farben, die eigentliche Kenner, jene vorgebliche …), plural dieienige, and Geschäfte for the
singular. Search every file for "alle", "diese", "jene", "beide", "andere" and the possessives followed by an
adjective in -e (alle empirische Gesetze → empirischen, diese subjektive Bedingungen → subjektiven).
Write hellen, eigentlichen, vorgeblichen, diejenigen, Geschäft.

"seyn" as a plural verb: "sind" in a plain statement, also in a relative clause (A 99 "Vorstellungen, die
nicht empirisch sind"); "seien" only in reported speech, an indirect question or after "dass" where Kant's
other verbs there are subjunctive.

Spell transzendental with one s; only the abbreviation is "transsz.". "einiger" meaning "single" → einziger
(A 117 n. "in einem einigen Selbstbewusstsein"). Adjectives used as nouns take a capital (etwas ganz
Zufälliges, aus dem Bisherigen), but "meiner selbst" doesn't.

A breath comma can also change the sense: A 122 "alle Erscheinungen, so ins Gemüt kommen …, dass" reads like
a relative clause, so the comma goes. If the last sentence of a section has no full stop, add it and report it.

Also: "ein denkend Wesen" → denkendes, "kein ander" → anderes, "unser äußere Sinn" → äußerer, "vieler
handelnden Dinge" → handelnder, genitive "des Gedanken" → Gedankens, Umwandelung → Umwandlung, intelligibel
without the extra e, ohnerachtet → unerachtet, Ohngefähr → Ungefähr, Eräugnis (die) → Ereignis (das), in geheim → insgeheim, so genannt → sogenannt, objektivgültig → objektiv gültig.
Substantialität with t. "gehört vor den inneren Sinn" keeps "vor" (falls under); so does "vor" meaning
"prior to" (A 118, A 365).

Watch words that are apart for a reason: "wenn es nicht so gar deutlich" means "so very", not "sogar".

**Keep:** every word that is still German, even if dated (imgleichen, anheischig, mithin, dawider,
gemeiniglich, obzwar); word order; mood and tense (müsse stays müsse); number and case. "u. s. w." stays;
ꝛc. becomes "etc.". _a priori_, _in concreto_ and other Latin stay as printed.

**The print decides.** Where kant1's modernised text changed a word that both A and B print (Gegenstände →
Objekte, müsse → müsste, suchte → sucht), write what A prints. Exception: the old word would mislead a
modern reader (einiger meaning "only" → einziger). List each such place in your report.

**Same to carry over exactly**
- Sentences: one for one, no joining or splitting. Keep a full stop, question mark or colon where it is.
  `;` and `:` inside a sentence stay.
- Commas: A's, but drop a comma that only marks a breath and would be wrong today (between subject and
  verb, or before `als` / `wie` in a comparison without its own verb: "mehr gereizt als befriedigt"), and
  add one modern German requires before a clause. Nothing else in the punctuation changes.
- A printed comma before a bracket goes behind the bracket if the sentence needs it, otherwise it goes:
  "sind, (im Begriffe) um" → "sind (im Begriffe), um".
- Write together: zueinander, miteinander, voneinander, außereinander, irgendein. Keep the umlaut in zuvörderst.
- Old long forms become today's: darnach → danach, hielte (plain past) → hielt, darthun → dartun, ohne Sinnen → ohne Sinne, darinnen, worinnen → darin, worin; dahero → daher; selbsten → selbst;
  zween → zwei; denen Dingen → den Dingen; schlüßlich → schließlich; "unserer Seelen" (one soul) → Seele.
- "die erstere / letztere / zweite" with a plural verb → "die ersteren / letzteren / zweiten".
- `d. i.` has a comma before it.
- Printed abbreviations of ordinary words are written out: "empir. Grundsätze" → empirische Grundsätze. Plural "Axiomen" → Axiome.
- "Transscendent. Deduction" and the like are written out (transzendentale Deduktion); the original layer marks the
  stop as `\.`, so the sentence count holds. If another abbreviation breaks the count, report it; don't work round it.
- ausdruckt, ausgedruckt → ausdrückt, ausgedrückt; verschreibt (a method) → vorschreibt; "bei Hand" → "bei der Hand";
  nachahmete → nachahmte. Latin: judicium with j, ubi with u, ae for æ; "quid iuris" as in kant1.
- Old dative after `nichts` / `etwas` takes -em: "mit nichts Fremdartigem". `zum voraus` is lowercase.
- Emphasis: `***Sperrdruck***`, `**bold**`, `_Latin_`, on the same words as in A, also where kant1 differs.
- Paragraphs, headings, footnotes `[^*]`, figures, `{{{ N }}}` at the same place between words. A marker
  stands after a comma or full stop, never before it.
- Front matter: modernise `label`; every other field unchanged. The `##` heading follows the label's
  spelling but keeps the heading's own words. File name: the same as in `md_reviewed`.

**Editorial brackets** `[em]` show letters supplied by the transcribers. Remove the brackets, keep the letters.

**Misprints.** `errata.tsv` (sic → corr) and the `misprint` rows of `source_doubts.tsv` are corrected here
and left alone in `md_reviewed`. The lists are not complete: read for sense. If a word is plainly damaged
(`a weiſen` for abweiſen), correct it and list it in your report with page, reading, correction and reason.
Put the corrected word
back into its sentence and read the whole sentence: A 405 "ein allgemeiner Satz, ocr vor alle denkende Wesen
gelte" is "der", not "oder", because "gelte" needs a subject. If you are not sure, keep the print and list it as a question. Never mend Kant's argument yourself.

**Grammar slips.** Plain slips of agreement (verb number, case ending, gender of a pronoun or article) are
corrected here and stay as printed in `md_reviewed`. List each one in the report: page, as printed, as
corrected. If it may be Kant's older usage, leave it and list it.

**Emendations.** Where the printed word is a real word but editors read another because the sense needs it,
keep the print and list it as a question; the user decides. An approved one is corrected here only, for
example A XIX fehlen → helfen ("die Hilfsmittel der Deutlichkeit helfen zwar in Teilen").

`emendations.tsv` is the record of every grammar slip and emendation, in modern spelling. The
orchestrator writes it. Its `stop` rows are full stops the print dropped; the converter supplies those in
`md_reviewed` too (`MISSING_STOPS`), so that both layers keep the same sentences.

## Reporting

Give: files done; misprints corrected that were on no list; places where you departed from kant1's
modernised wording; questions. Quote the words, with the page.

## Sentence parity between the German layers

`md_reviewed` and `md_modernized` must have the same sentences, block by block and in the footnotes.
`cargo run -q -p md_prose_to_struct -- --corpus kant0 --output-file <scratch>.json` refuses a body block
that differs, but **does not compare footnote counts**: `assemble.py check` does. A stop the transcribers supplied in
brackets (`[.]`) ends no sentence for the splitter; where it should, the converter adds `|||`.

## Translating into English

You are a top translator and Kant scholar making Scholia's own translation. Translate from
`assets/kant0/curated/md_modernized` only, into `md_modernized_translated`, same file names.
Accurate, modern, and independent of every existing translation.

### Independence (non-negotiable)

1. Never open anything under any `assets/*/control/` or `assets/kant1/raw/`, and don't look a translation
   up. Only the orchestrator runs `overlap_gate.py`, and it writes no translation prose.
2. Render the German in its own order and as plainly as it allows.
3. Gate: 5 % shared 8-word sequences is the hard limit for a file. From 3 %, or at a shared run of 15 words, the
   orchestrator looks at the passages. Some agreement is unavoidable: fixed terms, formulas, lists and short plain
   sentences stay.
4. Never twist Kant's language to escape a match. Reword a flagged passage only where an equally natural and
   accurate wording exists, and by recasting the clause, not by swapping synonyms. If there is none, keep it and say so.

### Worksheets

`translate.py sheet DIR 008-013` writes one worksheet `DIR/NNN.txt` per file, with one record per sentence:

- `ready` — A's words, emphasis and markers are kant1's; the English is already taken over. Read it for context.
- `new` — translate `DE`, in the manner of the Preface (file 003).
- anything else — `B` is kant1's English for this sentence. `WORDS (B → A)` lists where A's German differs. Change
  the English only as far as needed: for a word that changes the sense (`near`), to place A's page marker
  (`markers`; kant1's own are already removed), to put the emphasis on A's words (`emphasis`).
- `label` and table words (`8.t3`) — always needed, even if they stay as they are.

Write `DIR/NNN.out`: one line `id<TAB>English` for every record that is not `ready`, and for a `ready` one only if it
is wrong for A or no longer follows on from its neighbours. The English is markdown exactly as it will stand in the
file, without `## ` or `[^*]: ` in front. Never edit `NNN.txt` or the curated file.
Keep kant1's wording even where you could translate more closely: the build refuses a rewrite that A's German does not
ask for. Only where kant1's English is really wrong (it says something else than the German), write the id with `!`
(`4.0!<TAB>…`) and report it.
Then `translate.py build DIR NNN` checks every sentence and writes the curated file. `WRONG` must be fixed. A
`note` about emphasis is allowed only where English word order splits or joins a span.

### Reusing kant1's English

Where A's sentence is kant1's sentence (class `same`), use the English in
`assets/kant1/curated/md_modernized_translated`, so that the two editions read alike: it is our own.
Check it against A's German, since kant1's modern German sometimes changed a word, and carry A's
emphasis, paragraphs and page markers. `near`: revise kant1's English to say what A says, and change
nothing else. `new`: translate. If kant1's English is wrong, translate correctly and report it.

### Terms

As in kant1; search its German and English for anything not listed, and report new ones.

| German | English |
|---|---|
| Erkenntnis; Wissen; Kenntnis | cognition (countable); knowledge; acquaintance / knowledge |
| Selbsterkenntnis | self-knowledge |
| Anschauung; Vorstellung; Begriff; Wahrnehmung | intuition; representation; concept; perception |
| Verstand; Vernunft; Urteilskraft; Einbildungskraft | understanding; reason; power of judgment; imagination |
| Sinnlichkeit; Gemüt; Seele | sensibility; mind; soul |
| Erscheinung; Schein; Ding an sich | appearance; illusion (semblance); thing in itself |
| Gegenstand, Objekt | object |
| Grundsatz, Prinzip; Vorschrift | principle; precept |
| Grund; Bestimmung; Vermögen; Handlung | ground; determination; faculty; act |
| Verknüpfung; Verbindung; Zusammenhang | connection; combination; interconnection |
| Mannigfaltiges; Synthesis; Apperzeption | manifold; synthesis; apperception |
| Realität; Wirklichkeit; Dasein; Existenz | reality; actuality; existence; existence |
| Grenze; Schranke | boundary; limit |
| Probierstein; Blendwerk; Wahn | touchstone; deception; delusion |
| Willkür; Wille | (free) choice; will |
| schlechthin, schlechterdings; überhaupt | absolutely; in general / at all |

### Register

Plain, precise modern English. Kant's images stay images (battlefield, matron, nomads, forbidden wares).
He is at times ironical: keep it. Long sentences stay long, but every one must be readable at the first
try: put the main clause early, repeat a noun where an English pronoun would be ambiguous, and use
semicolons and dashes before a fourth level of nesting. No archaisms, no explanatory additions.

### Form

- One English sentence for each German one, per block and per footnote. If impossible, stop and report.
  A German colon before "dass" usually becomes plain "that".
- Write "that is", "for example", "and so on"; never i.e., e.g., etc., cf. Never end a sentence on a bare
  capital letter.
- `{{{ N }}}`: same number and order, between the corresponding words, after a comma or stop.
- Emphasis on exactly the corresponding words. Commas and stops stand outside it. Latin and Greek verbatim.
- `[^*]` at the corresponding place; definitions in the same order at the end. Figures: same HTML, words translated.
- Front matter: only `label` changes; the orchestrator gives it. The heading translates the German heading,
  which may differ from the label. "On …", not "Of …".
- Kant's references to his own pages are to the 1781 edition. Keep the numbers.
- No translator's notes.

Report: files done; every sentence you are unsure of, with the German; new terms; faults in the German or in kant1.
