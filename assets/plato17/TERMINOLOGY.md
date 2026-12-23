# plato17 terminology standard

Governed renderings for the English *Theages*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato16`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| σοφός | σοφ(ο\|ω\|ια\|οι\|η) | wise | wis\|clever | * | 121d–126d. What Theages wants to be. |
| σοφιστής | σοφιστ | sophist | sophist | * | |
| συνουσία | συνουσ\|συνειν\|συνεστ\|συνων\|συνοντ | company, being with | company\|with\|associat | * | 126d–131a: being in Socrates's company. |
| δαιμόνιον | δαιμον | divine sign | divine | * | 128d–131a. As plato3. |
| τυραννίς | τυρανν | tyranny | tyran | * | 124e–126a. |
| ἄρχειν | αρχ(ειν\|ουσι\|οντ\|ομεν\|ων\|εισ\|ει)(?!ισ) | rule | rul\|govern\|command | * | 123b–126c. |
| ἐπιδιδόναι | επιδ(ιδ\|ω\|ο) | make progress | progress\|improv | * | 129e–130e. |
| ὠφελεῖν | ωφελ | benefit | benefi | * | 127d–130e. |
| πολιτικός | πολιτικ | political, statesman | politic\|states | * | 126a–127a. |
| συμβουλή | συμβουλ | advice | advi\|counsel | * | 122a–c. |
| καλὸς κἀγαθός | - | fine and good man | - | - | 127a, 128b. As plato5. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |

## Register

Demodocus is an old country gentleman, worried about money and about his son.
Theages is a stubborn boy who gets teased. The stories of the divine sign
(128d–130e) are told gravely.
