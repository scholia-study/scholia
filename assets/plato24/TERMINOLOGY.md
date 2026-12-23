# plato24 terminology standard

Governed renderings for the English *Critias*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato23`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| θεός | - | god | - | - | 'The gods' and their names in the usual English form: Poseidon, Athena, Hephaestus. |
| Ἀτλαντίς | ατλαντ | Atlantis, Atlantic | Atla | * | 108e, 113c–114b. |
| νῆσος | νησ(οσ\|ου\|ον\|ω) | island | island | * | 113c–117e. |
| στάδιον | σταδι | stade | stade | * | 113c–118e. Not converted. |
| πλέθρον | πλεθρ | plethron | pleth | * | 115d–118c. Not converted; plural 'plethra'. |
| ὀρείχαλκος | ορειχαλκ | orichalcum | orichalcum | * | 114e–119d. |
| τάφρος | ταφρ | canal, ditch | canal\|ditch | * | 118c–e. |
| διῶρυξ | διωρυ | channel | channel | * | 115d, 118d–e. |
| τροχός | τροχ(ο\|ω) | ring | ring\|wheel | * | 113d–116a, 117c. The rings of land and sea. |
| ἱερόν | ιερ(ο\|α\|ω) | temple, sacred | temple\|sacred\|holy\|sanctuar\|priest | * | |
| φύλαξ | φυλακ | guard | guard | * | 110d, 112d, 117c–d. As plato1, but these are soldiers: 'guardian' of the Athenians, 'guard' of the Atlanteans. |
| μέτριος | - | due measure | - | - | |
| ἀρετή | αρετ | virtue | virtue\|excellence\|fertility | * | As plato1; "excellence" or "fertility" of land and water (110e, 113c, 117a–b). |
| πόλις | πολι(σ\|ν)(?!\w) | city | cit | * | As plato1. Never 'state'. |
| βασιλεύς | βασιλ | king | king\|royal | * | |

## The advisory entries

**Numbers and measures** are exact in the Greek and must be exact in the English,
written out in words.

## Register

Critias tells an old family story with a historian's care for detail and some
grandeur. The introduction (106a–108d) is a courteous rivalry between speakers.
The text breaks off in the middle of a sentence at 121c: so must the English.
