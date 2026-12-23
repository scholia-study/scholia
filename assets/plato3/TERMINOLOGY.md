# plato3 terminology standard

Governed renderings for the English *Euthyphro*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the *Republic* and the *Gorgias* follow
`assets/plato1/TERMINOLOGY.md` and `assets/plato2/TERMINOLOGY.md`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ὅσιος | οσι(?!οτη) | pious | pious | * | The dialogue's subject. τὸ ὅσιον is 'the pious' or 'what is pious', not 'piety': the argument at 10a–11b is about the thing so described. |
| ὁσιότης | οσιοτη | piety | piety | * | The abstract noun only. |
| ἀνόσιος | ανοσι(?!οτη) | impious | impious | * | |
| ἀνοσιότης | ανοσιοτη | impiety | impiety | * | |
| εὐσεβής | ευσεβ | reverent | reveren | * | Plato pairs it with ὅσιος at 5c and 12e, so it needs its own English word. The noun is 'reverence'. |
| ἀσεβής | - | irreverent | - | - | See below. |
| θεοφιλής | θεοφιλ | god-loved | god-loved | * | One compound for one compound. The argument at 10d–11a sets it against ὅσιον and against φιλεῖται, 'is loved'. |
| θεομισής | θεομισ | god-hated | god-hated | * | |
| προσφιλής | προσφιλ | dear | dear | * | Euthyphro's own wording at 6e: 'dear to the gods'. Kept apart from θεοφιλής. |
| φίλος + dative | - | dear | - | - | Same rendering as προσφιλής. 8b and 15b: φίλον τοῖς θεοῖς is 'dear to the gods', as προσφιλές is, so that the return to the second answer at 15b–c can be heard. Not 'loved by', which is φιλεῖται. |
| εἶδος | ειδοσ | form | form | * | As plato1. |
| ἰδέα | ιδεα | form | form | * | Same rendering as εἶδος, as in plato1. |
| παράδειγμα | παραδειγμα | model | model | * | 6e. |
| δίκαιος | δικαι | just | just | * | As plato1. |
| σοφία | σοφ(ι\|ο\|ω) | wisdom | wis | * | Covers 'wise'. Socrates uses it of Euthyphro with irony; the irony is lost if the word varies. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| τέχνη | τεχνη | craft | craft | * | As plato1. The noun only. |
| θεραπεία | θεραπε | tending | tend | * | Noun and verb. One word for gods, horses, dogs and cattle alike (13a–c), or the refutation does not work. |
| ὑπηρετική | υπηρε | service | serv | * | What θεραπεία is replaced by at 13d; the two must not blur. |
| ἀπεργασία | απεργασ | producing | produc | * | What a service helps to bring about (13d–14a). |
| ἐμπορική | εμπορ | trade | trad | * | 14e. |
| ὠφελία | ωφελ | benefit | benefi | * | |
| κεχαρισμένος | κεχαρισμεν | pleasing | pleasing | * | Against ὠφέλιμον and φίλον at 15b. |
| ἀμφισβητεῖν | αμφισβητ | dispute | disput | * | |
| δέος | δεοσ | fear | fear | * | |
| αἰδώς | αιδ(ω\|ου\|ει) | respect | respect | * | The quotation at 12b and the argument on it. Not 'reverence', which is εὐσέβεια here. |
| μέρος | (μεροσ\|μορι) | part | part | * | |
| διαφθείρειν | διαφθειρ | corrupt | corrupt | * | Meletus' charge. |
| γραφή | γραφ(η\|εσθ) | indictment | indict | * | The public action. Excludes γραφεύς 'painter' (6b). |
| δίκη | - | suit | - | - | See below. |
| ἀδικεῖν | - | do wrong | - | - | As plato2: 'do wrong' or 'act unjustly'. |
| οὐσία | - | being | - | - | 11a, against πάθος. |
| πάθος | - | something that happens to it | - | - | 11a. Plain words: Socrates' complaint is that Euthyphro reports what befalls the pious, not what it is. |
| ὑπόθεσις | - | hypothesis | - | - | 11c, once. |
| ἔργον | - | work | - | - | 13e–14a, what the gods achieve; elsewhere 'deed'. |
| δαιμόνιον | - | divine sign | - | - | 3b, once. Never 'demon'. |

## The advisory entries

**ἀσεβής** is 'irreverent' where it stands against εὐσεβής (5c), but ἀσέβεια is
also the name of the offence in Athenian law, and there it is 'impiety'.

**δίκη** is a private suit, a trial, or a penalty (δίκην διδόναι, 'pay the
penalty'). At 2a Euthyphro says δίκη and Socrates corrects him to γραφή, so
those two must differ in the English: 'suit' and 'indictment'.

## Register

Two men talking outside a court. Euthyphro is confident and rather pleased with
himself; Socrates is courteous and never drops the irony. Keep the logic at
10a–11b plain: passive against active, and the same English verb throughout.
