# plato3 — curation notes

Plato's *Euthyphro*, Greek reading edition plus a clean-room English translation
locked 1:1 to it.

## Provenance

| | |
|---|---|
| Copy-text | John Burnet, *Platonis Opera*, Tomus I (Oxford: Clarendon Press, 1905) |
| Transcription | Perseus Digital Library, `canonical-greekLit` |
| File | `data/tlg0059/tlg001/tlg0059.tlg001.perseus-grc1.xml` |
| Perseus commit | `6d5136fa5a7b50578a054e2217be0cab6badc935` |
| Page images | archive.org `operarecognovitb01platuoft` |
| Taken | 2026-12-23 |

`plato_staged_tei_to_md` was run once. The curated markdown is the editorial
surface and has been corrected by hand since; do not regenerate it.

The TEI has 233 `<said>` elements. One, at 2d–3a, carries `rend="merge"` and
continues the speech before it, so there are 232 turns, 116 for each speaker.

## Corrections to the transcription

The whole text was read against the page images. Perseus differs from Burnet's
printed page in these places, and the curated text follows Burnet:

| place | Perseus | Burnet |
|---|---|---|
| 10d | `καὶ θεοφιλές.` | `καὶ θεοφιλὲς ⟨τὸ θεοφιλές⟩.` (a supplement, Bast's) |
| 11a | `ὅτι ποτ’ ἐστίν,` | `ὅτι ποτ’ ἔστιν,` |
| 12b | `αἰδώς πολλοὶ` | `αἰδώς· πολλοὶ` |
| 14a | `τί δὲ δὴ τῶν … ἀπεργάζονται; τί` | `τί δὲ δή; τῶν … ἀπεργάζονται τί` |
| 16a | `ὅτι ἄμεινον` | `[ὅτι] ἄμεινον` |

- Nine stray `γ` fused to punctuation were removed (files 004, 005, 007, 008).
- Spaces beside dashes were closed up at 5a, 5b, 13a and 13c.
- The 12b marker stands inside the second verse line, where the section begins.

The full stop before `ἐάνπερ` at 9c looks like a slip but is Burnet's own.

## Conventions

Burnet prints quotation marks at 5a–b, 9c, 12b and 12c. They are left out, as in
every Greek edition here: a closing mark after a full stop hides the sentence
boundary from the splitter.

The one footnote, at 12b, is Scholia's. It stands in both editions with the same
English text.

## The English edition

A clean-room translation from Burnet's Greek, locked to it sentence by sentence
and imported with `struct_to_db --source-book-slug euthyphro-grc`. Scored
against three published translations, none of which a translating agent saw. No
passage reaches the threshold; the longest shared run is 16 words (6c), a plain
description of the robe at the Panathenaea.

One of Burnet's brackets has no counterpart in the English: `[καὶ]` at 5b, on
which no English word depends.
