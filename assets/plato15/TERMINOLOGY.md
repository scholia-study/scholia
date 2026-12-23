# plato15 terminology standard

Governed renderings for the English *Alcibiades II*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato14`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| εὔχεσθαι | ευχ(ο\|ε\|η\|α\|ησ\|αι\|ασ)(?!ερ) | pray | pray | * | The dialogue's subject. Noun and verb. |
| φρόνιμος | φρονιμ | sensible | sensible | * | 138c–146c. |
| ἄφρων | αφρ(ων\|ον\|οσ) | foolish | fool\|folly | * | 138c–146c. ἀφροσύνη is 'folly'. |
| μαίνεσθαι | μαιν\|μανια | mad | mad | * | 138c–140d. |
| ἄγνοια | αγνοι | ignorance | ignoran | * | 143a–144d. |
| βέλτιστον | βελτιστ | best | best\|excellent | * | 144d–147a: 'knowledge of what is best'. |
| ὠφελεῖν | ωφελ | benefit | benefi | * | |
| βλάπτειν | βλαπτ\|βλαβ | harm | harm | * | |
| τυραννίς | τυρανν | tyranny | tyran | * | 141a–d. |
| θυσία | θυ(σι\|ω\|ειν)(?!\w*μ) | sacrifice | sacrific | * | 149a–151c. |
| Μαργίτης | μαργιτ | Margites | Margites | * | 147b–d. A comic hero. |
| μεγαλόψυχος | μεγαλοψυχ | high-minded | high-minded | * | 140c, 150c: a kind word for folly. |
| ἀχλύς | αχλυ | mist | mist | * | 150d–e. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul\|life | * | As plato1; at 141c–d, where Alcibiades would not give it up for any power, it is his "life". |
| πόλις | πολι(σ\|ν)(?!\w) | city | cit | * | As plato1. Never 'state'. |
| τέχνη | (?<!α)τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |

## Register

Alcibiades is older-sounding and more docile here than in plato14. The style is
plain and a little pedantic; do not improve it. The quotations from Homer and the
poets are to be given simply.
