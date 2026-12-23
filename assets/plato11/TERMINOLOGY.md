# plato11 terminology standard

Governed renderings for the English *Sophist*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato10`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| γένος | γεν(οσ\|ουσ\|ει\|η\|ων)(?!\w) | kind | kind\|class\|race\|family | * | Of the greatest kinds, 254b–259b, always 'kind'. |
| εἶδος | ειδ(οσ\|ουσ\|ει\|η\|ων\|εσι)(?!\w) | form / kind | form\|kind\|class\|sort | * | 'Form' at 246b–249d, of the friends of the forms, and 252a–255e; 'kind' in the divisions. |
| ἰδέα | ιδε(α\|ασ\|αν\|ᾳ)(?!\w) | form | form\|character | * | Same rendering as εἶδος. |
| τὸ ὄν | - | what is / being | - | - | See below. |
| τὸ μὴ ὄν | - | what is not | - | - | See below. Never 'non-being' or 'nothing'. |
| οὐσία | ουσι(α\|ασ\|αν\|ᾳ)(?!\w) | being | being\|substance\|property | * | 246a–262c. At 219–230 it can be 'property'. |
| κίνησις | κινησ | motion | motion\|chang | * | 248a–256e. |
| στάσις | στασ(ισ\|ιν\|εωσ\|ει)(?!\w) | rest | rest\|discord\|faction\|conflict | * | 249c–256e. At 228a–b a different word, 'discord'. |
| ταὐτόν | - | the same | - | - | 254d–259d. |
| θάτερον | - | the different | - | - | 254e–259d. 'Different' and never 'other', so that 'the different' can stand as a kind. |
| κοινωνία | κοινων | association | associat\|shar\|commun\|combin | * | 250b–260e. |
| μετέχειν | μετ(εχ\|ασχ\|εσχ\|εξ\|αλαμβ\|αλαβ) | partake | partak\|shar\|part | * | 251e–260d. |
| μείγνυσθαι | μει(γν\|κτ\|ξ)\|μιγν | mix | mix\|blend | * | 251d–260c. |
| διαίρεσις | διαιρ | division | divi\|distinguish | * | The method. Noun and verb. |
| ἀσπαλιευτής | ασπαλιευτ | angler | angl | * | 218e–221c. |
| θήρα | θηρ(α\|ᾳ\|ευ) | hunting | hunt\|prey\|catch | * | 219c–223b. |
| φάντασμα | φαντασ(μ\|τ) | appearance | appear | * | 234e–236c, 264a–267a: against εἰκών. |
| εἰκών | εικ(ων\|ον\|αστ\|οσι) | likeness | like | * | 235d–236c, 264c. The faithful copy. |
| εἴδωλον | ειδωλ | image | image | * | 234c–241e, 260c–268d: the genus of the two above. |
| δόξα | δοξ(ασ\|αν\|ων\|ησ\|α\|αι)(?!\w) | judgment | judg\|opinion\|belief | * | As plato10. 'Opinion' at 230b–e and 233c, of what people think they know. |
| δοξάζειν | δοξα(ζ\|σει\|σαι\|στ) | judge | judg\|opinion\|believ | * | Same rendering as δόξα. |
| ψευδής | ψευδ | false | fals\|lie\|untru | * | |
| ὄνομα | ονομα(?!ζ\|σ) | name / noun | name\|noun\|word | * | 'Noun' at 261d–262e, against ῥῆμα. |
| ῥῆμα | ρημα(?!τι) | verb | verb\|word\|phrase\|expression | * | 261e–263d. Elsewhere 'phrase'. |
| καθαρμός | καθα(ρ\|ι) | cleansing | clean\|purif\|pur | * | 226d–231b. |
| ἔλεγχος | ελεγχ | refutation | refut\|test\|examin | * | 230b–231b, 242a–b. Noun and verb. |
| διαλεκτικός | διαλεκτικ | dialectical | dialectic | * | 253d–e. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| σοφιστής | σοφιστ | sophist | sophist | * | |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| μίμησις | μιμη | imitation | imitat | * | As plato1. |
| γυμναστική | γυμναστικ | physical training | train | * | As plato2. |

## The advisory entries

**ὄν and μὴ ὄν.** The argument at 237a–259e lives on these participles, and an
English that says 'non-being' has already decided it. Use 'what is' and 'what is
not' for τὸ ὄν and τὸ μὴ ὄν; 'being' for οὐσία, and for τὸ ὄν only where it is
one of the kinds beside motion and rest (249d–256e). 'Is not' for οὐκ ἔστιν:
supply no predicate ('is not so', 'does not exist') unless the Greek has one.

**The divisions** (219a–231e, 264c–268d) give comic made-up names ending in -ική.
Render each as a short English description ('hunting on land') and give it the
same way in the summary that follows (223b, 224c–d, 226a, 231d–e, 268c–d).

## Register

The Visitor from Elea is courteous, methodical and dry, with some deadpan humor
in the divisions. Theaetetus is the same bright boy as in plato10 and answers
briefly. Vary his assents as the Greek does and no more. Socrates speaks only at
the start.
