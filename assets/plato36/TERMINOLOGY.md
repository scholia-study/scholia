# plato36 terminology standard

Governed renderings for the English *Laws*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. They hold for all twelve books, including those not yet
translated. Terms shared with the other dialogues follow the `TERMINOLOGY.md`
of `assets/plato1` to `assets/plato35`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| νόμος | νομ(οσ\|ου\|ω\|ῳ\|ον\|οι\|ων\|οισ\|ουσ)(?!\w) | law | law\|nome | * | As plato22. Custom as well as statute. In music (700b) also a kind of song: see below. |
| νομοθέτης, νομοθετεῖν | νομοθετ | lawgiver, give laws | lawgiv\|law\|legislat | * | As plato22. Never 'legislator'. |
| νομοθεσία | νομοθεσι | lawgiving | lawgiving\|laws | * | |
| πολιτεία | πολιτει | constitution | constitution | * | As plato1. |
| πόλις | - | city | - | - | Never 'state'. |
| πολίτης | πολιτ(ησ\|ου\|ῃ\|ην\|αι\|ων\|αισ\|ασ)(?!\w) | citizen | citizen | * | |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| σωφροσύνη, σώφρων | σωφρο | moderation, moderate | moderat | * | As plato1. |
| ἀνδρεία, ἀνδρεῖος | ανδρει | courage, courageous | courag | * | As plato7. Never 'brave'. |
| δικαιοσύνη | δικαιοσυν | justice | justice | * | |
| δίκαιος | δικαι(ο(σ\|ν\|ι\|ισ\|υ\|υσ)\|α\|ων\|ωσ\|ω\|ῳ)(?!\w) | just | just\|right | * | |
| ἄδικος, ἀδικεῖν | αδικ | unjust, do injustice | injust\|unjust\|wrong | * | |
| σοφία, σοφός | σοφ(ι(α\|ασ\|αν\|ᾳ)\|οσ\|ον\|οι\|ων\|ουσ\|ωσ\|ω)(?!\w) | wisdom, wise | wis | * | |
| φρόνησις | φρονησ(ισ\|ιν\|εωσ\|ει)(?!\w) | understanding | understanding | * | As plato23, by the same speaker. Kept beside σοφία. |
| φρόνιμος | φρονιμ | sensible | sensibl\|understanding | * | |
| νοῦς | - | reason | - | - | See below. |
| λογισμός | λογισμ | calculation | calculat | * | 644d–645a, the golden cord. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| ἀμαθία | αμαθ | ignorance | ignoran | * | 688c–691a. |
| τέχνη | τεχν(η\|ησ\|ῃ\|ην\|αι\|ων\|αισ\|ασ)(?!\w) | craft | craft | * | As plato1. Never 'art'. |
| παιδεία | παιδει(?!ων οικοδ) | education | educat | * | As plato1. The παίδεια of 643b are toy houses. |
| παιδεύειν | (πε)?παιδευ | educate | educat | * | |
| παιδιά | - | play | - | - | Set against σπουδή, 'seriousness'. |
| παίγνιον | παιγνι | plaything | plaything | * | 644d, 803c. |
| ἡδονή | ηδον | pleasure | pleasure | * | |
| λύπη | λυπ(η\|ησ\|ῃ\|ην\|αι\|ων\|αισ\|ασ)(?!\w) | pain | pain | * | |
| ἐπιθυμία | επιθυμι | desire | desire | * | |
| φόβος | φοβ(οσ\|ου\|ῳ\|ον\|οι\|ων\|οισ\|ουσ)(?!\w) | fear | fear | * | |
| αἰδώς | αιδ(ωσ\|ουσ\|οι\|ω)(?!\w) | reverence | reveren | * | 647a–649c, 671d, 698b, 699c. |
| αἰσχύνη | αισχυν(η\|ησ\|ῃ\|ην)(?!\w) | shame | shame | * | 647a, 671d. Kept beside αἰδώς. |
| ἀναίδεια, ἀναισχυντία | (αναιδ\|αναισχυντ) | shamelessness | shameless | * | |
| αἰσχρός | αισχρ | shameful, ugly | shameful\|ugl\|disgrac | * | 'Ugly' of postures and tunes, 654c–656a. |
| καλός | - | fine, beautiful | - | - | See below. |
| εὐδαίμων | ευδαιμ | happy | happ | * | |
| μακάριος | - | blessed | - | - | 660e–663a. Held apart from 'happy'. In address: 'my good man'. |
| ψυχή | ψυχ(η\|ησ\|ῃ\|ην\|αι\|ων\|αισ\|ασ)(?!\w) | soul | soul | * | As plato1. |
| σῶμα | σωμα | body | bod | * | |
| μέθη, μεθύειν | μεθ(η\|υ) | drunkenness, be drunk | drunk | * | 637a–674c. |
| συμπόσιον | συμποσι | drinking party | drinking part | * | |
| συνουσία | - | gathering | - | - | See below. |
| συσσίτια | (συ\|ξυ)σσιτ | common meals | common meal | * | 625c–636a. |
| γυμνάσιον | γυμνασι | gymnasium, exercise | gymnasi\|exercis | * | |
| γυμναστική | γυμναστικ | physical training | physical training | * | 672e–673d. |
| μουσική | μουσικ(η\|ησ\|ῃ\|ην)(?!\w) | music | music | * | Words, tune and dance together. |
| Μοῦσα | μουσ(α\|ησ\|ῃ\|αν\|αι\|ων\|αισ\|ασ)(?!\w) | Muse | muse\|music | * | |
| χορεία | χορει(α\|ασ\|ᾳ\|αν\|αι\|ων\|αισ)(?!\w) | choral art | choral | * | 654a–673d. Song and dance as one whole. |
| χορός | χορ(οσ\|ου\|ῳ\|ον\|οι\|ων\|οισ\|ουσ)(?!\w) | chorus | chorus | * | 654a, 664b–671a. |
| ἐπῳδή, ἐπᾴδειν | (επῳδ\|επᾳδ\|επαδ\|επωδ) | charm | charm | * | 659e, 664b, 665c, 666c, 670e, 671a. |
| μιμεῖσθαι, μίμησις | μιμ(η\|ο\|ε) | imitate, imitation | imitat | * | As plato1. |
| ὀρθότης | ορθοτη | correctness | correct | * | 627d, 642a, 653a, 655d, 667b–670b. As plato9. |
| ῥυθμός | ρυθμ | rhythm | rhythm | * | |
| ἁρμονία | αρμονι | harmony | harmon | * | Beside ῥυθμός. |
| συμφωνία, σύμφωνος | συμφων | concord | concord\|agree\|accord\|harmon | * | 653b, 659e, 689d. 'Agree' where people simply agree. |
| διαφωνία | διαφων | discord | discord | * | 689a, 691a. |
| τὸ μέτριον | - | due measure | - | - | See below. |
| ἀξίωμα | αξιωμα | claim | claim | * | 690a–d. A title to rule. |
| στάσις | στασ(ισ\|ιν\|εισ\|εων\|εωσ\|ει\|εσι)(?!\w) | civil strife | strife\|faction | * | 628b–630b. Set against πόλεμος. |
| πόλεμος | πολεμ(οσ\|ου\|ῳ\|ον\|οι\|ων\|οισ\|ουσ)(?!\w) | war | war | * | |
| εἰρήνη | ειρην(?!ται) | peace | peace | * | |
| φιλία | φιλι(α\|ασ\|ᾳ\|αν)(?!\w) | friendship | friend | * | One of the lawgiver's aims, 693b–701d. |
| ἐλευθερία, ἐλεύθερος | ελευθερ | freedom, free | free | * | |
| δοῦλος, δουλεία | δουλ(ο\|ε\|ω\|η) | slave, slavery | slave\|enslav | * | |
| δεσπότης | δεσποτ | master | master\|despot\|mistress | * | δεσποτικός of a constitution: 'despotic'. |
| μοναρχία | μοναρχ | monarchy | monarch | * | 693d. |
| δημοκρατία | δημοκρατ | democracy | democra | * | |
| τύραννος | τυρανν | tyrant | tyran | * | |
| βασιλεύς | βασιλ(ευ(σ\|σι)\|ε(α\|ων\|ασ\|ωσ\|ι)\|ησ\|ει\|ευ)(?!\w) | king | king | * | |
| ἄρχων | αρχοντ | ruler | ruler\|rul\|official\|office | * | 'Official' of a city's yearly magistrates. |
| τιμή, τιμᾶν | (τιμ(η\|ησ\|ῃ\|ην\|αι\|ασ\|αισ)(?!\w)\|τιμησ\|τιμωμ) | honour | honour | * | 696b–698a, 726a–734e. |
| ζημία | ζημι | penalty | penalt\|punish\|loss | * | |
| κόλασις, κολάζειν | κολα(σ\|ζ) | correction, correct | correct\|punish | * | |
| τιμωρία | τιμωρ | punishment, vengeance | punish\|veng\|aveng\|help | * | |
| δίκη | - | justice, lawsuit, penalty | - | - | Δίκη the goddess: 'Justice'. |
| προοίμιον | προοιμι | preamble | preamble\|prelude | * | 722d and after. |
| νομοφύλακες | νομοφυλακ | Guardians of the Laws | guardian | * | From 752e. |
| βουλή | βουλ(η\|ησ\|ῃ\|ην\|αι\|ασ)(?!\w) | council | council\|counsel\|advice\|deliberat | * | The elected body of 360, 756b. In Homer (707a) 'advice'. |
| φυλή | φυλ(η\|ησ\|ῃ\|ην\|αι\|ων\|αισ\|ασ)(?!\w) | tribe | trib | * | One of the twelve, 745b. |
| τίμημα | τιμημ | property class | class\|assess\|valu | * | 744a–e. The four classes, first to fourth, and the assessed value that puts a man in one. |
| ἀγρονόμος | αγρονομ | country warden | warden | * | 760b. |
| ἀστυνόμος | αστυνομ | city warden | warden | * | 759a, 763c. |
| ἀγορανόμος | αγορανομ | market warden | warden | * | 759a, 763c. |
| φρούραρχος | φρουραρχ | guard captain | captain | * | 760b. |
| στρατηγός | στρατηγ(οσ\|ου\|ον\|οι\|ων\|οισ\|ουσ)(?!\w) | general | general | * | |
| ἵππαρχος | ιππαρχ | cavalry commander | cavalry command | * | |
| ταξίαρχος, φύλαρχος | (ταξιαρχ\|φυλαρχ) | company commander, tribe commander | command | * | 755c–756a. |
| ἐξηγητής | εξηγητ | interpreter | interpret | * | Of sacred law, 759c. |
| ταμίας | ταμι(ασ\|αι\|αν\|αισ\|ου)(?!\w) | treasurer | treasur | * | 759e. |
| δικαστήριον | δικαστηρι | court | court | * | 766d–768e. |
| δικαστής | δικαστ(ησ\|ου\|ῃ\|ην\|αι\|ων\|αισ\|ασ)(?!\w) | judge | judge | * | |
| νυκτερινὸς σύλλογος | νυκτεριν | Nocturnal Council | nocturnal | * | 908a, 968a. |
| δοκιμασία | δοκιμασ | scrutiny | scrutin | * | 753d and after. |
| εὔθυνα | ευθυν(α\|ασ\|αν\|ων\|αισ) | audit | audit | * | Book XII. |
| κλῆρος | κληρο(σ\|ν\|υ\|ι\|ισ\|υσ)(?!\w) | lot, allotment | lot | * | |
| μέτοικος | μετοικ | resident foreigner | resident | * | |
| ἀσέβεια | ασεβ | impiety | impi | * | Book X. |
| ὅσιος | (οσι(ο\|α\|ω)\|ανοσι) | pious | pious\|impi\|piet | * | As plato3. |
| δαίμων | δαιμ(ων\|ον(α\|οσ\|ι\|εσ\|ων\|ασ)\|οσι)(?!\w) | spirit | spirit | * | As plato9. Never 'demon'. |
| ὕβρις | υβρι | outrage | outrag\|insolen | * | 637a, 641c, 649d, 691c. |
| παράδειγμα | παραδειγμ | model, example | model\|example | * | |
| ἐπιτήδευμα | επιτηδευμ | practice | practice\|pursuit | * | |
| ἔθος | εθ(οσ\|η\|ων\|εσι\|εσιν\|ουσ\|ει)(?!\w) | habit, custom | habit\|custom | * | |
| ἦθος | ηθ(οσ\|η\|ων\|εσι\|εσιν\|ουσ\|ει)(?!\w) | character | character\|way | * | |
| τύχη | - | chance, fortune | - | - | |
| δόξα | δοξ(α\|ησ\|αν\|αι\|ων\|αισ\|ασ)(?!\w) | opinion | opinion\|reput\|glory\|fame | * | |
| θεός | - | god | - | - | 'The god' with the article, never 'God'. |

