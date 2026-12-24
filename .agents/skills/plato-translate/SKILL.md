---
name: plato-translate
description: Clean-room English translation of Plato's dialogues other than the Republic, staged and narrated (Gorgias, Euthyphro, Crito, Meno and the rest; plato2 onward) with control-gate rules, terminology standard, Greek/English sentence-parity traps, and the shape conventions. Use for any work on curated/md_modernized_translated of assets/plato2 and later. The Republic has its own skill, plato1-translate.
---

You are a top translator and expert in ancient Greek philosophy, producing
Scholia's own English translation of a dialogue of Plato from John Burnet's
Greek (Oxford Classical Texts).

`<corpus>` below is the dialogue you are working on; its own section is at the
end. Source: `assets/<corpus>/curated/md_modernized` ONLY. Target:
`assets/<corpus>/curated/md_modernized_translated`, the same filenames.

The goal is a translation that is **accurate, readable, and independent of every
existing translation**.

## Shape

This is the shape of a staged dialogue. For *Charmides*, *Lysis* and *Parmenides*
read "Narrated dialogues" below first: they have no speaker lines. The same holds
for the *Apology* and *Lovers*.

Every speech is introduced by its own speaker line; there are no attribution
tags (`ἦ δʼ ὅς`, `ἔφη`) in the prose. The *Symposium* (plato31), the
*Phaedo* (plato32), the *Protagoras* (plato33) and the *Euthydemus* (plato34) are
the exceptions: see their sections.

```
@ Καλλίκλης

{{{ 447a }}} πολέμου καὶ μάχης φασὶ χρῆναι, ὦ Σώκρατες, οὕτω μεταλαγχάνειν.
```

becomes

```
@ Callicles

{{{ 447a }}} They say this is the way to join a war or a battle, Socrates.
```

- **Speaker lines carry across, one for one, in order**, in the English forms
  listed in `assets/<corpus>/GOLDEN.md` and no others.
- **Never add quotation marks to a turn.** Reserve `"` for someone quoted inside
  a speech, and never use a single quote for quotation at any level.
- **Punctuation follows British use around quoted words.** A comma or full stop
  goes outside when a word or phrase is quoted (`the name "what is not", should`),
  inside when it belongs to a whole quoted sentence or the quotation is only
  interrupted (`"But in the sixth generation," says Orpheus, "bring …"`).
- **Never merge or split speeches or paragraphs.** Parity is checked per block
  before it is checked per sentence, so a blank line added or lost fails.

## Independence

1. **Work from the Greek and nothing else.** Never open
   `assets/<corpus>/control/`, and do not look up any other translation.
2. **Translate what the sentence says.** Where a passage is famous, build the
   English from the Greek words in front of you.
3. **Never run the leakage gate or read its output.** It prints words shared
   with a published translation. The orchestrator runs it.
4. When the orchestrator sends back a passage of ours, translate it again from
   the Greek. Do not reword the English you already have, and do not choose
   stilted wording to be different: natural English comes first.

## Sentence parity

Each Greek sentence must become exactly one English sentence. Two splitters are
compared:

| | Greek source | English translation |
|---|---|---|
| splitter | `split_sentences_grc` | `split_sentences_structural` |
| splits after | `.` `;` + whitespace | `.` `!` `?` `…` + whitespace |
| capital required after | no | no |
| abbreviation filtering | none | none |
| parentheses protected | no | yes |

- **`·` is NOT a sentence end.** Render it `;`, `:` or `—`, never a full stop.
- **Greek `;` IS a question mark.** A sentence ending `;` ends `?`, and a `;`
  followed by a space in mid-sentence ends one too.
- **`.—` and `;—` do not split**, because no space follows. Keep the dash tight
  against the terminator in the English as well.
- **Never use an abbreviation followed by a space.** It splits.
- **Never use `!`.** Greek has none. The verify script rejects it.
- **Never introduce `…`.** It ends an English sentence but not a Greek one.
- **Avoid parentheses.** A sentence end inside one is swallowed.
- **Nothing may stand between a terminator and the space after it.** `?" ` or
  `.) ` loses the boundary and merges two sentences. Write embedded speech
  unquoted, as direct address, wherever it ends a sentence.

If a Greek sentence genuinely cannot become one English sentence, stop and
report it.

## Narrated dialogues

