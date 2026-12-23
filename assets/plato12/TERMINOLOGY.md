# plato12 terminology standard

Governed renderings for the English *Statesman*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato11`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| πολιτικός | πολιτικ(οσ\|ου\|ον\|ω\|ων\|οι\|ουσ)(?!\w) | statesman | states\|politic | * | The dialogue's subject. The feminine, the craft, is 'statesmanship'. |
| πολιτική | πολιτικ(η\|ησ\|ην\|ῃ)(?!\w) | statesmanship | states\|politic | * | |
| πολιτεία | πολιτει | constitution | constitution\|government | * | As plato1. 291d–303b. |
| γνωστικός | γνωστικ | theoretical | theoretic\|know | * | 258e–261b: 'theoretical', against the practical. |
| πρακτικός | πρακτικ | practical | practical | * | 258e. |
| ἐπιτακτικός | επιτακτ | commanding, directive | command\|direct\|order | * | 260b–267a, 292b. |
| ἀγέλη | αγελ | herd | herd | * | 261d–276d. |
| νομεύς | νομευ\|νομε(ων\|ασ\|ι) | herdsman | herd | * | 261d–276d. |
| τροφή | τροφ | rearing | rear\|nurtur\|nourish\|food\|feed\|nurs | * | 261d–276d. |
| ἐπιμέλεια | επιμελ | care | care | * | 275e–279a, 305e: what replaces rearing. |
| γένος | γεν(οσ\|ουσ\|ει\|η\|ων)(?!\w) | kind | kind\|class\|race\|birth\|family\|stock | * | |
| εἶδος | ειδ(οσ\|ουσ\|ει\|η\|ων\|εσι)(?!\w) | form / kind | form\|kind\|class\|sort | * | As plato11. |
| μέρος | (μεροσ\|μερουσ\|μερη\|μορι) | part | part | * | 262a–263b: a part that is not a kind. |
| διαίρεσις | διαιρ | division | divi\|distinguish\|separat | * | As plato11. |
| παράδειγμα | παραδειγμα | example | example\|model | * | 277d–279b. |
| ὑφαντική | υφαν | weaving | weav\|woven | * | 279b–283b, 305e–311c. |
| συμπλοκή | συμπλε\|συμπλοκ | interweaving | weav\|woven\|intertwin\|connect | * | 278b, 281a, 305e–311c. Same rendering as ὑφαντική. |
| τὸ μέτριον | μετρι(ο\|α\|ω) | due measure | measure\|moderate | * | 283e–284e. |
| τύραννος | τυρανν | tyrant | tyran | * | |
| δημοκρατία | δημοκρατ | democracy | democra | * | 291d–303b. |
| ἀριστοκρατία | αριστοκρατ | aristocracy | aristocra | * | 301a. |
| ὀλιγαρχία | ολιγαρχ | oligarchy | oligarch | * | 301a, 302d. |
| κόσμος | κοσμ(οσ\|ου\|ον\|ω)(?!\w) | world | world\|order\|univers | * | 269d–274e. |
| ἀνδρεία | ανδρει | courage | courage\|brave | * | 306b–311c: 'courageous', against the moderate. |
| σωφροσύνη | σωφρο(συν\|ν) | moderation | moderat | * | 306b–311c. |
| στρατηγική | στρατηγ | generalship | general | * | 304e–305a. |
| ὁ νεώτερος Σωκράτης | - | Young Socrates | - | - | A real person of that name, no relation. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| βασιλεύς | βασιλ | king | king\|royal | * | |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| νόμος | νομ(οσ\|ου\|ω\|ον\|οι\|ων\|οισ\|ουσ)(?!\w) | law | law | * | |
| γυμναστική | γυμναστικ | physical training | train | * | As plato2. |

## The advisory entries

**The myth** (268d–274e) has its own vocabulary of turning: ἀνακύκλησις and
περιφορά 'revolution', ἀφιέναι 'let go'. The world is spoken of as a living
creature and 'it' is the right pronoun.

**The bond** (δεσμός, 309b–310e) is 'bond', and the warp and woof are the hard
and the soft temperaments: keep the weaving terms consistent with 281a–283a.

## Register

The Visitor of plato11 goes on, teasing his young partner now and then and
checking his own method aloud. Young Socrates is eager, agrees quickly and is
corrected for it (262a, 277a, 283b). The myth is told as a story to children who
are nearly grown.
