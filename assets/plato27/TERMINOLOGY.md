# plato27 terminology standard

Governed renderings for the English *Parmenides*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato26`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| τὸ ἕν | - | the one | - | - | Lowercase. 'One' where it is a predicate: 'if it is one'. |
| τἆλλα | - | the others | - | - | 'The others', as a fixed phrase, for τἆλλα and τὰ ἄλλα τοῦ ἑνός. |
| τὰ πολλά | - | the many, many things | - | - | |
| ἰδέα | ιδε(α\|αν\|ασ\|αι\|αισ\|ων)(?!\w) | form | form\|character | * | As plato1. Never 'idea'. |
| γένος | - | kind | - | - | |
| οὐσία | ουσι(α\|ασ\|αν\|αι)(?!\w) | being | being | * | Never 'substance' or 'essence'. The infinitive εἶναι: 'to be', 'being'. |
| μετέχειν | μετεχ\|μετεσχ\|μετασχ | share in | shar\|partak | * | Never 'participate'. The noun μέθεξις: 'sharing'. |
| μεταλαμβάνειν | μεταλαμβ\|μεταλαβ\|μεταληψ | get a share of | shar\|partak | * | |
| ὅμοιος | ομοι(ο\|ω\|α)(?!σ?τ) | like | like | * | |
| ἀνόμοιος | ανομοι(ο\|ω\|α)(?!σ?τ) | unlike | unlike | * | |
| ὁμοιότης | ομοιοτη | likeness | likeness | * | |
| ἀνομοιότης | ανομοιοτη | unlikeness | unlikeness | * | |
| ταὐτόν | - | the same | - | - | |
| ἕτερον | - | different | - | - | 'Other' only where English needs it, and never where τἆλλα stands beside it. |
| ἴσος | ισ(οσ\|ον\|ου\|ω\|α\|ων\|οισ)(?!\w) | equal | equal | * | |
| μέγεθος | μεγεθ | largeness | larg\|size | * | 131d–132b, 149d–150e. |
| σμικρότης | σμικροτη | smallness | small | * | |
| πρεσβύτερος | πρεσβυτερ | older | older | * | |
| νεώτερος | νεωτερ | younger | younger | * | |
| πέρας | περα(σ\|τ) | limit | limit | * | |
| ἄπειρος | απειρ | unlimited | unlimited\|without limit\|infinit\|inexperienc | * | |
| κινεῖσθαι | - | move, be in motion | - | - | Of any change at 138b–c; ἑστάναι: 'be at rest'. |
| τὸ ἐξαίφνης | εξαιφνησ | the instant | instant\|sudden | * | 156d–157b. |
| παράδειγμα | παραδειγμ | pattern | pattern | * | 132d. |
| νόημα | νοημα | thought | thought | * | 132b–c. |
| χωρίς | χωρισ(?!μ) | separate, apart | separat\|apart | * | |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| εἶδος | ειδ(οσ\|ουσ\|ει\|η\|ων\|εσι)(?!\w) | form / kind | form\|kind | * | 'Form' where it is what many things share; 'kind' where things are being sorted. |

## The advisory entries

**The forms.** εἶδος, ἰδέα and the phrase αὐτὸ καθ᾽ αὑτό ('itself by itself').
αὐτὴ ὁμοιότης: 'likeness itself'.

**One and being.** Part two turns on the difference between 'if it is one' (εἰ ἕν
ἐστιν, 137c) and 'if one is' (ἓν εἰ ἔστιν, 142b). The order of the Greek words
matters: keep it. Never write 'exists' for ἔστιν; write 'is'. The negative
hypotheses, 160b–166c: 'if one is not'.

## Register

Part one is a courteous conversation: Socrates young and eager, Zeno a little
embarrassed by his early book, Parmenides old, kind and severe. Part two is the
barest argument Plato wrote. Render it as barely: the same word for the same word
every time, no variation for elegance, no added explanation. The short replies
(ἀνάγκη, ναί, πῶς γὰρ οὔ;) vary as the Greek varies them.
