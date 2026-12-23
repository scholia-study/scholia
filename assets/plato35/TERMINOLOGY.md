# plato35 terminology standard

Governed renderings for the English *Letters*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the dialogues follow the `TERMINOLOGY.md` of
`assets/plato1` to `assets/plato34`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| φιλοσοφία | φιλοσοφ | philosophy, do philosophy | philosoph | * | |
| σοφός | σοφ | wise, wisdom | wis | * | Adjective and noun. |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. The fourth of the five at 342a–343e. |
| εἴδωλον | ειδωλ | image | image | * | 342b, 343c. The third of the five: a drawn or turned circle. |
| ὄνομα | ονομα(?!ζ\|στ) | name | name | * | The first of the five at 342a–343b. |
| σύγγραμμα | συγγραμμ | treatise | treatise | * | 341c, 344c. |
| τύραννος, τυραννίς | τυρανν | tyrant, tyranny | tyran | * | Never softened to 'ruler'. |
| βασιλεύς, βασιλεία | βασιλ(ε\|ικ) | king, kingship | king\|royal | * | The King of Persia is 'the King'. |
| δημοκρατία | δημοκρατ | democracy | democra | * | |
| ὀλιγαρχία | ολιγαρχ | oligarchy | oligarch | * | |
| πολιτεία | πολιτει | constitution | constitution | * | As plato1. 'The constitution of that time' for a regime. 'Statesmanship' at 320d, where it is a quality of the man. |
| ἰσονομία | ισονομ | equality under the law | equal | * | 326d, 336d. |
| νομοφύλαξ | νομοφυλακ | guardian of the laws | guardian | * | 356d. |
| νόμος | νομ(οσ\|ου\|ον\|οι\|ουσ\|ων\|οισ\|ῳ)(?!\w) | law | law | * | |
| δουλεία, δοῦλος | (κατα)?δουλ | slavery, slave | slave\|enslav\|slavish | * | |
| ἐλευθερία | ελευθερ | freedom, free | free\|liberat | * | |
| διαβολή | διαβ(ολ\|αλλ) | slander | slander | * | As plato28. Verb and noun. 'Under accusation' at 318c, where Dionysius, the accuser, is speaking. |
| ἑταῖρος, ἑταιρία | εταιρ | companion, companionship | companion\|friend | * | 'Friends' only in the greetings of the Seventh and Eighth, as in the headings. |
| συμβουλή, συμβουλεύειν | συμβουλ(?!η(θ\|σ)) | advice, advise | advi | * | |
| ἐπιστολή | επιστολ | letter | letter | * | |
| παιδεία | παιδε | education | educat | * | |
| ἀκρόπολις | ακροπολ | acropolis | acropolis | * | Of Syracuse. |
| πελταστής | πελταστ | peltast | peltast | * | 348e, 349c. |
| μισθοφόρος | μισθοφορ | mercenary | mercenar | * | |
| δικαστής | δικαστ(αι\|ασ\|ησ\|ην\|ου) | judge | judge | * | As plato28. |
| θεία μοῖρα | (θει\w+ μοιρ\|μοιρ\w+ θει) | divine dispensation | divine dispensation | * | 312e, 326b. As plato5. |
| σώφρων | - | moderate | - | - | As plato31. |
| ἔμφρων, νοῦν ἔχων | - | sensible, with sense | - | - | |
| φρόνησις | - | practical wisdom | - | - | 335d, 345b. 'Wisdom' at 310e, 'understanding' at 344b beside νοῦς. |
| νοῦς | - | reason | - | - | As plato30, in 342c–344b. The idiom νοῦν ἔχειν is 'have sense'. |
| λόγος | - | account | - | - | See below. |
| δόξα | - | opinion, reputation | - | - | 'True opinion' at 342c. In the First to Third and Seventh often what people think of a man. |
| τὸ ποιόν τι / τὸ τί | - | what a thing is like / what it is | - | - | 342e–343c. |
| ξένος, ξενία | - | guest-friend, guest-friendship | - | - | 'Foreign' of troops and advice. |
| οἰκεῖος | - | family, relative; akin; one's own | - | - | 'Family' in the greetings. |
| φίλος | - | friend | - | - | |
| δίκαιος | - | just | - | - | 'Fair', 'right' only for what is proper. |
| σπουδαῖος, σπουδή | - | serious, seriousness | - | - | 344c–d plays on it: the same word each time. |
| συνουσία | - | being together, company | - | - | |
| εὐδαίμων | - | happy | - | - | As plato2. |
| χρήματα | - | money | - | - | 'Property' only where Dion's whole estate is meant (345c–350b). |
| δαίμων | - | spirit | - | - | 336b, 'some spirit or avenging power'. |

## Greetings and farewells

εὖ πράττειν at the head of a letter is 'do well': `Plato to Dionysius: do well.` It is
the greeting Plato defends at 315a–c against χαίρειν, 'be joyful', so the phrase must
be recognizable there and wherever a letter plays on it (Fourth, Seventh, Eighth).
The verb inside a sentence may still be 'fare' or 'act' if the sentence needs it.
ἔρρωσο is 'Farewell.' and εὐτύχει 'Good fortune to you.'

## λόγος

In the digression (342a–344b) it is 'account', the second of the five, and 'account'
again where the same sentence plays on it (343b). Elsewhere 'what is said', 'argument',
'words', 'story' or 'account', as the sentence asks; λόγος against ἔργον is 'word'
against 'deed'.

## Persons and places

Andromedes, Archedemus, Archippus, Archytas, Aristocritus, Aristodorus, Ariston, Baccheius,
Bryson, Cebes, Coriscus, Cratinus, Cratistolus, Dion, Dionysius (father and son bear
the name: 'the elder' only where the Greek has it), Echecrates, Erastus, Eudoxus,
Euphraeus, Eurybius, Gelo, Hegesippus, Helicon, Heraclides, Hermias, Hiero,
Hipparinus, Iatrocles, Isocrates, Lamiscus, Laodamas, Leochares, Leptines, Lycophron,
Lysiclides, Myronides, Perdiccas, Philaedes, Philagrus, Philistides, Philistion,
Philonides, Phrynion, Polyxenus, Speusippus, Terillus, Theodotes, Timotheus, Tison. Syracuse,
Syracusans; Tarentum, Tarentines; the Locrians; Messene; Siceliots for the Greeks of
Sicily and Sicels for its native people; Opicans; Carthaginians.

## Register

Thirteen letters, not one voice, and an English reader should hear a letter in each. A
man of standing writes to rulers and friends: courteous, guarded, sometimes stiff,
sometimes hurt. The First is bitter. The Thirteenth is chatty and full of errands and
sums. The Seventh is an old man's defence of his life, in long, winding sentences that
break off and come back; keep each sentence whole, but build it from clear English
clauses, and let the reader always know who 'he' is. No contractions, except sparingly
in the Thirteenth. The advice of Dion in the Eighth (355a–357d) is a speech to the
Syracusans, solemn and direct.
