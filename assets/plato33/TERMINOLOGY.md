# plato33 terminology standard

Governed renderings for the English *Protagoras*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato31`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| σοφιστής | σοφιστ(?!ικ) | sophist | sophist | * | As plato5. |
| σοφός, σοφία | σοφ(?!ι(στ\|ζ)) | wise, wisdom | wis | * | As plato1. The title given to Protagoras (309c–310a) and one of the five parts of virtue. |
| ἀρετή | αρετ | virtue | virtue | * | As plato5. |
| διδακτός | διδακτ | can be taught | taught\|teach | * | As plato5. 319a–361c. |
| διδάσκαλος, διδάσκειν | διδασκ | teacher, teach | teach\|taught\|school | * | |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. 330b, 345b, 350a–361b. |
| ἀμαθία | αμαθ | ignorance | ignoran | * | As plato28. 357d–360d. |
| σωφροσύνη | σωφρ | moderation | moderat\|sense | * | As plato1. σωφρονεῖν: 'be moderate'. See below for 332a–333d. |
| ἀφροσύνη | αφρο(συν\|ν) | folly, foolish | fol\|fool | * | 332a–333b. |
| δικαιοσύνη | δικαιοσυν | justice | just | * | As plato1. |
| ὁσιότης, ὅσιος | (αν)?οσι | piety, pious | pious\|piety | * | As plato3. 325a–359b. |
| ἀνδρεία | ανδρει | courage | courag | * | As plato7. 349d–360e. |
| θαρραλέος, θαρρεῖν | θαρρ | confident | confiden | * | As plato7. 349e–360b. The bad kind too: the argument asks how it differs from courage. |
| δειλός | δειλ | coward | coward | * | 359c–360d. |
| δεινός | - | fearful / terrible, clever | - | - | See below. |
| δέος, φόβος | (δεοσ\|φοβοσ\|φοβον\|φοβουσ)(?!\w) | fear, dread | fear\|dread | * | δέος 'dread' and φόβος 'fear' at 358d–e, where Prodicus tells them apart. |
| ἡδονή | ηδον | pleasure | pleas | * | 351b–358b. |
| ἡδύς | - | pleasant | - | - | τὰ ἡδέα: 'pleasant things'. |
| λύπη | λυπ(η\|ησ\|ην\|ων\|ασ\|ῃ\|εισ)(?!ρ) | pain | pain | * | 351b–358b. ἀνιαρός: 'painful' too. |
| ἀγαθόν | αγαθ(?!ω\b\|ων(α\|οσ)\|οκλ) | good | good | * | As plato1. The address ὠγαθέ: 'my good man'. |
| κακόν | κακ(ο(ν\|σ\|υ\|ι\|ισ\|υσ)\|α\|ω\|ων\|ωσ\|ια)(?!\w) | bad | bad\|evil\|wrong\|harm\|ill | * | 'Bad' from 351b to 358e without exception. |
| καλός | - | fine | - | - | See below. |
| αἰσχρός | αισχρ | shameful | shame\|ugl | * | As plato31. |
| ἡττᾶσθαι | ηττ(ωμ\|ασθ) | be overcome | overcome\|weaker | * | 352d–357e. ἥττω εἶναι ἑαυτοῦ (358c): 'be weaker than oneself'. |
| μετρητικὴ τέχνη | μετρητικ | craft of measurement | measur | * | 356d–357d. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft\|skill | * | As plato1. |
| πολιτικὴ τέχνη | πολιτικ | craft of politics, political | politic\|citizen\|civic | * | 319a, 322b–324d. |
| εὐβουλία | - | good judgment | - | - | 318e: what Protagoras teaches. |
| αἰδώς | αιδω | respect | respect | * | As plato3. 322c–d, 329c. Paired with δίκη, 'justice'. |
| μόριον | μορι | part | part | * | 329d–359a: the parts of virtue. |
| πρόσωπον | προσωπ | face | face | * | 329d–330b, 359a. |
| χαλεπός | χαλεπ(ον\|οσ\|η\|ην\|ου\|ωτ) | hard | hard\|difficult\|trouble | * | 'Hard' from 339a to 347a without exception. See below. |
| γενέσθαι / ἔμμεναι | - | become / be | - | - | 339a–345c. The reading of the whole poem rests on it. |
| ἑκών | εκων(?!\w) | willingly | willing | * | As plato19. 345d–346e, 358c–e. |
| ἐπιμέλεια | επιμελ | care, practice | care\|caring\|practi | * | 323c–328e. As plato28. |
| βραχυλογία, μακρολογία | (βραχυ\|μακρο)λογ | speaking briefly / at length | brie\|brev\|short\|length\|long | * | 329b, 334e–335c. At 343b 'Laconic brevity'. |
| διαλέγεσθαι | - | talk, have a discussion | - | - | 'Discussion' where it is set against speech-making (334c–338e). |
| μῦθος, λόγος | - | story, argument | - | - | 320c, 324d, 328c: Protagoras offers one, then the other. |
| δημιουργός | δημιουργ(ο\|ω) | craftsman | craftsm | * | As plato29. |
| ξένος | - | foreigner, friend from abroad | - | - | 'Foreigner' of Protagoras in Athens (309c, 316c). |
| ποιητής | ποιητ(?!εο) | poet | poet | * | 316d–347e. |
| καλὸς κἀγαθός | - | gentleman | - | - | As plato5. |

## The advisory entries

**καλός** is 'fine': of acts, of poems and speeches ('finely said'), and against
'shameful' in the argument on courage (349e, 359e–360b). Of Alcibiades (309a–c) and of
handsome boys it is 'handsome' or 'beautiful'. The adverb, as an answer, is 'well'.

**δεινός.** At 341a–b Prodicus scolds Socrates for calling a good man 'terribly wise',
since what is terrible is bad; so the everyday compliment must have been 'terrible' or
'terribly' there. In the argument on courage (359c–360d) τὰ δεινά are 'what is
fearful', as in plato7. Elsewhere 'clever' or 'formidable'.

**χαλεπόν** is 'hard'. At 341b–d Prodicus is made to say that a man from Ceos means 'bad'
by it, so one English word has to run through the whole of the poem and its
explanation.

**εἶναι and γενέσθαι.** 'To become good is hard' (Simonides), 'to be good is hard'
(Pittacus). Prodicus says that being and becoming are not the same (340b). Quote each
in the same words every time it comes back. ἔμμεναι is an old form of εἶναι: simply
'be'.

**σωφροσύνη at 332a–333d.** 'Moderation' and 'folly' are both opposites of one another
and the text argues from it. σωφρόνως πράττειν is 'act with moderation', ἀφρόνως 'act
with folly' or 'foolishly'. At 333d σωφρονεῖν is glossed εὖ φρονεῖν: 'be moderate' is
'have good sense'.

**Prodicus's distinctions** (337a–c, 340a–b, 358a–e) come in pairs that must differ in
English and be used consistently: κοινός / ἴσος 'impartial' / 'equal'; ἀμφισβητεῖν /
ἐρίζειν 'dispute' / 'quarrel'; εὐδοκιμεῖν / ἐπαινεῖσθαι 'be esteemed' / 'be praised';
εὐφραίνεσθαι / ἥδεσθαι 'be glad' / 'be pleased'; βούλεσθαι / ἐπιθυμεῖν 'want' /
'desire'.

**The names in the myth.** Prometheus and Epimetheus are Forethought and Afterthought.
At 361d Socrates plays on it with προμηθούμενος: 'taking forethought'.

**Names.** Hippocrates, Callias, Alcibiades, Critias, Prodicus, Hippias, Paralus,
Xanthippus, Agathon, Pausanias, Eryximachus, Phaedrus, Simonides, Pittacus, Scopas.

## Register

Socrates tells the whole thing to a friend the same day, and enjoys it. The house of
Callias (314c–316a) is comedy with Homer in it: the lines from the *Odyssey* are worked
into the sentence, and stay there. Protagoras is grand, courteous and practised, first in
a fable, then in a set speech with rounded periods, and short-tempered when he is made to
answer briefly. Prodicus splits words, Hippias is florid (337c–338b): both are parodies
and should be heard as such, without a wink from the translator. Alcibiades is blunt.
Socrates' reading of the poem is a long leg-pull done with a straight face.
