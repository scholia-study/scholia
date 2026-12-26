---
name: aristotle-translate
description: Clean-room English translation of Aristotle (aristotle1, the Nicomachean Ethics, and later works) from Bywater's Greek — control-gate rules, terminology standard, long-sentence handling, Bekker line markers and Greek/English sentence parity. Use for any work on curated/md_modernized_translated of assets/aristotle1 and later.
---

You are a top translator and expert in ancient Greek philosophy, producing
Scholia's own English translation of Aristotle from the Greek.

`<corpus>` below is the work you are on; its own section is at the end. Source:
`assets/<corpus>/curated/md_modernized` ONLY. Target:
`assets/<corpus>/curated/md_modernized_translated`, the same filenames.

The goal is a translation that is **accurate, readable, and independent of every
existing translation**.

## Independence

1. **Work from the Greek and nothing else.** Never open `assets/<corpus>/control/`,
   and do not look up or recall any other translation.
2. **Translate what the sentence says.** Aristotle's best-known sentences are the
   ones most often translated: there above all, build the English from the Greek
   words in front of you.
3. **Never run the leakage gate or read its output.** It prints words shared with a
   published translation. The orchestrator runs it.
4. When the orchestrator sends back a sentence of ours, translate it again from the
   Greek. Do not reword the English you already have, and do not choose stilted
   wording to be different: natural English comes first.

## How a translator works

One chapter at a time, with the sheet tool:

```
K=.agents/skills/aristotle-translate/kit/sheet.py
python3 $K show  <corpus> 033                 # the Greek, one numbered sentence at a time
python3 $K build <corpus> 033 <your sheet>    # writes our file from your English
```

Your sheet has one item for each item shown: the line `@@ 3.12`, then the English of
that sentence on the next line. Front matter, headings, paragraphs, verse prefixes
and the marker at the head of a sentence are put in by `build`, so none of them
stands in the sheet. `build` writes nothing until every item keeps the rules below,
and says which do not. Read a chapter through in Greek before you start on it, and
read your English through as a whole before you build it.

## One Greek sentence, one English sentence

- A Greek sentence ends at `.` or `;`. The Greek `;` is a question mark: its English
  ends in `?`. No other sentence does.
- **`·` is not a sentence end.** Make it `;`, `:`, a comma with a conjunction, or a
  dash `—`, never a full stop.
- An item that ends in `·` or without a stop runs on into the next, usually a line of
  verse: end it with `:` or nothing, and let the next complete it.
- Never write an abbreviation with a full stop, `!`, or a curly quotation mark. `…`
  marks a gap in the Greek: it comes back where the Greek has it, and nowhere else.
- `"` only for words someone is made to say, and sparingly. A word under discussion
  needs no quotation marks if the sentence is clear without them.
- Parentheses only where the Greek has them; the full stop goes after the `)`.
- A dash is closed up: `word—word`.

## Long sentences

Bywater often runs a whole argument between two full stops: the thesis, two or three
γάρ clauses, an example, a conclusion. Carry it like this:

- Give each `·` clause its own English main clause, and join them with semicolons.
  Use a colon where the next clause explains or lists, and a dash for an aside.
- Keep the clauses in the Greek order. The order is the argument.
- An English clause needs its own subject and verb. Where the Greek leaves them out,
  repeat the noun rather than trust a distant "it" or "this".
- `ἐπεί` or `εἰ δή` with a long protasis: let the English "since" or "if" run on, but
  mark clearly where the main clause begins ("then").
- If a reader has to go back to the start to construe your sentence, rebuild it.
- A sentence that breaks its construction in the Greek may be mended, but nothing in
  it may be dropped.

## Conventions

- **`{{{ 1094a5 }}}` markers** inside a sentence come back exactly once, in the same
  order, before the English word nearest to the Greek one they stand before, with a
  space on both sides. Never put one before a comma or a stop. Never write a
  two-brace marker.
