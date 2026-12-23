# plato32 terminology standard

Governed renderings for the English *Phaedo*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato31`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ψυχή | ψυχ(η\|α\|ῃ\|ω)(?!ρ) | soul | soul | * | As plato1. 'It', not 'she'. |
| σῶμα | σωμα(?!τοειδ) | body | bod | * | |
| σωματοειδής | σωματοειδ | bodily | bodil\|body | * | 81b–83d. What clings to the soul. |
| θάνατος | θανατ(οσ\|ον\|ου\|ω) | death | death\|dead\|die\|dying | * | |
| ἀποθνῄσκειν, τεθνάναι | (αποθν\|τεθν) | die, be dead | die\|dying\|dead\|death | * | Two things: dying (the change) and being dead (the state). 64a and 71c–72d need both. |
| ἀθάνατος | αθανα | immortal | immortal | * | As plato31. |
| ἀνώλεθρος | ανωλεθρ | indestructible | indestructib | * | 88b–107a. Its own word, kept apart from ἀπόλλυσθαι, 'perish'. |
| ἀπόλλυσθαι | - | perish | - | - | 70a–106e. διαφθείρεσθαι: 'be destroyed'. |
| θνητός | θνητ(ο\|ω)(?!ειδ) | mortal | mortal | * | |
| θεῖος | θει(ον\|ου\|ῳ\|οσ\|οτ) | divine | divin | * | 80a–95c. |
| φιλοσοφία, φιλόσοφος | φιλοσοφ | philosophy, philosopher | philosoph | * | φιλομαθής: 'lover of learning'. |
| φρόνησις | φρονησ(ισ\|ιν\|εωσ\|ει)(?!\w) | wisdom | wisdom\|wise | * | What philosophers long for (66e–69c, 79d). plato1's 'practical wisdom' would be wrong here, and plato28's 'good sense' too small. At 111b of the people on the true earth. |
| σοφία | - | wisdom, learning | - | - | Only seven times. At 96a the 'learning' about nature. At 101e 'cleverness'. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. 73c–76c, 96b. |
| δόξα, δοξάζειν | δοξα(ζ\|ι\|σ)?(?!ν) | opinion | opin\|belie\|judg\|reput | - | 81b–84a, 96b. |
| αἴσθησις | αισθησ | sense, perception | sens\|percept\|percei | * | 'The senses' (65a–83c). A single act of it: 'perception'. |
| λογισμός | λογισμ | reasoning | reason | * | 66a, 79a, 84a. |
| νοῦς | - | mind | - | - | 97c–98c, of Anaxagoras. The idiom νοῦν ἔχειν: 'have sense'. προσέχειν τὸν νοῦν: 'attend'. |
| διάνοια | - | thought | - | - | 65e–66a, 79a. |
| εἶδος | ειδ(οσ\|ουσ\|ει\|η\|ων)(?!\w) | form / kind | form\|kind\|shape | * | 'Form' from 102b on, of what things are named after; 'kind' at 79a–d; the soul was 'in human form' (73a, 76c, 92b). Never 'idea'. |
| ἰδέα | ιδε(α\|ασ\|αν\|ᾳ)(?!\w) | form | form\|shape | * | As plato1. 104b–105d. At 108d and 109b of the earth's 'shape'. |
| αὐτὸ τὸ … | - | the … itself | - | - | See below. |
| οὐσία | ουσι(α\|ασ\|αν\|ᾳ)(?!\w) | being | being | * | 65d, 76d, 78d, 92d, 101c. As plato10. Never 'essence'. |
| ἴσος | ισο(σ\|ν\|ι\|υ\|ισ\|τησ)(?!\w) | equal | equal\|even | * | 74a–75d. 109a: evenly balanced. |
| ἀνάμνησις | αναμ(ν\|ιμν) | recollection | recollect\|remind\|recall\|remember | * | As plato5. 72e–77a, 91e–92d. Passive or with a cause: 'be reminded of'. |
| μάθησις, μανθάνειν | μαθησ(ισ\|ιν\|εωσ)(?!\w) | learning | learn | * | |
| ἐναντίος | εναντι(ον\|ου\|ω\|α\|ων\|οισ\|οτ\|οσ)(?!\w*θ) | opposite | oppos\|contrar\|contradict | * | 70e–72a, 102d–106a. The first argument is about opposite things, the last about the opposites themselves (103b). |
| γένεσις | γενεσ(ισ\|ιν\|εισ\|εωσ\|ει\|εσιν) | coming to be | coming\|come\|becom\|process | * | As plato13. 70c–72d, 95e–101c. With φθορά: 'coming to be and passing away'. |
| αἰτία, αἴτιον | αιτι(α\|ασ\|αν\|ᾳ\|ον)(?!\w) | cause | cause\|reason\|responsib\|blam | * | 96a–101c. As plato13. |
| ὑπόθεσις | υποθεσ | hypothesis | hypothes | * | As plato5. 92d, 94b, 101d, 107b. |
| μετέχειν | μετ(εχ\|εσχ\|ασχ) | share in | shar\|partak | * | As plato27. 93d–102b. μετάσχεσις: 'sharing'. |
| παρουσία, κοινωνία | - | presence, communion | - | - | 100d. Socrates leaves the word open. |
| ἁρμονία | αρμονι | attunement | attun | * | See below. plato31 and plato30 have 'harmony'. |
| καθαρός, κάθαρσις | καθα(ρ\|ι) | pure, purification | pur\|clean\|clear | * | 65e–69d, 80d–83e, 108b–114c. |
| ἐπιθυμία | επιθυμ | desire | desir | * | |
| ἡδονή | ηδον | pleasure | pleas | * | |
| λύπη | λυπ(η\|ησ\|ην\|ων\|ασ\|αι\|αισ\|ῃ)(?!\w) | pain | pain\|distress\|grief | * | |
| ἀρετή | αρετ | virtue | virtue\|goodness | * | As plato1. 68c–69b, 93b–94a. |
| ἀνδρεία | ανδρει | courage | courag\|brave | * | |
| σωφροσύνη | σωφρ | moderation | moderat | * | As plato1. 68c–69c. |
| δικαιοσύνη | δικαιοσυν | justice | justice | * | |
| λόγος | - | argument / account | - | - | See below. |
| μισολογία, μισόλογος | μισολογ | hatred of argument | argument | * | 89d. With μισανθρωπία, 'hatred of people'. The two must match. |
| ἀντιλογικός | αντιλογ | arguing on both sides, contradictor | argu\|contradict\|disput | * | 90c, 101e. |
| ὁρατός | ορατ | visible | visib | * | 79a–83c. |
| ἀιδής | - | invisible | - | - | 79a–81c. The Greek plays it against Ἅιδης, 'Hades' (80d, 81c). Say 'Hades, the invisible' where the play is made, and nothing more. |
| μονοειδής | μονοειδ | uniform | uniform\|one form\|single | * | 78d, 80b, 83e. |
| σύνθετος | (α)?συνθετ | composite | compos\|compound\|put together | * | 78c, 86a, 92a. |
| ἄρτιος | αρτι(οσ\|ου\|ον\|α\|ω)(?!\w) | even | even | * | 103e–106c. |
| περιττός | περιττ | odd | odd\|superflu\|unusual\|extra | * | 103e–106c. |
| φάρμακον | φαρμακ | poison | poison\|drug | * | 57a, 63d, 115a–117e. Never 'hemlock', which the Greek does not say. |
| μαντική | μαντ(ικ\|ει) | prophecy | prophe\|divin | * | 84e–85b, 111b. |
| δαίμων | δαιμ(ων\|ον(?!ι)) | spirit | spirit | * | As plato9. 107d–108c, 113d. The one allotted to each of us. δαιμόνιος (99c): 'more than human'. |
| μῦθος, μυθολογεῖν | μυθ(?!ῳ(?!\w)) | story, tell stories | story\|stories\|tale\|fable | * | 60c–61e (Aesop: 'fable'), 70b, 110b, 114d. In the Homer line at 94d `μύθῳ` is 'words' and is not counted. |
| Ἅιδης | αιδ(ησ\|ου\|ην\|η)(?!\w) | Hades | hades | * | 'In Hades'. Not 'the underworld'. |

## The advisory entries

**αὐτὸ τὸ καλόν** and the like: 'the beautiful itself', 'the equal itself', 'the just
itself'. The Greek is an adjective with 'itself', and the argument at 74a–c turns on
'equal' being the same word of sticks and of the equal itself. 'Equality', 'beauty' and
'largeness' only where the Greek has the abstract noun (ἰσότης, μέγεθος, σμικρότης). The
seal at 75d, αὐτὸ ὃ ἔστι, is 'what it itself is', the same every time (65d, 74b, 75b,
78d, 92d).

**ἁρμονία** is the tuning of a lyre's strings (85e–95a), a state of the instrument, and
not notes sounding together. 'Attunement' everywhere in the dialogue, also of what
Cebes calls Harmonia the Theban (95a), where the goddess's name must stay
recognizable: 'Harmonia'. ἁρμόζειν: 'tune'.

**λόγος** is 'argument' of what is argued (84c–91c, 100a), 'account' of what one gives of
a thing (76b, 95d), 'discussion' or 'talk' of the conversation. At 99e the λόγοι in which
Socrates looks for the truth are 'accounts'. At 89b–91c it must be 'argument'
throughout, or the fear of an argument's dying has no sense.

**ἐπίστασθαι, εἰδέναι, γιγνώσκειν** are all 'know'. σαφῶς εἰδέναι: 'know clearly'.

**Exchange of tags.** ἦ δ’ ὅς is 'he said' and ἔφη 'he said'; the Greek is not varied, so
neither is the English.

**The god**, singular, is Apollo at 60c–61b, 85b, 58b. Elsewhere 'god' as in plato28.
Oaths: νὴ Δία 'yes, by Zeus'; ἴττω Ζεύς (62a) is Cebes in his own dialect, and the text
says so. A country turn of phrase, not a spelling joke.

**Names.** Phaedo, Echecrates, Simmias, Cebes, Crito, Apollodorus, Phaedondas,
Xanthippe, Evenus, Philolaus, Anaxagoras. Tartarus, Acheron, Pyriphlegethon, Cocytus,
Styx, Acherusian Lake, Oceanus.

## Register

Phaedo tells it to people who loved the man and were not there. He is exact, quiet and
never sentimental; the restraint is what makes the last pages work, so add no feeling
the Greek leaves out. Socrates is cheerful, a little teasing, and more in earnest than
anyone. Cebes is dry and hard to satisfy, Simmias gentle and diffident, Crito practical
and anxious. The long passages on purification (64a–69e) and on the earth (108c–114c)
rise, but by the length of the sentence and not by grand words. The death (115a–118a)
is told in the plainest words there are.