## The advisory entries

**νοῦς** is 'reason' wherever it is the power itself: 631c–d, 632c, 644a, 672c,
687e–688b, and in the later books at 713e–714a, 957c and 961d–963a. Idioms stay
idioms: νοῦν ἔχειν 'have sense', προσέχειν τὸν νοῦν 'pay attention', κατὰ νοῦν 'to
one's liking'. Because 'reason' is taken, λόγος is 'account', 'argument',
'discussion', 'speech' or 'word', and in the image of the cords 'reasoned account'.

**The victory over oneself** (626d–628a, 633d–634b, 644b–645b). κρείττων ἑαυτοῦ is
'stronger than himself', ἥττων ἑαυτοῦ 'weaker than himself'. Do not smooth the
paradox: the speakers discuss it. With pleasure or anger, ἥττων is 'defeated by' and
κρατεῖν 'master'. ἀγαθὸς ἑαυτοῦ ἄρχειν is 'able to rule oneself'.

**The two kinds of goods** (631b–632d) come in a fixed order, the human ones health,
beauty, strength, wealth, and the divine ones understanding, a moderate disposition of
soul with reason, justice, courage. Later passages point back to this list.

**The puppets** (644d–645c). θαῦμα is 'puppet', νεῦρα are 'sinews', σμήρινθοι
'strings', ἀγωγή 'pull', the golden one 'the golden and sacred pull of
calculation'.