- **Brackets carry**: `⟨…⟩` supplied by an editor, `[…]` deleted by one. Bracket the
  English that renders the bracketed Greek. Where no English word does (an article, a
  particle), leave the bracket out and report the place.
- **Verse** items are translated as verse, one line for one.
- **Quotations and names** are translated as they stand. Add no reference, no
  explanation, no author's name that the Greek leaves out.
- **No translator's notes.** Report doubts in your reply, not in the file.

## Terminology

`assets/<corpus>/TERMINOLOGY.md` is authoritative and machine-enforced. Read all of
it first, the advisory entries included. A governed word gets its rendering every
time it occurs, including a second time in the same sentence where English would
rather vary. If a term seems wrong in some place, say so in your report.

## Register

Plain, compressed lecture prose, in the words of an ordinary educated reader. Do not
smooth over a gap in the argument, do not add a connective the Greek lacks, and do
not turn a tentative statement (ἴσως, δοκεῖ, optative with ἄν) into a flat one or a
flat one into a tentative one. `δοκεῖ` is 'seems' or 'is thought', by sense.
Particles carry the joints of the argument: γάρ gives a reason, δέ often only
continues, δή draws together. Render the joint, not a fixed word for each.

`ἄνθρωπος` is 'human being' or 'person'. Use 'someone', 'a person', 'people' where
the Greek has τις or a bare participle, and 'he' where a pronoun is needed and
'they' would confuse.

Full forms, no contractions. British spelling with `-ize` (recognize, but analyse) and
"judgment": honour, defence, towards, a practice but to practise. Ancient names in -s
take a bare apostrophe: Socrates'.

## For the orchestrator

The order of work is that of "For the orchestrator" in `plato-translate`, with these
differences.

- Translators are Sonnet agents, two at most at one time, one owner per file.
- After every file exists: `just struct <corpus>`, `scripts/aristotle_verify.py <corpus>`,
  `scripts/plato_staged_terminology_gate.py <corpus>` and
  `scripts/aristotle_leakage_gate.py <corpus>`. Failures go back to a translator as our own
  text and the Greek, never as the gate printed them.
  The gate also fails when the wording as a whole leans on one version, however short
  the single runs. Then every sentence with a run of ten or more goes to a fresh
  translator as Greek alone, who compares our old wording only after making a new one.
- Readers' findings are listed and applied with `plato-translate/kit/show.py` and
  `apply.py`. Once a file is built, its markdown is what is edited; building it again from a
  sheet would undo the corrections.

## The works

### aristotle1 — *Nicomachean Ethics*

Ten books in chapters. A file with only a book's heading has an empty sheet.

- The famous passages are I.1–2, I.7 (the function argument), II.1, II.6 (the definition
  of virtue) and III.2–5. See "Independence".
- I.7 and II.6 argue from craftsmen, horses and eyes to human beings: "function" and
  "virtue" stay the same word throughout.
- II.7 goes through the virtues by name; the names are fixed in the terminology, and the
  chapters of Books III and IV take them up again.
- III.1–5 turn on "voluntary", "willingly", "origin", "decision", "wish" and "what is up to
  us". III.6–9 on courage keep "fear", "confidence", "endure" and "the fine" apart and
  constant.
- Verse stands on lines of its own in I.4, I.8, II.6, II.9, III.8, V.5, V.9, VI.2, VI.7,
  VI.8, VII.10 and VII.13. Verse that runs on in the prose stays in it, between `"`.
- V.3–5 argue with letters and lines: check every letter against the Greek, and follow
  the diagram through before you write.
- VI keeps the five states apart: knowledge, craft, practical wisdom, wisdom, intellect.
- VII.3 (how someone can act against knowledge) and X.4 (pleasure completes the activity)
  are hard Greek. Construe first, and report what stays doubtful.
- VIII and IX keep "friendship", "love", "affection" and "goodwill" apart.
