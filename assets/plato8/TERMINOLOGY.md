# plato8 terminology standard

Governed renderings for the English *Phaedrus*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato7`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ἔρως | ερω(σ\|τι\|τα\|τοσ)(?!\w) | love | love | * | Of the passion, and of the god Love. In the myth 'love' too, not 'Eros'. |
| μανία | μανια | madness | mad | * | 244a–257a: the four kinds. |
| μανῆναι | μαν(η\|εντ\|εισ)\|μαιν | be mad | mad | * | Same rendering as μανία: verb and noun answer each other. |
| σωφροσύνη | σωφρο(συν\|ν) | self-control | self-control\|moderat\|sane\|sober\|right mind\|in their senses | * | Here the opposite of the lover's madness, so 'self-control' or 'in his right mind' where plato1 has 'moderation'. |
| ὕβρις | υβρ | excess | excess\|outrag\|wanton\|unruly | * | 237e–238c: against σωφροσύνη. The bad horse (254c–e) is 'unruly'. |
| παιδικά | παιδικ | beloved | beloved\|darling | * | The boy who is loved. Not 'favourite'. |
| χαρίζεσθαι | χαρι(ζ\|σ(τ\|α\|θ)) | gratify, grant favours | favour\|gratif | * | Lysias' theme: whom a boy should gratify. Plain, not coy. |
| ὑπόμνησις | υπομν | reminder | remind | * | 274e–278a: what writing gives. |
| μνήμη | μνημ(η\|ησ\|ην\|ῃ)(?!\w) | memory | memor\|remember | * | 249c–275a: what writing takes. |
| ἀνάμνησις | αναμν(η\|ᾳ)\|αναμιμν | recollection | recollect\|remind\|recall | * | As plato5. |
| διαλεκτικός | διαλεκτικ | dialectician | dialectic | * | 266c, 276e. |
| συναγωγή | συναγωγ | collection | collect | * | 266b: against division. |
| διαίρεσις | διαιρ | division | divi | * | 265e–273e. Noun and verb. |
| πτερόν | πτερ | wing | wing\|feather\|plum | * | 246a–256e: the soul's. |
| ἡνίοχος | ηνιοχ | charioteer | charioteer | * | 246a–256e. |
| ἅρμα | αρμα | chariot | chariot | * | |
| φαρμακεία / φάρμακον | φαρμακ | drug | drug\|remed\|medicin\|Pharmac | * | 230d, 270b, 274e–275a: 'drug' is the default; writing is a drug for memory. At 229c a nymph's name, Pharmaceia. |
| εἴδωλον | ειδωλ | image | image\|phantom | * | 250d, 255d, 276a. |
| κάλλος | καλλ(οσ\|ουσ\|ει)(?!\w) | beauty | beaut | * | 249d–255c. |
| ψυχαγωγία | ψυχαγωγ | leading of souls | soul | * | 261a, 271c: what rhetoric is. |
| εἰκός | εικο(σ\|τα\|των\|τοσ)(?!\w) | likely, probable | likel\|probab\|plausib\|natural\|reasonabl | * | 267a, 272d–273d: the rhetoricians' 'what is likely'. Elsewhere 'reasonable'. |
| τὸ δαιμόνιον | - | divine sign | - | - | 242b–c. As plato3. |
| λόγος | - | speech | - | - | 'Speech' of the three speeches; 'discourse' of the written and living word (275d–277a); 'argument' where it is one. |
| παλινῳδία | - | recantation | - | - | 243b, 257a. Stesichorus took back his poem. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| ῥητορική | ρητορικ(η\|ην\|ησ\|ῃ)(?!\w) | rhetoric | rhetoric | * | As plato2. |
| ῥήτωρ | ρητωρ\|ρητορ(?!ικ) | orator | orator | * | As plato2. |
| ἐραστής | εραστ | lover | lover | * | |
| σοφός | σοφ(ο\|ω\|ια\|οι\|η\|ην)(?!σ?τ) | wise | wis\|clever\|skill | * | |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |

## The advisory entries

**σωφροσύνη.** This is the one dialogue where 'moderation' will not do for every
use. Socrates' second speech sets it against divine madness, so it is 'in his right mind'
at 244a–245b, and 'self-control' in the first two speeches.

**The three speeches.** Lysias' (230e–234c) is dry, orderly and mercenary, with
its repeated 'furthermore' (ἔτι δέ, καὶ μὲν δή). Socrates' first (237a–241d) is
neat and defined. His second (243e–257b) is the great one, a prose hymn. The
English must let a reader hear the difference.

## Register

A walk outside the walls on a hot day. Phaedrus is an enthusiast for speeches;
Socrates is playful, mock-inspired and then in earnest. The setting (229a–230c)
should be fresh and particular. In the myth keep the long periods and the
strangeness; do not explain the images. The love is between a man and a youth:
translate it as frankly and as soberly as the Greek does.