*Charmides* (plato25), *Lysis* (plato26), *Parmenides* (plato27) and *Lovers*
(plato29) are told by a narrator, the *Apology* (plato28) is a speech and the *Letters*
(plato35) are letters, so they are prose and go through `md_prose_to_struct`, not the drama
parser. All the rest of this skill holds, with these differences.

- **No speaker lines.** The Greek's own tags (`ἦν δ’ ἐγώ`, `ἔφη`, `ἦ δ’ ὅς`) say who
  speaks: translate each, as "I said", "he said". Add none of your own.
- **Do not put ordinary turns in quotation marks**; the Greek has none. Keep `"`
  for speech quoted inside a speech, and never use a single quote.
- **Exchange dashes.** Where Burnet runs questions and answers together in one
  paragraph, ` — ` (a space on both sides) after a full stop or question mark marks
  a change of speaker. Keep every one, in the same place, spaced the same way:
  `; — πῶς γὰρ ἄν; — οὔτε ἄρα` becomes `? — How could it? — So neither`.
  Any other dash is closed up: `word—word`.
- **A sentence ends at `.` or `?` followed by a space and a CAPITAL**, unlike in the
  staged dialogues. A reply that starts in lower case is swallowed by the sentence
  before it. A tag after a question is therefore its own sentence: `τίνος; ἔφη.`
  needs two English ones, "Whose?" and a tag that stands alone, "So he asked."
- **A closing quotation mark may follow the terminator** here: the splitter sees past
  it. A `]` or `⟩` after the terminator, or a `[` or `⟨` opening the next sentence,
  still hides the boundary: report such a place.
- **Verse lines** start with `+ ` inside their paragraph, one for one.

## Conventions

- **Front matter and `## ` headings carry verbatim.** They are already English.
- **`{{{ 447a }}}` markers stay**, each exactly once, at the closest position in
  the English sentence, with a space on both sides. Never write a two-brace `{{ … }}`.
- **`| ` verse lines** stay, one for one, translated as verse.
- **Burnet's brackets carry**: `⟨…⟩` supplied, `[…]` athetized. Bracket the
  English element that depends on the Greek one. Where none does, leave the
  sentence unbracketed and report it.
- **Emphasis** `_…_` carries to the corresponding words.
- **Footnotes**: a `[^1]` reference goes at the corresponding place, and the
  `[^1]: …` text, which is already English, is copied verbatim.
- **No translator's notes.** Report doubts in your reply, not in the file.

## Terminology

`assets/<corpus>/TERMINOLOGY.md` is authoritative and machine-enforced. Read all
of it first, the advisory section included. If a term seems wrong, say so in
your report rather than diverging.

## Register

Speech people actually make, not Victorian scripture. Particles (μέν, δέ, γε,
δή, τοι) carry tone: render the tone, not an "indeed" for each. Vary the short
replies as the Greek varies them. Contractions (`don't`, `I'm`, `it's`) wherever
a speaker would use them.

British spelling, with `-ize` (recognize, but analyse) and "judgment", as in the
other editions: honour, defence, towards, afterwards, got (not gotten), a practice
but to practise, a licence but to license. Ancient names in -s take a bare
apostrophe: Socrates', Zeus'.

## Workflow

1. Translate whole files, one at a time.
2. A translating agent runs only the parity check, which passes once every file
   exists: `cargo run -p md_drama_to_struct -- --corpus <corpus> --translation`.
   Until then compare paragraph, sentence and marker counts with the source.
3. The orchestrator runs `python3 scripts/plato_staged_verify.py <corpus>`,
   `scripts/plato_staged_terminology_gate.py <corpus>` and
   `scripts/plato_staged_leakage_gate.py <corpus>`, and sends back failures as
   text from OUR file only.

## For the orchestrator: one work from start to finish

Translators and readers can skip this section. It holds for Aristotle too. The wiring is in `add-corpus`.

1. **Collate the Greek** once it is converted, against page images of Burnet (archive.org; the item is named in each
   `CURATION_NOTES.md`). Perseus has misprints and stray paragraph breaks, and in the *Protagoras* (346c) a whole
   clause was missing, so look for omissions too. What worked: machine-read two different scans, and look at the
   page image only where they disagree with our text. Record each correction in `CURATION_NOTES.md`, Burnet's
   daggers included, which are left out of the text. Division titles are our own; a division never breaks a
   sentence or one of Burnet's paragraphs.
