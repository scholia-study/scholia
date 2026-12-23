# plato20 terminology standard

Governed renderings for the English *Menexenus*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato19`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ἐπαινεῖν | επαιν | praise | prais | * | 234c–249c. |
| ῥήτωρ | ρητωρ\|ρητορ(?!ικ) | orator | orator | * | As plato2. |
| ἐλευθερία | ελευθερ | freedom | free | * | |
| πολιτεία | πολιτει(α\|ασ\|αν\|ᾳ) | constitution | constitution\|govern | * | 238b–e. As plato1. |
| ἀριστοκρατία | αριστοκρατ | aristocracy | aristocra | * | 238c–d: 'rule of the best with the approval of the many'. |
| μήτηρ | μητ(ρ(οσ\|ι\|ασ)(?!\w)\|ηρ\|ερ) | mother | mother | * | 237b–238b, 239a: the land. |
| βάρβαρος | βαρβαρ | foreigner | foreign\|barbarian | * | 239b–245e. 'Barbarian' where the speech is at its most patriotic; the note in plato9 does not bind a funeral speech. |
| τύμβος, θάπτειν | - | bury, burial | - | - | 234b and after. |
| ἐγκωμιάζειν | - | praise | - | - | Same rendering as ἐπαινεῖν. |
| Ἕλληνες | - | Greeks | - | - | Not 'Hellenes'. |
| ναυμαχία | ναυμαχ | sea battle | sea\|naval | * | 241a–243c. |
| εὔνοια | - | good will | - | - | |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| πόλις | πολι(σ\|ν)(?!\w) | city | cit | * | As plato1. Never 'state'. |
| τέχνη | (?<!α)τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |

## The advisory entries

**The proper names** of battles and peoples are given in their usual English
form: Marathon, Salamis, Artemisium, Plataea, Eurymedon, Tanagra, Oenophyta,
Sphagia, Lechaeum. The history is deliberately slanted. Translate what it says and
correct nothing.

## Register

The frame is light: Socrates teases Menexenus about public speaking. The speech
(236d–249c) is a full-dress funeral oration, balanced and sonorous, with
antitheses that the English should keep. It is half parody, and must never be
translated as if it were a joke.
