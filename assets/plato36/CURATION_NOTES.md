# plato36 — curation notes

Plato's *Laws*, Greek reading edition plus a clean-room English translation
locked 1:1 to it. All twelve books are here.

## Provenance

| | |
|---|---|
| Copy-text | John Burnet, *Platonis Opera*, Tomus V (Oxford: Clarendon Press, 1907) |
| Transcription | Perseus Digital Library, `canonical-greekLit` |
| File | `data/tlg0059/tlg034/tlg0059.tlg034.perseus-grc2.xml` |
| Perseus commit | `7d430e754771db61a4ae6dc3e79965bf937623e9` |
| Page images | archive.org `p1operarecognovitb05platuoft` (Books I to VIII), `p2operarecognovitb05platuoft` (Books IX to XII) |
| Taken | 2026-12-24 |

`plato_staged_tei_to_md` is run once for each stage, with `--through-book` naming the
last book wanted, into an empty folder outside the repository. Only the files of the
new books are then copied in. The curated markdown is the editorial surface and has
been corrected by hand since; do not regenerate a book that is already here.

## Layout

Each of the twelve books is a heading (`Book I`), and its divisions stand under it.
Books are only ever added at the end, so the numbers of files, sentences and
divisions that are already published never move.

## Corrections to the transcription

The text was compared by machine with two readings of the page images, words,
accents, stops, capitals and speaker names, and every difference was settled on the
page.

- 653d, 656c, 665a, 672d and 775b: Μούσας got its capital.
- 681e: the transcription marks a gap before each of the two phrases of Homer. The print has none, and `κτίσσε δὲ Δαρδανίην` stands in the running line there, as it does here.
- 680c, 707a, 719a and 777a: the section marker stands inside the verse line that opens it.
- 718e and 777a: the transcription marks a gap before the first words of Hesiod, and breaks the line of Homer in three around φησίν. The print has no gap, and one line.
- 710e, 744a and 769e: the dash after the question mark is closed up, as printed, so it ends no sentence.
- 804a: the section marker stands inside the verse line that opens it.
- 817a: the dash after the question mark is closed up, as printed.
- 820e: `οὐκοῦν νῦν, ὦ ξένε` belongs to the Athenian, as Burnet prints it, although it is he who is usually called stranger.
- 853a: Book IX opens in the middle of the Athenian's talk, and the transcription does not name him there. The print does, and so does this edition.
- 893b to 894a: the Athenian answers his own questions, and Burnet sets each change of voice off with a dash. The dashes are kept with a space on both sides, as in the other dialogues that have them, so that each question and answer is a sentence.
- 898a: `κινήσεοιν`, as printed, for `κινησέοιν`.
- 935e: `ᾧ δ’ ἐξέστω`, as printed. The transcription brackets the δ’.
- Burnet prints a dagger, his mark for a corrupt reading, at 722c (`μάχην`). The word stands as printed and the dagger is left out, as in the *Republic*.

## Conventions

Burnet's quotation marks are left out, as in every Greek edition here: a closing
mark after a full stop hides the sentence boundary from the splitter.

## The English edition

A clean-room translation from Burnet's Greek, locked to it sentence by sentence.
It was scored against published translations that no translating agent saw.
No passage reaches the threshold of 20 shared words in prose or 31 in verse.
