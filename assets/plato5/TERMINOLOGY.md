# plato5 terminology standard

Governed renderings for the English *Meno*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow
`assets/plato1/TERMINOLOGY.md` to `assets/plato4/TERMINOLOGY.md`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ἀρετή | αρετ | virtue | virtue | * | The dialogue's subject. 'Virtue' even of a slave or a child (71e–72a). |
| διδακτός | διδακτ | can be taught | taught\|teach | * | 'Can virtue be taught?' and 'teachable'. |
| διδάσκαλος | διδασκαλ | teacher | teach | * | |
| μαθητής | μαθητ(α\|ησ\|ην\|ων\|η(?!τ)) | pupil | pupil | * | Against διδάσκαλος, 89d–96c. |
| μαθητός | μαθητο | can be learned | learn | * | 70a. |
| μανθάνειν | μαθησ(ισ\|ιν)\|μανθαν | learning | learn\|understand | * | 'Learn' wherever recollection is at issue. Μανθάνω in a reply is 'I understand'. |
| ἀνάμνησις | αναμν | recollection | recollect | * | 81c–86b, 98a. Noun and verb. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| δόξα | δοξ(ασ\|αν\|ων\|ησ\|α)(?!\w) | opinion | opinion | * | 'True opinion' and 'right opinion': see below. |
| ὀρθός | ορθ | right | right\|correct | * | |
| ἀληθής | αληθ(ησ\|εισ\|εσ\|ει\|εια) | true | tru | * | Of opinions. The replies ἀληθῆ λέγεις and ὡς ἀληθῶς are free. |
| φρόνησις | φρονησ(ισ\|ιν\|εωσ\|ει)(?!\w) | practical wisdom | wisdom | * | As plato1. What virtue is argued to be, 88b–89a. |
| σοφός | σοφ(ο\|ω\|ια\|οι) | wise | wis\|clever | * | Not σοφιστής. |
| σοφιστής | σοφιστ | sophist | sophist | * | |
| ὑπόθεσις | υποθεσ | hypothesis | hypothes | * | 86e–89c, from geometry. |
| θεῖος | θει(ο\|α\|ων\|ουσ)(?!\w) | divine | divine | * | At 81b of the poets, at 99c–d of seers and statesmen. |
| θεία μοῖρα | θει\w+ μοιρ | divine dispensation | divine dispensation | * | 99e, 100b. The title of the last division. |
| ψυχή | ψυχ | soul | soul | * | As plato1. |
| εἶδος | ειδ(οσ\|η)(?!\w) | form | form | * | As plato1. What makes all the virtues virtues (72c–e). |
| δικαιοσύνη | δικαιοσυν | justice | justice | * | As plato1. |
| ἀδικία | αδικ(ι\|ω) | injustice | unjust\|injust\|wrong | * | |
| σωφροσύνη | σωφροσυν | moderation | moderat | * | As plato1. |
| ἀνδρεία | ανδρει(?!οσ) | courage | courage | * | As plato1. |
| ὠφέλιμος | ωφελ | beneficial | benefi | * | Noun, verb and adjective. |
| βλαβερός | βλαβ\|βλαπτ | harmful | harm | * | Against ὠφέλιμος. |
| σχῆμα | σχημα | shape | shape | * | 73e–76a. Not 'figure', which is wanted for the drawings in the sand. |
| χρῶμα | χρ(ωμα\|οα) | colour | colour | * | |
| στερεός | στερε | solid | solid | * | |
| πέρας | περα(σ\|τ) | limit | limit | * | 75e–76a. |
| τετράγωνον | τετραγων | square | square | * | 82b–85b. |
| γραμμή | γραμμ | line | line | * | 82c–85b. |
| διάμετρος | διαμετρ | diagonal | diagonal | * | 85b. |
| νάρκη | ναρκ | stingray / numb | stingray\|numb | * | 80a–d. The fish that numbs. One Greek root for the fish and for what it does; English needs two. |
| πόλις | πολι(σ\|ν)(?!\w) | city | city | * | As plato1. |
| ἐπιθυμεῖν | επιθυμ | desire | desir | * | 77b–78b. |
| ἀγαθόν | αγαθ | good | good | * | As plato1. |
| κακόν | κακ(ο(?!υργ\|δαιμ)\|ω\|α) | bad | bad\|evil | * | |
| εὐδοξία | ευδοξι | good opinion | opinion | * | 99b. A pun on true opinion, which the English should keep. |
| χρησμῳδός | χρησμῳδ | soothsayer | soothsay | * | 99c. |
| θεόμαντις | θεομαντ | seer | seer | * | 99c. |
| καλόν | - | fine | - | - | As plato2. 77b in particular: 'desiring fine things'. Where it only agrees, 'beautiful' or 'good' may be right. |
| παῖς | - | boy | - | - | See below. |
| δύναμις | - | power | - | - | 'Capacity' at 78c is wrong: virtue is said to be a power. |
| καλὸς κἀγαθός | - | gentleman | - | - | 92e–93a: 'fine upstanding men'. Not 'gentleman'. |
| τέχνη | (?<!α)τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |

## The advisory entries

**δόξα.** Socrates says ἀληθὴς δόξα, 'true opinion', and ὀρθὴ δόξα, 'right
opinion', without a difference. Follow his adjective each time. The verb δοξάζειν
is 'to hold an opinion'; δοκεῖν is 'to seem' or 'to think'.

**παῖς.** The speaker is labelled 'Slave'. Socrates addresses him ὦ παῖ, which
is how anyone addressed a slave of any age: 'boy'. Meno's other attendants are
'servants' or 'people of his' (82a–b).

**στιγ- and the drawing.** Socrates draws in the sand as he speaks. Keep his
pointing words ('this one here', 'from this corner') as vague as the Greek:
nothing in the text says which line he means, and the English must not either.

## Register

Meno is young, rich and spoiled, used to being courted, and better at repeating
what Gorgias said than at thinking. Socrates teases him about it and flirts a
little. The slave gives short, sure, wrong answers and then honest ones. Anytus
is curt, and by 94e he is threatening. The geometry must be plain enough to
follow with a pencil.
