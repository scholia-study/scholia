# plato22 terminology standard

Governed renderings for the English *Minos*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato21`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| νόμος | νομ(οσ\|ου\|ω\|ον\|οι\|ων\|οισ\|ουσ)(?!\w) | law | law | * | The dialogue's subject. Custom as well as statute: 'law' throughout. |
| νομίζειν | νομιζ | hold, accept | accept\|held\|hold\|law | * | 313b–316b. Plays on νόμος: 'what is accepted'. |
| δόγμα | δογμα | decree | decree\|resol | * | 314b–c. |
| δόξα | δοξ(ασ\|αν\|ησ\|α)(?!\w) | opinion | opinion | * | 314c–315a. |
| τὸ ὄν | - | what is | - | - | 315a–317d: 'law wishes to be the discovery of what is'. |
| ἐξεύρεσις | εξευρ | discovery | discover | * | 315a–b, 317d. |
| νομοθέτης | νομοθετ | lawgiver | lawgiver | * | 318c–321b. |
| δίκαιος | δικαι(ο\|ω\|α) | just | just | * | |
| νομεύς | νομευ | herdsman | herdsm\|shepherd | * | 317e–318a, 321c. Plays on νέμειν, 'distribute'. |
| διανέμειν | (δια)?νεμ(?!εσ) | distribute | distribut\|apportion | * | 317d–318a, 321c–d. |
| βασιλεύς | βασιλ | king | king\|royal | * | Same row as above. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| πόλις | πολι(σ\|ν)(?!\w) | city | cit | * | As plato1. Never 'state'. |
| σοφός | σοφ(ο\|ω\|ια\|οι\|η\|ην)(?!σ?τ) | wise | wis\|clever\|skill | * | |

## Register

Socrates and an unnamed friend. Brisk question and answer, then a speech in
defence of Minos (318d–321b) that corrects the tragedians.
