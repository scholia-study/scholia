# plato21 terminology standard

Governed renderings for the English *Cleitophon*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato20`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| προτρέπειν | προτρ(ε\|ο)\|προυτρεπ | urge on, exhort | urg\|exhort | * | 408c–410e: what Socrates's speeches do. |
| ἐπιμέλεια | επιμελ | care | care\|caring | * | 407b–410e. |
| ἔργον | εργον | work, product | work\|product | * | 409a–e: what a craft makes. |
| ὁμόνοια | ομονο | being of one mind | one mind | * | 409e–410a. As plato14. |
| ὁμοδοξία | ομοδοξ | agreement in opinion | opinion | * | 409e. |
| φιλία | φιλι | friendship | friend | * | 409d–e. |
| ἑταῖρος | - | companion | - | - | 408c, 409d. |
| δικαιοσύνη | δικαιοσυν | justice | justice | * | As plato1. |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| γυμναστική | γυμναστικ | physical training | train | * | As plato2. |
| πολιτική | - | statesmanship | - | - | 408b: a craft. As plato12. |

## Register

Cleitophon does nearly all the talking: polite, exact and disappointed. The
speech he quotes from Socrates (407b–e) is delivered in the high manner, like a
god on the stage machine, and should be.
