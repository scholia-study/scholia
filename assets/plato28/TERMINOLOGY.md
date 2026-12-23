# plato28 terminology standard

Governed renderings for the English *Apology*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato27`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| σοφός | σοφ(?!ιστ) | wise, wisdom | wis | * | Adjective and noun, of the experts as of the god. The irony is lost if the word varies. |
| σοφιστής | σοφιστ | sophist | sophist | * | |
| ἀμαθία | αμαθ | ignorance | ignoran | * | |
| διαβολή | διαβ(ολ\|αλλ) | slander | slander | * | Noun and verb. What Socrates says he is really up against. |
| κατήγορος | κατηγορ(οσ\|οι\|ων\|ουσ\|οισ) | accuser | accus | * | The verb is 'accuse'. |
| γραφή | γραφ(η\|ην) | indictment | indict | * | As plato3. |
| ἀπολογεῖσθαι | απολογ | defend oneself, defence | defen | * | |
| διαφθείρειν | διαφθ(ειρ\|αρ) | corrupt | corrupt | * | As plato3. |
| δαίμων | δαιμον(εσ\|ασ) | spirit | spirit | * | 27c–28a. Never 'demon' or 'daimon'. |
| δαιμόνια | δαιμονια | things to do with spirits | spirit | * | 24c–27e. See below. |
| ἄθεος | αθεο | godless | godless | * | 26c, once. |
| χρησμός | χρησμ(οσ\|ον\|ου\|ω)(?!δ) | oracle | oracle | * | μαντεῖον and μαντεία at 21c–29a too. |
| ἐξετάζειν | (αν)?εξετα | examine | examin | * | With ἀνεξέταστος, 'unexamined' (38a). |
| ἐπιμελεῖσθαι | επιμελ | care for, take care of | care\|caring | * | 29d–41e. |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| φιλοσοφεῖν | φιλοσοφ | do philosophy | philosoph | * | |
| θορυβεῖν | θορυβ | make a disturbance | disturb | * | 17d–30c, a refrain. |
| ἐναντιοῦσθαι | (εναντιου\|ηναντι) | oppose | oppos | * | 31d–40c: what the sign does. |
| σημεῖον | σημει | sign | sign | * | 40b–41d. |
| μάρτυς | μαρτυ(ρα\|ρεσ\|ρασ\|σ)(?!η) | witness | witness | * | |
| ἑκών / ἄκων | - | willingly / unwillingly | - | - | 25d–26a, 37a. As plato19. |
| δικαστής | δικαστ(αι\|ασ\|ου\|ων) | judge | judge | * | See below. |
| εὐδαίμων | ευδαιμ | happy | happ | * | As plato2. |
| δίκαιος | - | just | - | - | 'Right' or 'fair' where it is only what is proper, as in 'what he says seems fair'. |
| ἀδικεῖν | - | do wrong | - | - | As plato2. 'Socrates does wrong' in both indictments (19b, 24b). |
| ὁ θεός | - | the god | - | - | Never 'God'. |
| τὸ δαιμόνιον | - | divine sign | - | - | 40a. As plato3. At 31c–d 'something divine and of the spirits'. |
| φρόνησις, φρόνιμος | - | good sense, sensible | - | - | 22a, 29e, 36c. Kept apart from σοφία. |
| χρήματα | - | money | - | - | 'Wealth' only at 30b, where it is a condition and not coin. |
| τιμᾶσθαι | - | propose (a penalty) | - | - | 36b–38b, with ἀντιτιμᾶσθαι, 'propose in return'. ἀξία is 'what I deserve'. |
| πολυπραγμονεῖν | - | meddle | - | - | 31c. |

## The advisory entries

**Forms of address.** ὦ ἄνδρες Ἀθηναῖοι is 'men of Athens' and bare ὦ ἄνδρες is
'gentlemen', each time. ὦ ἄνδρες δικασταί is 'judges'. Socrates withholds that
last title until 40a and says there why, so nothing earlier in his mouth may
call the court 'judges' as an address. Meletus uses it at 26d.

**δικαστής** is 'judge', never 'juror': 40a and 41a play on the name and those who
deserve it.

**δαιμόνια and δαίμονες** (24b–28a). The refutation runs: whoever believes there
are things to do with horses believes in horses; so whoever believes there are
things to do with spirits believes in spirits. Keep 'things to do with …'
identical for men, horses, flute-players and spirits, and use it in the
indictment too: 'other, new things to do with spirits'.

**νομίζειν θεούς** is 'believe in gods', and with εἶναι 'believe there are gods'.
ἡγεῖσθαι in the same argument is also 'believe'.

**Meletus' name** is played on with μέλει and ἀμέλεια (24c–26b): one word for all,
'care', 'cared', 'lack of care'.

**εἰδέναι / οἴεσθαι** (21b–23b, 29a–b): 'know' against 'think one knows'. Check
every negative.

## Register

A man of seventy talking to a crowd in his ordinary voice, as he says he will: long
loose sentences, breaking off and starting again, never a set piece. Playful with
Meletus, plain about his own death. Keep the breaks in the sentence (`—`) as breaks.