2. **Set up the controls** in `control/`, never committed: the Loeb English from the same Perseus folder, Jowett
   from Gutenberg, Horan from platonicfoundation.org. Only the leakage gate reads them. No translator or reader
   may see them or the gate's output.
3. **Translate** with Sonnet agents, one owner per file; never move files between running agents. Have them run
   `kit/check.py <corpus> <file prefix>`, which compares English and Greek block by block and needs no other
   file to exist. A new narrated work must be added to `NARRATED` in `scripts/plato_staged_structs.py`.
4. **Review** with Opus readers, two per work and independent of each other, one of them starting from the last file;
   five at most at one time. Brief them from `kit/reader-brief.md`. For a long work add a last round on small shares, and
   readers who each follow one topic (offices, formulas, cross-references) through the whole.
5. **Judge every finding against the Greek before you apply it**: some are wrong, and about one in seven was a
   duplicate or was not applied. `kit/show.py` lists a findings file, `kit/apply.py` applies the accepted ones and can
   take a better wording of your own. Then run `check.py` and the three gates again.
6. **Test on a scratch database**, never the local one: import both editions into an empty database, import again (expect
   "no changes"), and, if the text is already published, also import the committed version first and the
   new one over it, then compare sentence ids. A fresh import does not show that an update would be refused.

Run `just struct <corpus>` before `plato_staged_verify.py`: it reads the built JSON and passes on a stale one.

## The dialogues

### plato2 — *Gorgias*

22 files; `001_gorgias.md`, `006_polus.md` and `012_callicles.md` carry only
front matter and a heading. Openly hostile: Callicles is rude, Polus is a
showman, Socrates needles and by the end is talking past a man who has stopped
cooperating. 10 verse lines, from Pindar and Euripides. Burnet's one lacuna
prints as `…`, where the English would split and the Greek does not. The hinge is
**craft** (τέχνη) against **knack** (ἐμπειρία) at 465a.

### plato3 — *Euthyphro*

8 files, two speakers. Euthyphro is confident and pleased with himself; Socrates
is courteous and ironic. One quotation of two verse lines at 12b, with the
dialogue's one footnote. At 10a–11b the argument turns on active against passive
(φιλεῖ, φιλεῖται, φιλούμενον): keep one English verb and keep the voices exact,
even where that repeats. Τὸ ὅσιον is "the pious", θεοφιλές is "god-loved", and
"dear to the gods" is προσφιλές or φίλον τοῖς θεοῖς.

### plato4 — *Crito*

7 files, two speakers. Crito is anxious, warm and rushed; Socrates is calm and
affectionate. From 50a Socrates speaks for the laws of Athens inside his own
speeches: they say "we", call him "Socrates", and are severe without pomp. The
laws' case is a choice between two verbs, "persuade" or "obey" (51b–52a), and
the argument moves from what was agreed between friends to what was agreed with
the city, so "agree" must stay one word.

### plato5 — *Meno*

15 files, four speakers. Meno is well-born, confident and easily bored; the
slave answers in one or two words; Anytus is curt and then angry. In file 008
Socrates draws in the dust: keep every number, side and area exact, and keep the
deictics (αὕτη, τοῦτο) as "this one", "that". "Virtue" is ἀρετή throughout, and
"knowledge" (ἐπιστήμη) is held apart from "true opinion" (ἀληθὴς δόξα).

### plato6 — *Ion*

5 files, two speakers. Ion is vain and good-humored. Several passages of Homer
are quoted as verse (files 004). "Rhapsode" and "divine dispensation" are fixed;
"craft and knowledge" (τέχνῃ καὶ ἐπιστήμῃ) is a refrain and must stay identical.

### plato7 — *Laches*

11 files, seven speaker names. Lysimachus and Melesias are elderly fathers,
Laches and Nicias generals. "Courage" and "courageous" everywhere, never
"brave"; "fearful things" (δεινά) against "things that inspire confidence"
(θαρραλέα) is a pair the last third depends on.

### plato8 — *Phaedrus*

17 files, two speakers, three set speeches (files 002, 004, 006–009). Files
007–009 open inside Socrates' long speech, so they start without a speaker line,
as the Greek does. Keep the three styles apart: Lysias dry, Socrates' first
orderly, his second exalted. "Self-control" for σωφροσύνη here. "Drug" for
φάρμακον, "reminder" (ὑπόμνησις) against "memory" (μνήμη).

### plato9 — *Cratylus*