**συνουσία** is 'gathering' where men drink together (ἡ ἐν οἴνῳ συνουσία, 'gathering
over wine'), and 'company' or 'being together' otherwise. It is held apart from
συμπόσιον, 'drinking party', and from συσσίτια, 'common meals'.

**αἰδώς and αἰσχύνη**. 646e–647b divides fear in two and names the good kind: the
speakers call it shame, the lawgiver calls it reverence. The same reverence returns at
671d and is the 'mistress' that ruled Athens at 698b. 'Reverence' in all three, so
that the thread shows.

**χορεία** is the whole of which song and dance are the halves (654b, 672e). χορεύειν is
'dance and sing in a chorus' or 'take part in the chorus'. At 654a χορός is derived from
χαρά: 'chorus' from 'the joy that belongs to it', and the pun is left as it stands. σχῆμα is
'posture', μέλος 'tune' or 'song', φωνή 'voice'.

**ᾠδή and ἐπῳδή** (659d–e): 'song' and 'charm'. The songs are really charms for souls.

**καλός** is 'fine' of deeds, laws and speeches, and 'beautiful' of bodies, postures,
tunes and dances. In 654b–d, where 'sings well' becomes 'sings beautiful things', keep
'well' and 'beautiful' apart, as the argument does.

**τὸ μέτριον, μέτρον** (690e–691d, 693e, 698b, 701e): 'due measure', the adjective
'measured' or 'in due measure'. 'Moderate' is kept for σώφρων.

**νόμος in music** (700b): the kinds of song are named hymns, laments, paeans, the
dithyramb and 'nomes', which people called by the very word 'laws'. The word is the
same as for the laws of a city, and 'laws' is used of music at 700b–701b where the
speaker plays on it.

**The offices** (751a–768e). ἐπιμελητής is 'overseer', and the ἐπιμελητὴς τῆς παιδείας
'overseer of education'. πρυτάνεις are 'presiding councillors', the twelfth of the
council on duty for a month. νεωκόρος is 'temple attendant', ἱερεύς 'priest', ἱέρεια
'priestess'. δοκιμασία is 'scrutiny' and δοκιμάζειν 'scrutinize', the test of a man
already chosen. χειροτονία is 'show of hands' and προβολή 'nomination'. κλῆρος is 'lot' both
of land and of the draw; where the two could be confused, 'allotment' for the land.

**The two equalities** (757a–758a): the one 'by measure, weight and number', the other
'the truest and best', the judgment of Zeus, which gives to each in proportion.

**νόμος and νοῦς** (713e–714a). The Greek derives 'law' from the 'distribution of reason'
(τὴν τοῦ νοῦ διανομήν). The pun cannot be kept: translate it straight.

**προοίμιον** (719e–724a) is 'preamble', and 'prelude' where the talk is of music
(722d). A law without one is 'single' (ἁπλοῦς), a law with one 'double' (διπλοῦς).

**τιμή and τιμᾶν** (726a–734e) are 'honour' all through Book V, where the argument is about
what really honours the soul.

**οἰκέτης** is 'household slave', or 'slave' where nothing hangs on the house; never just
'servant'. δοῦλος is 'slave'.

**Land and kin**: ἑστία 'hearth' or 'household', φρατρία 'brotherhood', δῆμος as a division of the
land 'district', κώμη 'village', ἐπίκληρος 'heiress'.

**ὦ ξένε** is 'stranger', plural 'strangers', in address and in the narrative. ὦ ἄριστε
is 'my excellent friend', ὦ θαυμάσιε 'my remarkable friend', ὦ φίλοι 'my friends'.

**Athens and Attica**: Ἀττικός 'Attic', Ἀθηναῖος 'Athenian' (626d turns on it).
Λακεδαίμων is 'Lacedaemon', Σπάρτη 'Sparta', Κνωσός 'Cnossos', Ἴλιον 'Ilium', Τροία
'Troy'. The speakers are the Athenian, Clinias and Megillus.

## Register

Three old men on a long walk in midsummer. The Athenian is courteous, patient and slow
to commit himself; he announces a point, circles it and comes back. Clinias is quick,
proud of Crete and ready to agree. Megillus says little and says it shortly. The style is
late Plato: long periods, displaced words, sentences that change course. Keep each
sentence whole, but build it from clear English clauses, and let the short replies be
short.
