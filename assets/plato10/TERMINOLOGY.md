# plato10 terminology standard

Governed renderings for the English *Theaetetus*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato9`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ἐπιστήμη | επιστημ | knowledge | know | * | The dialogue's subject. As plato1. |
| αἴσθησις | αισθη(σ\|τ) | perception | percei\|percept\|sens | * | 151e–187a. 'Sense' only for a single sense or organ. |
| αἰσθάνεσθαι | αισθαν | perceive | percei\|sens\|notice | * | Same rendering as αἴσθησις. |
| δόξα | δοξ(ασ\|αν\|ων\|ησ\|α\|αι)(?!\w) | judgment | judg | * | 'Judgment', not the 'opinion' of plato5: here it is the result of an act of the soul, δοξάζειν (189e–190a), and needs an English verb beside it. |
| δοξάζειν | δοξα(ζ\|σει\|σαι\|στ) | judge | judg | * | Same rendering as δόξα. |
| κριτής | κριτ(η\|ησ\|ην\|αι\|ων)(?!\w)\|κριτηρ | judge / criterion | judge\|criteri | * | 160c, 178b–179b. Same rendering as δοξάζειν; the sense is clear where it occurs. |
| λόγος | - | account / argument | - | - | 'Account' from 201c on, where it is what must be added to true judgment. Elsewhere 'argument' or 'theory'. |
| μέτρον | μετρ(ον\|ου\|ω\|α)(?!\w) | measure | measure | * | 152a and after: 'of all things a human being is the measure'. |
| ἄνθρωπος | - | human being | - | - | In Protagoras's saying always 'a human being'. Not 'man'. |
| φαντασία | φαντασ | appearance | appear | * | 152c, 161e. Same rendering as φαίνεσθαι, which it names. |
| κίνησις | κινη(σ\|τ) | motion | motion\|mov | * | 153a–183b. |
| γίγνεσθαι | - | come to be | - | - | Against εἶναι, 'be', 152d–157c: 'nothing ever is, but is always coming to be'. |
| οὐσία | ουσι(α\|ασ\|αν\|ᾳ)(?!\w) | being | being\|property | * | At 144c–d it is an estate, "property". Otherwise 155e, 160b, 172b, 177c–179b, 185c–186e. |
| μαιεύεσθαι | μαι(ε\|α\|ων\|ω) | midwife | midwi\|deliver | * | 149a–151d, 157c, 160e, 184b, 210b–d. |
| ἀνεμιαῖος | ανεμιαι | wind-egg | wind | * | 151e, 157d, 161a, 210b: an egg with nothing in it. |
| ἐκμαγεῖον | εκμαγει | block of wax | wax\|block | * | 191c–196c. |
| κήρινος | κηρ(ι\|ο) | wax | wax | * | 191c–197d. |
| περιστερεών | περιστερ | aviary / pigeon | aviar\|pigeon\|dove | * | 197c–200c. |
| στοιχεῖον | στοιχει | element | element\|letter | * | 201e–208c: 'letter' of the alphabet, 'element' of things; the argument needs both. |
| συλλαβή | συλλαβ | syllable | syllabl\|complex | * | 202b–208a. |
| ψευδής | ψευδ | false | fals\|lie\|untru | * | |
| ἀλλοδοξία | αλλοδοξ | mistaking one for another | mistak\|other | * | 189b–191a. 'Other-judgment' if a noun is wanted. |
| ῥέω | (ρε(ι\|ον\|ο)\|ροη)(?!\w) | flow, flux | flow\|flux | * | 160d, 179d–183b. |
| θαυμάζειν | - | wonder | - | - | 155c–d: where philosophy begins. |
| δικαστήριον | δικαστ | court, jury | court\|jur\|judge | * | 172c–177b, 201a–c. |
| μνήμη | μνημ(η\|ησ\|ην\|ῃ)(?!\w) | memory | memor | * | 163d–166b, 191d–194d. |
| ὁμοίωσις θεῷ | - | becoming like god | - | - | 176b. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |

## The advisory entries

**ἕξις, ἔχειν, κεκτῆσθαι.** 197b–200c turns on possessing a thing without having
it in hand: 'possess' for κεκτῆσθαι and 'have' for ἔχειν, without exception.

**τὸ μὴ ὄν** in 188c–189b is 'what is not'.

**The digression** (172c–177b) uses 'free man' and 'slave' literally of the two
lives.

## Register

Theaetetus is sixteen or so, quick, modest and honest, and sees where the
argument is going sooner than most. Theodorus is an old mathematician who wants
to be left out of it. Socrates speaks for the absent Protagoras at 166a–168c in a
voice that is not his own: proud and lecturing. Eucleides and Terpsion in the
frame are two friends out of breath.