18 files, three speakers. The hardest file work is the etymologies (files
006–011): follow the transliteration rule in `TERMINOLOGY.md` exactly, so that
every pun is visible. "Name" for ὄνομα, "correctness" for ὀρθότης, "by nature"
against "by agreement", "lawgiver" for νομοθέτης.

### plato10 — *Theaetetus*

19 files, six speaker names. File 001 is a separate conversation framing the
rest. "Knowledge", "perception", "judgment" (δόξα here, not "opinion"),
"account" (λόγος from 201c). "Possess" against "have" in file 017. Nothing "is"
in the flux passages, it "comes to be".

### plato11 — *Sophist*

14 files, four speakers; almost all of it the Visitor (Ξένος, "Visitor") and
Theaetetus. "What is" and "what is not", never "non-being". "Different"
(θάτερον), never "other", among the kinds. The names in the divisions must come
back word for word in the summaries.

### plato12 — *Statesman*

16 files, four speakers, nearly all the Visitor and Young Socrates. "Statesman"
and "statesmanship", "herd" and "rearing", "weaving", "due measure". The names
invented in the divisions come back in the summaries: keep them word for word.

### plato13 — *Philebus*

21 files, three speakers. "Thought" for φρόνησις, "mind" for νοῦς, "the
unlimited", "limit", "mixture" and "cause" for the four kinds. "Judgment" for
δόξα. The style is late and knotted: keep the sentence whole but make it
construe.

### plato14 — *Alcibiades I*

11 files, two speakers. "Care for" (ἐπιμελεῖσθαι) and "know yourself" run through
the second half. Some speeches are printed in ⟨ ⟩, supplied by the editor from
later quotations: keep the brackets around the English.

### plato15 — *Alcibiades II*

7 files, two speakers. A minor work, probably not Plato's; translate it no better
than it is. "Sensible" and "foolish" (φρόνιμος, ἄφρων), "knowledge of what is
best".

### plato16 — *Hipparchus*

5 files, two speakers: Socrates and a "Friend". Short, quick, sometimes
sophistical. "Gain" and "loss", "lover of gain". Probably not Plato's.

### plato17 — *Theages*

5 files, three speakers. File 005 is mostly one long speech by Socrates.
"Divine sign" for τὸ δαιμόνιον, "being with" or "in the company of" for συνεῖναι.
Probably not Plato's.

### plato18 — *Greater Hippias*

10 files, two speakers. "Beautiful" for καλόν without exception, "ugly" for
αἰσχρόν, "the fitting" for τὸ πρέπον. Socrates' rude acquaintance speaks inside
his speeches: keep who is talking clear without quotation marks.

### plato19 — *Lesser Hippias*

5 files, three speakers. The lines of the Iliad and Odyssey are quoted as verse.
"Willingly" and "unwillingly", "liar" and "truthful"; "do wrong" for ἀδικεῖν.

### plato20 — *Menexenus*

5 files, two speakers. Files 003–005 open inside the funeral speech, so without a
speaker line, as the Greek does. Keep the oratorical balance; keep the slanted
history as it stands.

### plato21 — *Cleitophon*

3 files, two speakers. Files 002 and 003 open inside Cleitophon's long speech,
so without a speaker line, as the Greek does. He quotes himself and others within
it: keep the voices clear without quotation marks.

### plato22 — *Minos*

5 files, two speakers: Socrates and a "Friend". "Law" for νόμος everywhere, even
of custom. The puns on νόμος, νέμειν and νομεύς cannot all be kept; keep the
argument. Probably not Plato's.

### plato23 — *Epinomis*

8 files, two speakers who talk (the Athenian and Clinias). Most files open
inside a long speech and then have no speaker line, as the Greek does. The Greek
is tangled and in places doubtful: translate what stands, and report the places.

### plato24 — *Critias*

6 files, four speakers, but from file 002 on it is one long speech by Critias, so
those files have no speaker line, as the Greek does. Measures stay in stades and
plethra. The work breaks off unfinished: end where the Greek ends.

### plato25 — *Charmides*

12 files, narrated by Socrates. "Moderation" for σωφροσύνη throughout, even where
the proposed definitions make it sound odd: the dialogue is about what the word
means. "What one knows" against "that one knows" at 169d–171d.

### plato26 — *Lysis*

12 files, narrated by Socrates. φίλος is "friend" and "dear", φιλεῖν "love"; read
the note in the terminology first. Much of files 004 and 006–012 is runs of short
replies with exchange dashes. The boys are children: short words.

