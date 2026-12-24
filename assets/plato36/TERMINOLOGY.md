# plato36 terminology standard

Governed renderings for the English *Laws*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. They hold for all twelve books. Terms shared with the other dialogues follow the `TERMINOLOGY.md`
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
| παίγνιον | παιγνι | plaything | plaything\|sport | * | 644d, 803c. The 'armed sports' of 796b are the one exception. |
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
| τιμή, τιμᾶν | (τιμ(η\|ησ\|ῃ\|ην\|αι\|ασ\|αισ)(?!\w)\|τιμησ\|τιμωμ) | honour | honour\|assess\|valu\|pay | * | 696b–698a, 726a–734e. Of goods and fines, 'value', 'payment' or 'assessment' (744e, 845a, 878e). |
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
| εὔθυνα, εὔθυνος | ευθυν(α\|ασ\|αν\|ων\|αισ\|οσ\|ον\|οι\|ουσ\|οισ)(?!\w) | audit, auditor | audit | * | Book XII. The auditors themselves, 945b–948b. |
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
| ἑκών, ἑκούσιος | εκ(ουσι\|οντ\|ων(?!\w)) | willingly, voluntary | will\|volunt | * | See below. |
| ἄκων, ἀκούσιος | ακ(ουσι\|οντ(οσ\|α\|ασ\|εσ\|ων\|ι)(?!\w)\|ων(?!\w)) | unwillingly, involuntary | unwill\|involunt\|against\|not will | * | See below. |
| φόνος, φονεύς | φον(ο\|ε) | killing, killer | kill\|murder\|blood | * | See below. |
| αὐτόχειρ | αυτοχειρ | with his own hand | own hand | * | Book IX. Set against the one who planned it. |
| ἱεροσυλία | ιεροσυλ | temple robbery | templ | * | 853d–857b. |
| κλοπή, κλέπτειν | (κλοπ\|κλεπτ) | theft, steal | theft\|thie\|steal\|stole | * | 857a–b, 874b–c. |
| τραῦμα, τιτρώσκειν | (τραυμα\|τρωσ(?!ι)\|ετρωσ) | wound | wound | * | 874e–879b. |
| αἰκία | αικια | assault | assault | * | 879b–882c. |
| βλάβη, βλάπτειν | (βλαβ\|βλαπτ) | harm, damage | harm\|damag\|injur\|hurt | * | 'Harm' in 861e–863a, where it is set against injustice; 'damage' to property. |
| θυμός | θυμ(οσ\|ου\|ῳ\|ον)(?!\w) | anger | anger\|angr\|spirit\|passion | * | 'Anger' in Book IX, one of the three causes of wrongdoing. |
| προπηλακισμός | προπηλακ | insult | insult | * | 866e. |
| κιθαριστής | κιθαριστ | lyre teacher | lyre | * | 812b–813a. |
| γραμματιστής | γραμματιστ | reading teacher | reading | * | 812a–b. |
| πυρρίχη | πυρριχ | Pyrrhic | pyrrhic | * | 815a, 816b. The dance of war. |
| ἑορτή | εορτ | festival | festival | * | Book VIII. |
| κίνησις | κινησ(ισ\|ιν\|εωσ\|ει\|εισ\|εων\|εσι)(?!\w) | motion | motion\|mov | * | 893b–898c. The verb κινεῖν is 'move'. |
| ὀρφανός | ορφαν | orphan | orphan | * | 924b–928d. |
| διαθήκη | διαθηκ | will | will | * | 922b–924b. |
| φαρμακεία | φαρμακ(ει(?!αισ)\|ευ(?!σεσ)) | poisoning | poison | * | 932e–933e, with drugs or with spells. At 845d–e water is drugged. |
| κίβδηλος | κιβδηλ | counterfeit, adulterated | counterfeit\|adulterat\|false\|fals\|spurious | * | 916d–918a. |
| μάρτυς, μαρτυρεῖν | μαρτυ | witness, give evidence | witness\|evidence\|testi | * | 936e–937c. |
| διαιτητής | διαιτητ | arbitrator | arbitrat | * | 926a, 956c. |
| ἐγγύη, ἐγγυητής | εγγυ(η(?!ν δε)\|α(ται\|σθω)) | surety | suret | * | 953e. The ἐγγύη of 774e is a betrothal. |
| ἀθλοθέτης | αθλοθετ | judge of the contests | judge | * | 764d. |
| κυβερνήτης | κυβερνητ(η\|α\|ων) | helmsman | helmsm | * | |
| μάντις | μαντ(ις\|ιν\|εις\|εων\|εσι) | diviner | diviner | * | |
| κάπηλος | καπηλ | retail trade | retail | * | |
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

**The schooling** (788a–822d). τροφός is 'nurse', παιδαγωγός 'attendant', the slave who takes a child to
school, and διδάσκαλος 'teacher'. ἄγραφα νόμιμα are 'unwritten customs'. The dances (814d–816d): the kind
for war is the 'Pyrrhic', the kind for peace the 'Emmeleia'; ὀρχεῖσθαι is 'dance', and σχῆμα still 'posture'.
σπουδή and παιδιά at 803b–804b are 'seriousness' and 'play', and the human being is again
the god's 'plaything' (644d).

**Measuring** (817e–820d). μετρητά and ἄμετρα πρὸς ἄλληλα are 'commensurable' and 'incommensurable with each
other', but where the speaker shows it step by step, 'can be measured against each other'. μῆκος, πλάτος
and βάθος are 'length', 'breadth' and 'depth'. πλανᾶσθαι of the stars is 'wander', and πλανητά 'wanderers'.

