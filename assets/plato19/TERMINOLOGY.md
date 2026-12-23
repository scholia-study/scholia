# plato19 terminology standard

Governed renderings for the English *Lesser Hippias*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato18`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ψευδής | ψευδ | liar, lie, false | lie\|liar\|lying\|fals | * | 365b–372a. |
| ἀληθής | αληθ | truthful, true | tru | * | 365b–370e. |
| πολύτροπος | πολυτροπ | wily | wil | * | 364c–365b, 369e: Homer's word for Odysseus, 'of many turns'. |
| ἑκών | εκ(ων\|ουσ\|οντ)(?!\w*τ[οα]σ\b) | willingly | willing | * | 370e–376b. |
| ἄκων | ακ(ων\|ουσ\|οντ) | unwillingly | unwilling | * | 370e–376b. |
| δυνατός | δυνατ | able, capable | able\|capab\|power\|possib | * | 365d–368a. |
| δύναμις | δυναμ(ισ\|ιν\|ει\|εωσ) | power | power\|abil | * | |
| ἀμείνων | αμειν | better | better | * | |
| βελτίων | βελτι | better | better\|best | * | Same rendering as ἀμείνων. |
| κακουργεῖν | κακουργ | do harm | harm | * | 365e–373c. As plato4. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι\|μ\|ζ) | craft | craft | * | As plato1. Never 'art'. |
| σοφός | σοφ(ο\|ω\|ια\|οι\|η\|ην)(?!σ?τ) | wise | wis\|clever\|skill | * | |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| ἀδικεῖν | αδικ | do wrong, injustice | wrong\|unjust\|injust | * | As plato2. |
| δικαιοσύνη | δικαιοσυν | justice | justice | * | As plato1. |
| ἀγαθόν | αγαθ | good | good | * | As plato1. |

## Register

Hippias is pompous and hurt when he is tripped up. Socrates grows more and more
apologetic as his conclusion grows more and more outrageous, and is honestly
troubled by it at the end (372a–373a, 376b–c).