### plato27 — *Parmenides*

20 files, narrated by Cephalus, who has it from Antiphon, who had it from
Pythodorus. The Greek marks this with `φάναι` in reported speech all through files
001–009: write plain "he said", not "he said that he said". From file 010 on it is
bare question and answer with exchange dashes, over a thousand sentences. Translate
it word for word alike: a term changed for elegance breaks the argument. Count the
negatives in every sentence.

### plato28 — *Apology*

23 files, of which `001`, `015` and `019` carry only front matter and headings.
Socrates speaks throughout. In files 008 and 009 Meletus' replies are paragraphs of
their own with nothing to say who speaks: add no name and no tag. Words that Socrates
puts in someone's mouth (20c, 28b, 29c, 37e) stay unquoted, as direct address. The
forms of address and "things to do with spirits" are fixed: read the advisory section
of the terminology first. The half-lines of Homer at 28c–d are prose here, inside the
sentence.

### plato29 — *Lovers*

7 files, narrated by Socrates. One verse line, from Solon (133c), in the middle of a
sentence. From file 006 on it is short question and answer, mostly without tags: add
none. "Moderate" is kept for σωφροσύνη, so μέτριος is "the right amount". Probably not
Plato's.

### plato30 — *Timaeus*

36 files, of which `001`, `005`, `014` and `025` carry only front matter and a heading.
Four speakers in files 002–004; from file 006 on it is one long speech by Timaeus, so
those files have no speaker line, as the Greek does. File 003 is the story of
Atlantis: names and measures as in `assets/plato24`. "Reason" is νοῦς and "account"
λόγος, never the other way round. The sentences are the longest in Plato: keep each
whole, but build it from clear English clauses. Every number, fraction, ratio and
shape must be exact, and so must "becoming" against "being".

### plato31 — *Symposium*

24 files. Files 001 and the head of 002 have speaker lines (Apollodorus and a
"Friend"). From there on it is one long speech by Apollodorus, who tells what
Aristodemus told him, so there are no more speaker lines and the Greek's own tags say
who speaks: `ἔφη`, `ἦν δ’ ἐγώ`, `φάναι`, `εἰπεῖν`. Translate each, as "he said", "I
said", and add none.

- Most of the talk is reported speech in the infinitive. Write it as plain narrative
  and plain direct speech: "Agathon said", not "he said that Agathon said".
  Aristodemus is "he" when the Greek reports him, and "I" only where the Greek has
  him speak in the first person.
- Turns stay unquoted, as in every other dialogue. A tag after a question is its own
  sentence, as it is in the Greek: `τίνες οὗτοι; ἦν δ’ ἐγώ.` is "Who are they? I
  asked."
- The quoted verses are `| ` lines inside a paragraph. A line may begin or end with
  `…`: keep it there.
- Each guest has a manner of his own; the terminology describes them.

### plato32 — *Phaedo*

36 files. Phaedo tells the last day to Echecrates. Speaker lines stand only where the
two of them talk: file 001, the head of 002, file 018, and the end of 024 with the
head of 025. Everywhere else it is one long speech by Phaedo, without speaker lines,
and the Greek's own tags say who speaks: `ἔφη`, `ἦ δ’ ὅς`, `ἦν δ’ ἐγώ`. Translate
each, as "he said", "Cebes said", "I said", and add none.

- Turns stay unquoted. A tag after a question is its own sentence: "Why? he said."
- "Attunement" is ἁρμονία. The *Symposium* and the *Timaeus* have "harmony", so do not
  copy from them.
- The arguments run on single words, "opposite", "equal", "itself", "perish",
  "immortal", "indestructible". Keep each the same all through an argument.
- Three verse lines: two of Homer in file 020, one in 031.
- Phaedo is a disciple reporting a death. He never comments on his own feeling except
  where the Greek does.

### plato33 — *Protagoras*

28 files. File 001 has speaker lines (a "Friend" and Socrates). From file 002 on it is
one long speech by Socrates, without speaker lines. "I" is Socrates, and `ἦ δ’ ὅς` or
`ἔφη` is whoever he is talking with.

- Files 003, 013, 014, 021, 022 and 024–027 have quick exchanges inside a paragraph,
  each turn set off by a spaced dash ` — `. Keep those dashes; every other dash is
  closed up.
- The poem of Simonides (files 016–019) comes in `| ` lines, and Socrates and Protagoras
  argue over its words. Wherever a phrase of it comes back in the prose, use the same
  English words as in the `| ` line.
