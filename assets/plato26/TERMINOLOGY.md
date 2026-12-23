# plato26 terminology standard

Governed renderings for the English *Lysis*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato25`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| φίλος | φιλ(οσ\|οι\|ον\|ου\|ω\|ων\|οισ\|ουσ\|α)(?!\w) | friend, dear | friend\|dear\|love | * | See the advisory note. |
| φιλία | φιλι(α\|ασ\|αν)(?!\w) | friendship | friend | * | |
| ἐχθρός | εχθρ | enemy | enem\|hat\|hostil | * | |
| ὅμοιος | ομοι(ο\|ω\|α)(?!σ?τ) | like | like\|alike\|similar | * | 214a–216b, 222b–c. |
| ἐναντίος | εναντι | opposite | opposite\|contrary | * | 215e–216b. |
| οἰκεῖος | οικει | belonging to one, one's own | belong\|own\|close | * | 221e–222d. 'What belongs to us'. |
| ἐπιθυμία | επιθυμ | desire | desir | * | 217c–221e. |
| ἐραστής | εραστ | lover | lover | * | |
| παιδικά | παιδικ(α\|ων\|οισ)(?!\w) | the boy one loves | boy\|belove\|darling | * | 204d–206c, 210e, 222a. At 211a and e.g. 'childlike', παιδικῶς is another word. |
| ἕνεκα | - | for the sake of | - | - | 218d–220e. |
| εἴδωλον | ειδωλ | phantom | phantom\|image | * | 219d. |
| σοφός | σοφ(ο\|ω\|ια\|οι\|η\|ην)(?!σ?τ) | wise | wis\|clever\|skill | * | |
| ἀγαθόν | αγαθ | good | good | * | As plato1. |
| κακόν | κακ(οσ\|ον\|ου\|ω\|α\|ων\|οισ\|οι\|ουσ)(?!\w) | bad | bad\|evil\|harm | * | |
| δοῦλος | δουλ(ο\|ευ\|ει) | slave | slave | * | |
| ὠφέλιμος | ωφελ | beneficial | benefi | * | Noun, verb and adjective. |
| εὐδαίμων | ευδαιμ | happy | happ | * | As plato2. Never 'flourishing'. |

## The advisory entries

**φίλος** is the whole difficulty of the dialogue. It is a noun ('friend') and an
adjective ('dear', of things as well as people), and φιλεῖν is 'to love'. Use
'friend' wherever the English allows it, 'dear' of things and where the sense is
passive, and 'love' for φιλεῖν. Where Socrates passes from one to the other the
reader must be able to see it: keep the same English word through one argument.

**πρῶτον φίλον** (219c–220b) is 'the first thing that is dear', then 'first friend'
as in the heading.

## Register

Socrates among boys at a wrestling school. The boys are quick, shy and giggling;
Hippothales is hopelessly in love; Ctesippus teases him. Light and fast. Socrates
speaks to children, so the words are short even when the argument is hard.
