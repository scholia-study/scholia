# plato13 terminology standard

Governed renderings for the English *Philebus*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato12`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ἡδονή | ηδον | pleasure | pleasur | * | One of the two contestants. |
| φρόνησις | φρονησ(ισ\|ιν\|εωσ\|ει)(?!\w)\|φρονησε | thought | thought\|wisdom\|intelligen | * | The other. Wider here than plato1's 'practical wisdom': all exercise of the mind. The verb φρονεῖν is 'to think'. |
| νοῦς | (νουσ\|νουν\|νου\|νω)(?!\w) | mind | mind\|sense\|attent | * | Paired with φρόνησις, 28a–31a and 59b–66b. |
| λύπη | λυπ | pain | pain\|distress\|griev | * | 31b–55a, against ἡδονή. ἀλγηδών is 'ache' or 'pain'. |
| ἄπειρον | απειρ(?!ηκ\|γ) | unlimited | unlimited\|inexperienc\|infinit | * | 15b–31a. 'Inexperienced' is the other ἄπειρος. |
| πέρας | περα(σ\|τ) | limit | limit | * | 16c–31a. |
| μεικτός | μει(κτ\|ξ\|γν\|χθ)\|συμμει\|μιγν | mixed, mixture | mix\|blend | * | 23c–64e. |
| αἰτία | αιτι(α\|ασ\|αν\|ᾳ\|ον\|ου\|ω)(?!\w) | cause | cause\|responsib\|reason | * | 23d–31a, 64c–65a. |
| μέτρον | μετρ(ον\|ου\|ω\|ιο\|ιοτ) | measure | measure\|moderat | * | 24c–66b. |
| γένεσις | γενεσ(?!θ) | coming to be | coming\|come to be\|comes to be\|come into\|comes into\|generation\|becom\|birth | * | 26d–27b, 53c–55c. Against οὐσία. |
| οὐσία | ουσι(α\|ασ\|αν\|ᾳ)(?!\w) | being | being | * | 26d, 32b, 53c–54d. |
| δόξα | δοξ(ασ\|αν\|ων\|ησ\|α\|αι)(?!\w) | judgment | judg\|opinion\|belief | * | As plato10. 36c–42a. |
| δοξάζειν | δοξα(ζ\|σει\|σαι\|στ) | judge | judg\|believ | * | Same rendering as δόξα. |
| ἀληθής | αληθ | true | tru\|real | * | |
| ψευδής | ψευδ | false | fals\|untru | * | 36c–44a. |
| ἐπιθυμία | επιθυμ | desire | desir | * | 34c–35d and after. |
| μνήμη | μνημ(η\|ησ\|ην\|ῃ)(?!\w) | memory | memor | * | 21c, 33c–39a, 60d. |
| ἀνάμνησις | αναμν | recollection | recollect\|remind | * | As plato5. 34b–c. |
| αἴσθησις | αισθησ | perception | percept\|percei\|sens | * | As plato10. |
| γένος | γεν(οσ\|ουσ\|ει\|η)(?!\w) | kind | kind\|class\|race | * | |
| εἶδος | ειδ(οσ\|ουσ\|ει\|η\|ων\|εσι)(?!\w) | form / kind | form\|kind\|class\|sort | * | As plato11. |
| καθαρός | καθαρ | pure | pur\|clean | * | 52c–59d. |
| φθόνος | φθον | envy | env\|begrudg\|malic | * | 47e–50d. Of a neighbour's troubles. |
| γελοῖος | γελοι | laughable | laugh\|ridic\|absurd | * | 48a–50b. |
| διαλεκτική | διαλεκτ | dialectic | dialectic | * | 17a, 57e. |
| αὐτάρκεια | - | self-sufficiency | - | - | 67a. ἱκανός is 'sufficient', τέλεος 'complete' (20d and after). |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| ἀγαθόν | αγαθ | good | good | * | As plato1. |

## The advisory entries

**The long sentences** of the late style (15d–16a, 16c–17a, 58a–59d, 63d–64a) are
knotted in Greek. Keep them single, but make the English construe; use dashes and
semicolons freely.

## Register

Philebus has lost interest and lies back, speaking up now and then to sulk.
Protarchus has taken over his case, is loyal to pleasure at first and fair-minded
in the end. Socrates is brisk and less ironic than in the early dialogues.