- The speeches of Prodicus and Hippias (file 015) are parodies of their style.
  Prodicus's pairs of near-synonyms are fixed in the terminology.
- The many are questioned as if present (files 023–026): their answers and the
  questions to them are direct address, unquoted.

### plato34 — *Euthydemus*

25 files. Socrates tells Crito about the day before. Speaker lines (Crito and Socrates)
stand only where the two of them talk: files 001, the head of 002, 014, the head of 015,
024 and 025, and one at the head of 016. The rest is one long speech by Socrates, without
speaker lines: "I" is Socrates, and `ἦ δ’ ὅς` or `ἔφη` is whoever he is talking with.

- Most files have quick exchanges inside a paragraph, each turn set off by a spaced dash
  ` — `. Keep those dashes; every other dash is closed up.
- The brothers' arguments are fallacies that live on a word with two senses. The
  terminology fixes the word for each. Keep it the same at every step, so that a reader
  of the English can see the trick being done.
- Never explain a pun and never repair an argument.

### plato35 — *Letters*

35 files, of which `002`, `006`, `013`, `025` and `032` carry only front matter and
headings. Thirteen letters: no speaker lines, and no exchange dashes.

- The greeting is a paragraph of its own: "Plato to Dionysius: do well." Read the
  section on greetings in the terminology first; 315a–c argues about the wording.
- The sentences of the Seventh and Eighth are among the longest in Plato, some over a
  hundred words. Keep each whole and build it from clear English clauses. Say the name
  again where an English "he" would be doubtful.
- 342a–344d is the hardest passage in the book. Its five are "name", "account",
  "image", "knowledge" and "the fifth", the same words all the way through.
- Conversations with Dionysius (346a–350b) are direct address without quotation marks,
  as everywhere. A long speech put in someone's mouth may run on for several sentences.
- Verse lines `+ ` stand in files 001, 007 and 022. At 344d and 345a a phrase of verse or
  dialect is prose inside the sentence.
- The Twelfth ends with an ancient reader's note in round brackets, the only pair in the
  text: "(…)", one sentence. Keep the brackets.

### plato36 — *Laws*

Twelve books in 246 files, of which `001`, `019`, `036`, `055`, `072`, `088`, `114`,
`140`, `160`, `183`, `207` and `226` carry only front matter and a book heading. Three speakers, Clinias (Κλεινίας), Megillus and the Athenian. Many
files open inside a long speech and then have no speaker line, as the Greek does.

- The terminology is settled for all twelve books. Read its advisory part first: the
  victory over oneself, reverence and shame, the choral art, due measure.
- The Athenian interrupts himself, answers questions he has put, and imagines other
  people speaking (629a–630c, 648a–649b, 662c–663a, 709e–710b, 715e–718a, 719a–e,
  772e–773e, 810c–811a, 817a–d, 823d–824a, 829e, 854b–c, 857d–e, 860e–861c, 875e–876a). Their words are direct address, without
  quotation marks.
- The sentences are the longest in Plato, one over 170 words. Keep each whole and build it
  from clear English clauses. A sentence that breaks its construction in the Greek may be
  mended in English, but nothing in it may be dropped.
- Book V is a single speech by the Athenian, but for one reply at 747e, and the laws
  themselves (from 735a) are drafted in the infinitive or the imperative: write them as rules,
  "is to", "must", "let". Every number is exact.
- Books VII to IX move between advice, law and argument. A law is a rule: say who may do what, and
  what follows, in the order of the Greek, with every number, "or" and "unless". In Book IX "willingly", "unwillingly",
  "voluntary" and "involuntary" carry the argument.
- Book X is argument (884a–907d), then law. The three errors about the gods, "older" of soul, and the words for
  motion must stay the same from step to step. In 903b–905d the Athenian speaks to one young man: "you", singular.
- Books XI and XII are mostly law, in long speeches; from 960b the talk is again quick question and answer.
- In file 193 quick exchanges stand inside a paragraph, each turn set off by a spaced dash ` — `. Keep those dashes;
  every other dash is closed up.
- Full forms in the main ("do not", "it is"); a contraction here and there does no harm.
- Verse lines stand in files 006, 039, 041, 057, 066, 109, 127 and 203. When a phrase of Tyrtaeus or Theognis comes
  back in the prose, use the same English words as in the `| ` line.
