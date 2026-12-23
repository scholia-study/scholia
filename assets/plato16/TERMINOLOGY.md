# plato16 terminology standard

Governed renderings for the English *Hipparchus*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato15`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| φιλοκερδής | φιλοκερδ | lover of gain | gain | * | The dialogue's subject. 'Lover of gain', 'gain-loving'. |
| κέρδος | κερδ | gain | gain | * | |
| ζημία | ζημι | loss | loss | * | 226e–232a: against gain. |
| ἄξιος | αξι(α\|ασ\|αν\|ον\|ου\|ω\|οσ)(?!\w) | worth | worth\|valu\|deserv | * | 225a–b, 231d–e: 'worth nothing'. |
| πονηρός | πονηρ | wicked | wicked\|bad\|worthless | * | 225a–227a, 232a–c. |
| χρηστός | χρηστ | good | good\|decent | * | 227a–232c. Same rendering as ἀγαθός. |
| ἐξαπατᾶν | εξαπατ | deceive | decei | * | 225d–229e. |
| κακόν | κακ | bad | bad\|evil\|harm | * | |
| τύραννος | τυρανν | tyrant | tyran | * | 229b–d. |
| Ἑρμῆς | - | herm | - | - | 228d–229b: the square stone pillars with the god's head. |
| ἀγαθόν | αγαθ | good | good | * | As plato1. Same rendering as χρηστός. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |

## Register

Two people in an unnamed place: Socrates and a friend who gets irritated and
accuses him of cheating (228a). The story of Hipparchus (228b–229d) is told with
a straight face.
