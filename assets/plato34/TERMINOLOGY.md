# plato34 terminology standard

Governed renderings for the English *Euthydemus*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato33`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| σοφιστής | σοφιστ | sophist | sophist | * | As plato5. 277e τῶν ἱερῶν τῶν σοφιστικῶν: 'the sophists' rites'. The Hydra (297c) is a lady sophist. |
| σοφός, σοφία | σοφ(?!ι(στ\|ζ)) | wise, wisdom | wis | * | As plato1. Of the brothers too, however ironical. πάσσοφος (271c): 'wise in everything'. |
| φιλοσοφία | φιλοσοφ | philosophy | philosoph | * | |
| ἀρετή | αρετ | virtue | virtue | * | As plato5. 273d–285b. |
| διδακτός | διδακτ(?!εο) | can be taught | taught\|teach | * | As plato5. 274e, 282c. |
| διδάσκαλος, διδάσκειν | διδα(σκ\|ξ) | teacher, teach | teach\|taught | * | |
| ἐπιστήμη | επιστημ(?!ον\|ων) | knowledge | know | * | As plato1. |
| ἐπίστασθαι | (ηπιστ(ω\|α\|ησ)\|επιστ(ησ\|α(?!ντ))) | know | know | * | See below: the arguments of 276a–277c and 293b–297b need the one word. |
| ἐπιστήμων | επιστημ(ον\|ων)(?!\w*ικ) | knowing, one who knows | know | * | 293c–297a. ἀνεπιστήμων: 'not knowing'. |
| ἀμαθής, ἀμαθία | αμαθ | ignorant, ignorance | ignoran | * | As plato28. |
| μανθάνειν | - | learn (understand) | - | - | See below. |
| ἀγαθόν | αγαθ(?!ω\b\|ων(α\|οσ)\|οκλ) | good | good | * | As plato1. |
| κακόν | κακ(ο(ν\|σ\|υ\|ι\|ισ\|υσ)\|α\|ω\|ων\|ωσ\|ια)(?!\w) | bad, badly | bad\|evil | * | κακῶς λέγειν (284c–285a): see below. |
| καλός | - | fine / beautiful | - | - | See below. |
| εὖ πράττειν | - | do well | - | - | 278e–282a. The whole argument starts from it. |
| εὐδαίμων, εὐδαιμονία | ευδαιμον | happy, happiness | happ | * | |
| εὐτυχία | ευτυχ | good fortune | fortun | * | 279c–282c. |
| χρῆσθαι, χρῆσις | (χρησ(θαι\|ισ\|ιν\|ει\|εωσ\|ομ)\|χρωμ\|εχρ(ωμ\|ητ)) | use | use\|using | * | 280b–282a, 288e–292d. |
| ὠφελεῖν, ὠφέλιμος | (ωφελ\|ανωφελ) | benefit, beneficial | benefi | * | |
| ὄφελος, ὀνινάναι | - | use, good; benefit | - | - | |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. |
| βασιλική | βασιλικ | kingly | king | * | 291b–292c. 'The kingly craft'. |
| πολιτική | πολιτικ | statesmanship, political | states\|politic | * | 291c–292e. As a craft, 'statesmanship'. πολιτικὸς ἀνήρ: 'statesman'. |
| στρατηγός, στρατηγική | στρατηγ | general, generalship | general | * | 290b–291c. |
| λογοποιός | λογοποι | speech-writer | speech | * | 289c–290a. λόγους ποιεῖν: 'make speeches'. |
| ἐπιδεικνύναι, ἐπίδειξις | επιδει | demonstrate, demonstration | demonstrat\|show | * | 'Demonstrate' of what the brothers promise to do; 'show' where that is stiff. |
| ἐξελέγχειν | (εξ(ε\|η)λε(γ\|χ)) | refute | refut | * | The brothers' whole business. |
| ἀντιλέγειν | αντιλ | contradict | contradict | * | 285d–286b. |
| ψεύδεσθαι | - | speak falsely | - | - | See below. |
| ψευδής, ψεῦδος | - | false, falsehood | - | - | |
| σπουδάζειν | (εσ\|σ)πουδα | be serious, serious | serious\|earnest\|worth | * | Set against παίζειν throughout. |
| παίζειν, παιδιά | (προσ)?(παιζ\|παιδια(?!\w)\|παιδιαν) | play, game | play\|game\|jok\|child\|boy | * | 277d–278d, 283b. The stem also catches παιδία, children. |
| προτρέπειν | προτρ(ε\|ο) | urge on, exhort | urg\|exhort | * | 275a, 278d, 282d, 307a. As plato21. |
| δεινός | - | formidable, clever | - | - | See below. |
| θαυμαστός | - | wonderful, astonishing | - | - | |
| φρόνησις | φρονησ(ισ\|ιν\|εωσ\|ει)(?!\w) | good sense | sense\|wisdom | * | As plato28. 281b–d, beside σοφία. |
| ψυχή | ψυχ(?!ρ) | soul | soul | * | 287d–e, 295b–e, 302a–e. |
| ἐρασταί, παιδικά | εραστ | lover, admirer | lover\|admirer | * | Clinias's lovers. παιδικά: 'the boy he loves'. The brothers' ἐρασταί are 'admirers'. |
| μειράκιον | μειρακ | boy | boy | * | Clinias. |
| νεανίσκος | νεανισκ | young man | young | * | Clinias and Ctesippus. |
| ξένος | ξεν(?!ι) | stranger, visitor | visitor\|stranger\|foreign | * | The brothers: 'the visitors', in address 'visitors', 'visitor from Thurii'. |
| διαλεκτικός | διαλεκτικ | dialectician | dialectic | * | 290c. As plato8. |
| ἐριστική | εριστικ | art of disputing | disput | * | 272b. |
| δαιμόνιον σημεῖον | - | divine sign | - | - | 272e. As plato28. |
| παρεῖναι, παραγίγνεσθαι | - | be present, come to be with | - | - | 280b, 301a. See below. |
| ἕτερος, ταὐτός | - | different, the same | - | - | 301a–c. |
| νοεῖν | - | mean | - | - | See below. |
| πατρῷος | πατρῳ | ancestral | ancest | * | 302b–d. Ζεὺς πατρῷος: 'ancestral Zeus'. |
| ζῷον | ζῳ(ον\|α\|ων\|οισ\|ου) | animal | animal | * | 302a–303a. The joke needs 'animal' of the gods too, without softening. |
| μεθόριον | μεθορι | borderland | border | * | 305c. |

## The advisory entries

**μανθάνειν** is two things in one Greek word, and the first trap is built on it: to
learn something new, and to understand what one already knows (Socrates explains it at
277e–278a). Use 'learn' everywhere in 275d–277c, so that both answers can be refuted with
the same word. At 277e–278a the explanation says that people call the first 'learning',
and call the second 'learning' too, though more often 'understanding' (συνιέναι). In
ordinary talk (μανθάνω, 'I see', 286e, 305c and the like) translate naturally.

**ἐπίστασθαι and its family** are 'know', 'knowledge', 'knowing' without exception.
εἰδέναι and γιγνώσκειν are 'know' as well; where one of them stands beside ἐπίστασθαι in
the same sentence, find a way that leaves the argument intact. 295b–296d turns on
qualifying phrases that Socrates adds and Euthydemus forbids ('when I know', 'the things
I know'): keep each of them in the same words when it is quoted back.

**ψεύδεσθαι** is 'speak falsely' in the argument (283e–284c, 286c–287a), where it is the
opposite of 'speak the truth'. Ctesippus' angry 'you are lying about me' (283e) may be
'lie'.

**κακῶς λέγειν** (284d–285a) is both 'speak badly' and 'speak ill of': 'speak badly of'
does for every step. The jokes that follow need it: to speak greatly of the great, hotly
of the hot, coldly or frigidly of the frigid.

**τὰ ὄντα, τὰ μὴ ὄντα** (283d–286a): 'the things that are', 'the things that are not'.
λέγειν τι is 'say something' and also 'speak of something', and the argument that nobody
can say what is not depends on it. Do not mend a bad argument in English and do not make it worse.

**καλός** is 'fine' of deeds, speeches and gifts. At 300e–301c, where the question is
what makes fine things fine, it is 'beautiful' and κάλλος is 'beauty'; the sentence at
300e that starts it ('Why are you laughing at such serious and beautiful things?') must
have 'beautiful' already. Of Clinias it is 'handsome' or 'beautiful'.

**παρεῖναι** at 301a: beauty 'is present' to each beautiful thing, so if an ox 'comes to
be present' to you, are you an ox?

**νοεῖν** at 287c–e: Socrates asks what a phrase 'means', and Dionysodorus objects
that only things with a soul can 'mean' anything. One word, 'mean', for both.

**δεινός**: 'formidable' of fighters in body or in argument, 'clever' of speakers, 'terrible'
of what frightens.

**οἰκεῖος** at 301e: 'my own'. σός, ἐμός: 'yours', 'mine'. The father who is a dog and yours
(298d–e) needs the plain words 'father', 'yours', 'your father'.

**Particular jokes.** 298b–c: 'father of everyone'. 299a–e: more of a good thing. 300a: τὰ
δυνατὰ ὁρᾶν is both 'things able to see' and 'things that can be seen': find English that is
open to both, such as 'capable of sight'. 300b: σιγῶντα λέγειν is both 'to speak while
silent' and 'to speak of silent things': 'a speaking of the silent' will carry both.
301c–d: προσήκει τὸν μάγειρον κατακόπτειν is both 'it is fitting for the cook to cut up'
and 'to cut up the cook'. Where English cannot be ambiguous, give the sense that the
next step uses, and let the oddity show.

**τέχνη** is 'craft' in the body even though the title of the fourteenth division has 'Art'.

**The brothers** are often in the dual. 'The two of them', 'the pair', 'you two' where it
helps; not every time.

**Names.** Crito, Clinias, Ctesippus, Euthydemus, Dionysodorus, Axiochus, Alcibiades,
Critobulus, Connus son of Metrobius, Iolaus, Patrocles, Chaeredemus, Sophroniscus,
Prodicus, Protagoras, Cronus, Marsyas, Medea of Colchis, Geryon, Briareus. Lyceum, Chios,
Thurii, Paeania (Παιανιεύς: 'of Paeania'). Διὸς Κόρινθος (292e) is a proverb for the
same thing over and over: 'Corinth, son of Zeus'.

## Register

The funniest of the dialogues. Socrates tells it to his old friend Crito with an
admiration that never slips, and Crito is a worried, sensible father. The brothers are
two elderly fighters who have taken up argument as the last kind of wrestling: quick,
smug, bullying, and always on to the next hold. Ctesippus is young, hot-tempered and rude,
and learns the trick by the end. Clinias is a shy boy who grows surprisingly able. The
two stretches where Socrates talks with him (278e–282e, 288d–290d) are plain, patient
and serious. The narrator's praise (303b–304b) is said with a perfectly straight face.
