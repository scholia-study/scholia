# plato7 terminology standard

Governed renderings for the English *Laches*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato6`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ἀνδρεία | ανδρει(α\|ασ\|αν\|ᾳ)(?!\w) | courage | courage | * | The dialogue's subject. The noun. |
| ἀνδρεῖος | ανδρει(ο\|ω\|ουσ) | courageous | courage | * | Never 'brave' in the argument: noun and adjective must match. |
| καρτερία | καρτερ | endurance | endur | * | 192b–194a. Noun and verb. |
| φρόνιμος | φρονιμ | sensible | sensibl\|intelligen | * | 192c–193d: 'sensible endurance'. |
| ἄφρων | αφρ(ων\|ον\|οσ) | foolish | fool\|senseless | * | 192d–193d: against φρόνιμος. |
| δεινός | δειν(α\|ων\|οισ)(?!\w) | fearful | fear | * | 194e–199e: what courage knows. Elsewhere 'terrible' or 'clever'. |
| θαρραλέος | θαρραλε | what inspires confidence | confiden | * | 194e–199e: against δεινά. |
| θρασύς | θρασυ(?!μ) | rash | rash | * | 184b, 197a–c: rashness is not courage. |
| ἄφοβος | αφοβ | fearless | fearless | * | 197a–b. |
| μάχεσθαι ἐν ὅπλοις | - | fighting in armour | - | - | 178a–184c. The display the two fathers have just watched. |
| συμβουλεύειν | συμβουλ | advise | advi\|counsel | * | 178b–189d. Noun and verb. |
| μέρος | (μεροσ\|μορι) | part | part | * | 190c, 198a–199e: courage as part of virtue. |
| στρατηγός | στρατηγ | general | general\|command | * | |
| μάντις | μαντ(ισ\|εισ\|εων\|ι\|ιν)(?!\w) | seer | seer | * | 195e–196d, 199a. |
| ἐπιμέλεια | - | care | - | - | 179a–b, 187c–d: the fathers' neglected care of their sons. |
| παῖδες | - | sons / boys | - | - | 'Sons' when the fathers speak of their own, 'boys' of the age. |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| σοφός | σοφ(ο\|ω\|ια\|οι\|η\|ην)(?!σ?τ) | wise | wis\|clever\|skill | * | |
| ἀγαθόν | αγαθ | good | good | * | As plato1. |
| σωφροσύνη | σωφροσυν | moderation | moderat | * | As plato1; 198a, 199d. |

## The advisory entries

**λόγος and ἔργον.** Laches measures a man by whether his words are in tune with
his deeds (188c–189b): 'words' and 'deeds', and keep the musical figure.

## Register

Two generals and two worried fathers. Lysimachus is old, courteous and rambling.
Laches is blunt, quick to anger and suspicious of cleverness; Nicias is careful
and fond of distinctions, and Laches cannot stand it. Their quarrel at 195a–197c
should sound like one between old comrades.
