# plato14 terminology standard

Governed renderings for the English *Alcibiades I*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato13`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ἐπιμελεῖσθαι | επιμελ | care for, take care of | care\|caring | * | 119a–135e. Noun and verb: caring for oneself. |
| γνῶθι σαυτόν | γνω(ναι\|θι) (σ\|ε)?αυτον | know yourself | know | * | 124b, 129a, 130e–133c: the Delphic inscription. |
| αὐτὸ τὸ αὐτό | - | itself | - | - | 129b, 130d: 'what "itself" itself is', without the quotation marks. Keep the oddity. |
| συμφέρον | συμφερ | advantageous | advantage | * | 113d–118a, against δίκαιον. |
| βουλεύεσθαι | βουλευ | deliberate | deliberat\|counsel\|advis\|consider | * | 106c–114a. συμβουλεύειν is 'advise'. |
| συμβουλεύειν | συμβουλ | advise | advi\|counsel | * | |
| καλόν | - | fine | - | - | 113b–116d, against αἰσχρόν. Of Alcibiades himself 'handsome'. |
| αἰσχρόν | αισχρ | shameful | shame\|ugl\|disgrac | * | |
| ἄγνοια | αγνο(ι\|ε) | ignorance | ignoran\|not know\|unaware\|don't know | * | 117a–118c. |
| ὁμόνοια | ομονο | being of one mind | one mind | * | 126c–127d. |
| φιλία | φιλια | friendship | friend | * | 126c–127d. |
| χρῆσθαι | - | use | - | - | 129c–130a: the user and what he uses. |
| σωφροσύνη | σωφρο(συν\|ν) | moderation | moderat | * | 131b, 133c–134d. |
| εὐδαίμων | ευδαιμ | happy | happ | * | 134a–e, 105c. |
| ἐραστής | εραστ\|ερ(ων\|ωσ)(?!\w) | lover | lov | * | 103a–104e, 131c–132a, 135e. |
| δαιμόνιον | - | divine | - | - | 103a, 'something divine that holds me back'. As plato3. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| δίκαιος | δικαι(ο\|ω\|α)(?!σ(?!υ)) | just | just\|right | * | As plato1. Noun, adjective and adverb. |
| πόλις | πολι(σ\|ν)(?!\w) | city | cit | * | As plato1. Never 'state'. |
| γυμναστική | γυμναστ | gymnastics, gymnastic | gymnastic | * | Not 'physical training' as in plato2: 108a–d needs an adjective to set beside 'musical'. |

## The advisory entries

**ὄψις and the pupil** (132d–133c). κόρη is both 'girl, doll' and 'pupil of the
eye'. English 'pupil' keeps only one half; translate 'pupil' and leave the pun.

## Register

Alcibiades is not yet twenty, rich, beautiful and sure he will rule the world.
Socrates has followed him in silence for years and now speaks. He is patient,
provoking and affectionate. The account of the Spartan and Persian kings
(121a–124b) is a set piece in a mock-grand manner.