**ἔρως** (835d–842a) is 'love', ἐραστής 'lover', φίλον 'dear' or 'friend'. φήμη at 838c–d is what everyone says
in public with one voice: 'what everyone says', or 'the common voice'.

**The farm laws** (842e–846c). Ζεὺς ὅριος is 'Zeus of Boundaries'. γενναῖος of grapes and figs is 'choice', the
fruit eaten fresh, and ἄγροικος 'common', the fruit for storing and pressing.

**Willing and unwilling** (859c–864c). ἑκών and ἄκων of the person are 'willingly' and 'unwillingly', as at 731c, where
the same thesis was put: no one is unjust willingly. ἑκούσιος and ἀκούσιος of the deed are
'voluntary' and 'involuntary'. The two pairs belong together, and the argument turns on them, so never
'intentional' or 'accidental'. ἀδικία is 'injustice', ἀδίκημα 'injustice' or 'wrong', βλάβη 'harm', and ἁμάρτημα 'error' or
'fault'. Harm is not injustice: that is the point.

**Killing** (865a–874d). φόνος is 'killing', and 'murder' only where it is voluntary and unjust (869e–874b). ἀκούσιος
φόνος is 'involuntary killing'. αὐτόχειρ 'with his own hand', βούλευσις and ἐπιβουλή 'planning' and 'plotting', ἐκ
προνοίας 'by forethought', ἀπροβουλεύτως 'without planning'. καθαίρεσθαι is 'be purified', καθαρός 'clean',
μίασμα 'pollution'. φεύγειν and φυγή are 'go into exile' and 'exile'; ἀειφυγία 'exile for life'. εἴργεσθαι is
'keep away' or 'be kept away' from holy places. ὀφλεῖν is 'be convicted', ἐπεξιέναι 'prosecute',
προαγορεύειν 'make proclamation'. θυμός and ὀργή are both 'anger'; where they stand together, ὀργή is
'rage'.

**The proofs about the gods** (884a–907d). κίνησις is 'motion' and κινεῖν 'move'; ἡ αὐτὴ αὑτὴν κινοῦσα 'the motion that
moves itself'. γένεσις is 'coming to be', φθορά 'destruction', μεταβολή 'change', οὐσία 'being', λόγος beside ὄνομα and
οὐσία 'account' (895d). φύσις, τύχη and τέχνη are 'nature', 'chance' and 'craft', in that order (888e–890a). πρεσβύτερος
of soul is 'older', not 'prior'. ἐπιμελεῖσθαι is 'care for' and ἀμελεῖν 'neglect', all through 899d–905d. παραιτητός is
'can be won over', and δῶρα are 'gifts'. The three errors are fixed at 885b: that the gods do not exist, that they
exist but do not care for human beings, and that they are easily won over by sacrifices and prayers. They come back in these words at 888c,
899d, 905d, 907b and 908b. ἄθεος is 'godless'.

**The three prisons** (908a). σωφρονιστήριον is 'House of Moderation'. It stands beside the place where the Nocturnal
Council meets.

**Property and trade** (913a–922a). ἀναιρεῖσθαι is 'take up', κινεῖν of what is laid down 'move': 'do not move what
should not be moved'. ἀπελεύθερος is 'freedman', καπηλεία 'retail trade', ἐμπορία 'commerce', πανδοκεῖον
'inn'. ὁμολογία is 'agreement', συμβόλαια 'contracts' or 'dealings'.

**The household** (922a–932d). κληρονόμος is 'heir', ἐπίκληρος 'heiress', ἀγχιστεία 'nearness of kin', ἐπίτροπος
'guardian', without a capital, and always 'the Guardians of the Laws' in full where the two could be confused. ἀποκηρύττειν is
'disown'. ἄγαλμα of parents is 'image' (930e–931e).

**Spells** (933a–e). φαρμακεία is 'poisoning' in both kinds, the one that harms body by body and the one that works by
'sorcery' (μαγγανεία), 'charms' (ἐπῳδαί) and 'binding spells' (καταδέσεις).

**The courts** (936c–938c, 948b–949b, 956b–958c). συνδικεῖν is 'plead for another', σύνδικος 'advocate', ἐπισκήπτεσθαι
'denounce', διαιτητής 'arbitrator'. The 'chosen judges' are αἱρετοὶ δικασταί.

**Travel** (949e–953e). θεωρός is 'observer', and θεωροί sent to a festival or a god 'sacred envoys'. πρεσβευτής is 'envoy', κῆρυξ
'herald'. ξενηλασία is 'the expulsion of strangers', and ξένος here 'stranger' or, of one received in the city, 'visitor'.

**The Nocturnal Council** (951d–952b, 961a–969d). σύλλογος is 'council' where it is this body, 'gathering' elsewhere, and
νυκτερινός 'nocturnal'. It meets from first light until sunrise. σκοπός is 'aim', σωτηρία 'preservation' and σωτήρ 'preserver'
(960b–962c), and νοῦς 'reason'. The four virtues and 'the one' in them (963a–966b) are named as in 631c–d. ἰδέα is
'form'. The pun of νοῦς and νόμος at 957c is translated straight, as at 714a.

## Register

Three old men on a long walk in midsummer. The Athenian is courteous, patient and slow
to commit himself; he announces a point, circles it and comes back. Clinias is quick,
proud of Crete and ready to agree. Megillus says little and says it shortly. The style is
late Plato: long periods, displaced words, sentences that change course. Keep each
sentence whole, but build it from clear English clauses, and let the short replies be
short.
