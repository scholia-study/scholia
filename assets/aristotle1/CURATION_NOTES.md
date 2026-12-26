# aristotle1 — curation notes

Aristotle's *Nicomachean Ethics*, Greek reading edition plus a clean-room English
translation locked 1:1 to it: ten books, 116 chapters.

## Provenance

| | |
|---|---|
| Copy-text | Ingram Bywater, *Aristotelis Ethica Nicomachea* (Oxford: Clarendon Press, 1894) |
| Transcription | Perseus Digital Library, `canonical-greekLit` |
| File | `data/tlg0086/tlg010/tlg0086.tlg010.perseus-grc2.xml` |
| Perseus commit | `7d430e754771db61a4ae6dc3e79965bf937623e9` |
| Page images | archive.org, `aristotelisethic0000aris_t1k6` (Oxford, 1894; printed page + 12 = page of the PDF) |

`aristotle_tei_to_md` was run once for each book. The markdown is the editorial
surface and has been corrected by hand since; do not convert a book again.

## Checks and corrections

The Greek was compared word by word, accents included, with a second digital copy, and
its words, without accents, with a machine reading of the scanned edition. Both are used
for checking only. These slips of the transcription are corrected here:

| place | transcription | here |
|---|---|---|
| 1102b30 | `οὐχὥσπερ` | `οὐχ ὥσπερ` |
| 1114a12 | `τὂν` | `τὸν` |
| 1124a31 | `δὲφέρειν` | `δὲ φέρειν` |
| 1138a16 | `ἄλλος ἐκείνου` | `ἄλλο ἐκείνου` |
| 1157b19 | `οὐδὲνγὰρ` | `οὐδὲν γὰρ` |
| 1180a2 | `ἐπιεδὴ` | `ἐπειδὴ` |

In four sentences the transcription has a breathing or an accent where a round bracket
belongs: 1121b24–28 (`(δοκοῦσι … δοῦναι)·`), 1140a35 (`(πάντα`), 1157b20–22
(`(ὠφελείας … προσήκει)·`) and 1170a1 (`(ἄμφω … ἡδέα)·`). They are printed with the
brackets of Bywater's page.

Every square and angle bracket, dagger, gap and verse was then compared with images of
the printed page.

Bywater's daggers, his mark for a corrupt reading, are left out, as in the editions of
Plato; the words between them stand as printed:

| place | words between daggers |
|---|---|
| 1107b5 | `καὶ` |
| 1111a9 | `λέγοντές φασιν ἐκπεσεῖν αὐτούς,` |
| 1115b21 | `καὶ τῷ ἀνδρείῳ δὲ ἡ ἀνδρεία καλόν.` |
| 1127b12 | `ὡς ὁ ἀλαζών,` |
| 1133b8 | `ὥσπερ ὅταν οὗ ἔχει αὐτὸς δέηταί τις, οἷον οἴνου, διδόντες σίτου ἐξαγωγήν.` |
| 1142b19 | `ἰδεῖν` |
| 1144a6 | `τῷ ἐνεργεῖν εὐδαίμονα.` |
| 1150a19 | `ἢ καθ’ ὑπερβολὰς` |
| 1156b22 | `ταύτῃ γὰρ ὅμοια` |
| 1163a6 | `ὁμολογήσαι δ’` |
| 1173b13 | `τεμνόμενος` |

Where Bywater marks words as missing with two asterisks (1160a23, 1178b12, 1180a32)
both editions print `…`. At 1142a6 and 1153b28 the `…` is his own, for a verse that
Aristotle breaks off.

## Line markers

Every fifth line is marked, and so is the line each sentence opens on, so that a
quotation can be cited by the line it begins on. A mark stands before the first word
that begins on the printed line. The lines were found by matching the text with the
second copy, and agree with the printed page wherever the two were compared. Perseus's
own marks, some of which stand up to a line away, were moved to these places.

## Conventions

At 1117a2–4 the bracketed sentence ends inside its bracket, which hides the full stop
from the splitter; `|||` marks the sentence end there, in both editions. The
English has a second `|||` before the bracket.

Verse that Bywater prints on lines of its own is a `+ ` line for each verse: 1095b10,
1099a27, 1106b35, 1109a32, 1116a23, 1116a25, 1116a34, 1132b27, 1136a13, 1139b10,
1141a15, 1142a3, 1152a23, 1152a32 and 1153b27. Quotations that run on in the prose are
left in it. The quotation marks he puts round quoted words are left out of the Greek, as
in the editions of Plato, and used in the English.

## The English edition

A clean-room translation from Bywater's Greek, locked to it sentence by sentence.
It was scored against four published translations that no translating agent saw.
Scored against one another, those four share at most 19 words in a row in 999
sentences of 1,000; a sentence of ours that shares 20 fails.

One long run is not the only sign of borrowing, so the gate also adds up the words that
stand in shared runs of ten or more. Our share against any one of the four may be at
most one and a half times the highest share another published translation has against
it. Sentences that leaned on one version were translated again from the Greek alone.

The brackets of the Greek are kept in the English, except where English has no word to
put in them: `[ἤ]` at 1112a4, `[τὸ]` at 1113a17, `⟨τοῦ⟩` at 1145a20, `[τῶν]` at 1145b9,
`[τὸ]` at 1171b24, `[τε]` at 1177a21 and `[δὴ]` at 1180a19.
