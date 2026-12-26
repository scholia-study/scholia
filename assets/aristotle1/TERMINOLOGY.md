# aristotle1 terminology standard

Governed renderings for the English *Nicomachean Ethics*, enforced by
`scripts/plato_staged_terminology_gate.py aristotle1`. This file is the only place
the decisions live. Terms shared with Plato follow `assets/plato1/TERMINOLOGY.md`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ἀρετή | αρετ(η\|α\|ω) | virtue | virtu | * | As plato1. Also of a horse, an eye or a craftsman. |
| ἠθικὴ ἀρετή | - | virtue of character | - | - | ἠθικός is 'of character', not 'moral'. |
| διανοητικὴ ἀρετή | - | virtue of thought | - | - | |
| φρόνησις | φρονησ(?!αι) | practical wisdom | practical wisdom | * | As plato1. |
| φρόνιμος | φρονιμ | practically wise | practical | * | 'The person of practical wisdom' or 'the practically wise person'. |
| σοφία | σοφια | wisdom | wis | * | As plato1. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. In the plural 'kinds' or 'branches of knowledge', never 'sciences'. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| τεχνίτης | τεχνιτ | craftsman | craft | * | |
| σωφροσύνη | σωφροσυν | moderation | moderat | * | As plato1. Never 'temperance'. |
| σώφρων | σωφρ(ων\|ον) | moderate | moderat | * | |
| ἀκολασία | ακολα | self-indulgence | self-indulg | * | |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| εὐδαιμονία | ευδαιμ | happiness | happ | * | Never 'flourishing'. |
| μακάριος | μακαρι | blessed | bless | * | Kept apart from εὐδαίμων. |
| ἔργον | - | function | - | - | See below. |
| ἐνέργεια | ενεργ | activity | activ | * | Verb: 'be active', 'exercise … in activity'. |
| ἕξις | εξ(ισ\|ιν\|εωσ\|εισ\|εων\|εσι\|εσιν)(?![Ͱ-Ͽἀ-῿]) | state | state | * | Not 'habit' or 'disposition'. |
| διάθεσις | διαθεσ | disposition | dispos | * | |
| μεσότης | μεσοτη | mean | mean | * | |
| μέσον | μεσ(οσ\|ον\|ου\|ῳ\|η\|ησ\|ην\|α\|ων\|οισ\|ωσ)(?![Ͱ-Ͽἀ-῿]) | mean | mean\|middle\|midpoint | * | Same rendering as μεσότης. 'Middle' where a middle state or person is named; 'midpoint' of a circle or a quantity. |
| ὑπερβολή | υπερβ | excess | exce | * | Verb: 'exceed', 'go to excess'. |
| ἔλλειψις | ελλει | deficiency | defici\|fall\|short\|missing | * | Verb: 'be deficient', 'fall short'. 'What is missing' at 1098a26. |
| λόγος | - | reason, account | - | - | See below. |
| ὀρθὸς λόγος | ορθ(οσ\|ον\|ου\|ω\|ῳ) λογ | correct reason | correct reason | * | |
| προαίρεσις | προαιρ | decision | deci | * | Verb: 'decide on'. The plan of the work itself at 1102a13 and 1179a35 is its 'purpose'. 'Choice' is kept for αἵρεσις. |
| αἱρετός | αιρετ | worth choosing | choos\|choice\|chose | * | |
| βούλησις | βουλησ(ισ\|ιν\|εωσ\|ει)(?![Ͱ-Ͽἀ-῿]) | wish | wish | * | The verb βούλεσθαι is 'wish' in III.2 and III.4, elsewhere 'wish' or 'want'. |
| βούλευσις | βουλευ | deliberation | delibera | * | |
| ἐπιθυμία | επιθυμ | appetite | appetit | * | Verb: 'have an appetite for'. |
| ὄρεξις | ορε(ξ\|γ\|κτ) | desire | desir | * | The general term. |
| θυμός | θυμ(οσ\|ον\|ου\|ω\|ῳ)(?![Ͱ-Ͽἀ-῿]) | spirit | spirit\|anger\|heart | * | 'Anger' only where the sense requires; 'heart' in verse. |
| ὀργή | οργ(η\|ην\|ησ\|ῃ\|ασ\|αι\|ιζ\|ισθ\|ιλ) | anger | ang\|irascib | * | |
| ἑκούσιον | εκουσι | voluntary | voluntar | * | |
| ἀκούσιον | ακουσι(?!ν) | involuntary | involuntar | * | |
| ἑκών | εκ(ων(?![Ͱ-Ͽἀ-῿])\|οντ) | willingly | willing\|voluntar | * | |
| ἄκων | ακ(ων\|οντ) | unwillingly | unwilling\|involuntar | * | |
| καλόν | (?<!φιλο)καλ(οσ\|ον\|ου(?![Ͱ-Ͽἀ-῿])\|ουσ(?![Ͱ-Ͽἀ-῿])\|ῳ\|α\|ων\|οισ\|η\|ην\|ησ\|αισ\|λιστ\|λιον\|λιω)(?!ουσι) | fine | fine\|beaut | * | Never 'noble'. 'Beautiful' of a body. |
| αἰσχρόν | αισχ(ρ\|ιον\|ιστ) | shameful | shame\|ugl | * | 'Ugly' of a body. |
| πρᾶξις | πραξ(ισ\|ιν\|εωσ\|ει\|εισ\|εων\|εσι\|εσιν)(?![Ͱ-Ͽἀ-῿]) | action | act | * | |
| ἐγκράτεια | εγκρατ | self-control | self-control | * | |
| ἀκρασία | ακρα(σι\|τ(η\|ησ\|ουσ\|εισ\|εσ\|ων)(?![Ͱ-Ͽἀ-῿])) | lack of self-control | self-control | * | Not 'incontinence' or 'weakness of will'. |
| ἡδονή | ηδον | pleasure | pleas | * | |
| λύπη | λυπ | pain | pain | * | |
| ἀνδρεία | ανδρει(α\|αν\|ασ\|ᾳ)(?![Ͱ-Ͽἀ-῿]) | courage | courag\|brave | * | |
| ἀνδρεῖος | ανδρει(οσ\|ον\|ου\|ῳ\|οι\|ων\|οισ\|οτ) | brave | brave\|courag | * | |
| δειλός | δειλ | cowardly | coward | * | |
| θρασύς | θρασ | rash | rash | * | |
| θάρρος | θαρρ | confidence | confiden | * | |
| φόβος | φοβ | fear | fear\|afraid\|frighten | * | |
| πάθος | παθ(οσ\|η\|ων\|εσι\|εσιν\|ουσ)(?![Ͱ-Ͽἀ-῿]) | feeling | feeling\|condition\|affect\|happen\|undergo\|befall | * | 'Feelings' of II.5 and Book VII; 'condition', 'misfortune' or 'what befalls' of states of the body and of events. |
| δύναμις | δυναμ(ισ\|ιν\|εωσ\|ει\|εισ\|εων\|εσι)(?![Ͱ-Ͽἀ-῿]) | capacity | capacit\|power | * | 'Power' of political or worldly power. |
| αὐτάρκεια | αυταρκ | self-sufficiency | self-suffic | * | |
| πολιτική | πολιτικ | politics | politic\|citizen | * | |
| κακία | κακι(α\|αν\|ασ\|ᾳ\|αι\|ων) | vice | vice\|worse | * | 'Worse' for the comparative κακίων. |
| μοχθηρία | μοχθηρ | wickedness | wicked\|bad | * | |
| ἐλευθεριότης | ελευθεριο | generosity | genero\|free | * | 'Of a free person' where birth and upbringing are meant (IV.8, X.6). |
| μεγαλοπρέπεια | μεγαλοπρεπ | magnificence | magnificen | * | |
| μεγαλοψυχία | μεγαλοψυχ | greatness of soul | great | * | Not 'pride' or 'magnanimity'. |
| δικαιοσύνη | δικαι | justice | just\|rightly | * | The adverb may be 'rightly' where justice is not the subject. |
| χρήματα | χρηματ | money | money | book_iv |  |
| ἄσωτος | ασωτ | wasteful | wasteful | book_iv | As ἀσωτία in II.7. |
| ἀνελεύθερος | ανελευθερ | stingy | sting\|slavish\|unfit | book_iv | As ἀνελευθερία in II.7. 'Unfit for a free person' of manners. |
| μικροψυχία | μικροψυχ | smallness of soul | small | * |  |
| χαῦνος | χαυν | vain | van\|vain | * | As χαυνότης in II.7. |
| πρᾶος | πρα(οσ\|ον\|ου\|ῳ\|οτη)(?![Ͱ-Ͽἀ-῿]) | mild | mild | book_iv | As πραότης in II.7. |
| ἀλαζών | αλαζ | boastful | boast | * | As ἀλαζονεία in II.7. |
| εἴρων | ειρων | self-deprecating | self-deprec | book_iv | As εἰρωνεία in II.7. |
| πλεονεξία | πλεονεκ | grasping | grasping | * | 'Graspingness' where a noun is needed. Never 'greed'. |
| ἴσος | ισ(οσ\|ον\|ου\|ῳ\|οι\|ουσ\|α\|αι\|η\|ην\|ησ\|ων\|οισ\|αισ\|οτησ\|οτητ.*\|αζ.*\|ασ.*)(?![Ͱ-Ͽἀ-῿]) | equal | equal | book_v |  |
| ἄνισος | ανισ(οσ\|ον\|ου\|ῳ\|α\|οι\|ων\|οτ) | unequal | unequal\|inequal | * |  |
| ἀναλογία | αναλογ | proportion | proportion | book_v |  |
| ἀντιπεπονθός | αντιπεπονθ | reciprocity | reciproc | * |  |
| νόμισμα | νομισμα | currency | currency\|coin | book_v, book_viii, book_ix, book_x |  |
| συνάλλαγμα | συναλλα | transaction | transact\|deal | * |  |
| νόμος | νομ(οσ\|ον\|ου\|ῳ\|οι\|ουσ\|οισ\|ων\|ιμ.*)(?![Ͱ-Ͽἀ-῿]) | law | law | * |  |
| ἐπιεικής | επιεικ | decent | decen\|equit | * | 'Equitable' and 'equity' in V.10, where it is set beside justice in the narrow sense, and at 1143a20–32. |
| νοῦς | νο(υσ\|υν\|υ\|ῳ)(?![Ͱ-Ͽἀ-῿]) | intellect | intellect\|sense\|mind | book_vi, book_x | νοῦν ἔχειν is 'to have sense'. |
| σύνεσις | συνεσ(ισ\|ιν\|εωσ\|ει)\|συνετ | understanding | underst | book_i, book_vi |  |
| εὐβουλία | ευβουλ | good deliberation | deliberat | * |  |
| δεινότης | δεινοτη | cleverness | clever | * | δεινός is 'clever' beside it, 'terrible' elsewhere. |
| αἴσθησις | αισθησ | perception | percep\|percei\|sense | * |  |
| θηριότης | θηρι(ωδ\|οτ) | beastliness | beast\|bestial | * |  |
| μαλακία | μαλακ | softness | soft | * |  |
| καρτερία | καρτερ | endurance | endur | * |  |
| φιλία | φιλι(α\|αν\|ασ\|ᾳ\|αι\|ων\|αισ\|κ.*)(?![Ͱ-Ͽἀ-῿]) | friendship | friend\|love | * | φιλικός is 'friendly'; τὰ φιλικά 'the marks of friendship'. |
| φίλος | φιλ(οσ\|ον\|ου\|οι\|ουσ\|οισ\|ων\|ῳ)(?![Ͱ-Ͽἀ-῿]) | friend | friend\|dear\|fond | book_viii, book_ix |  |
| φιλεῖν | φιλ(ει\|ειν\|ουσι\|ουσιν\|ουντ.*\|ων\|εισθ.*\|ουμεν.*\|ειται\|ουνται)(?![Ͱ-Ͽἀ-῿]) | love | lov\|friend | book_viii, book_ix | 'Friend' in the table is for φίλων, which has the same letters. |
| φίλησις | φιλησ(ισ\|ιν\|εωσ\|ει\|εισ\|εων) | affection | affection | * |  |
| φιλητός | φιλητ(?!ε) | lovable | lovable | * |  |
| φίλαυτος | φιλαυτ | self-lover | self-lov\|lover | * |  |
| εὔνοια | ευνοι\|ευνοω\|ευνουσ | goodwill | goodwill | * |  |
| ὁμόνοια | ομονο | concord | concord | * |  |
| εὐεργέτης | ευεργετ\|ευεργεσι | benefactor | benef\|good\|service | book_viii, book_ix | 'Benefit' for εὐεργεσία; the person helped is 'the beneficiary'. |
| κοινωνία | κοινωνι | community | communit\|associat\|shar | book_v, book_viii, book_ix | 'Association' for a partnership formed for a purpose. |
| βασιλεία | βασιλε(ια\|ιασ\|ιαν\|ιᾳ) | kingship | king | * |  |
| τυραννίς | τυρανν | tyranny | tyran | * |  |
| γένεσις | γενεσ(ισ\|ιν\|εωσ\|ει\|εισ\|εων)(?![Ͱ-Ͽἀ-῿]) | coming to be | com\|birth\|production\|generat | book_vi, book_vii, book_x | 'A process of coming to be', or 'a coming to be'. |
| κίνησις | κινησ(ισ\|ιν\|εωσ\|ει\|εισ\|εων)(?![Ͱ-Ͽἀ-῿]) | movement | movement | book_vii, book_x |  |
| θεωρία | θεωρ(ια\|ιαν\|ιασ\|ιᾳ\|ητικ.*)(?![Ͱ-Ͽἀ-῿]) | contemplation | contemplat\|consider\|stud | book_vi, book_vii, book_x | 'Consideration' or 'study' of an inquiry. |
| σχολή | σχολ(η\|ησ\|ην\|ῃ\|αζ.*\|αστ.*)(?![Ͱ-Ͽἀ-῿]) | leisure | leisure | book_x |  |
| παιδιά | παιδι(α\|αν\|ασ\|ᾳ\|αι\|αισ\|ων)(?![Ͱ-Ͽἀ-῿]) | play | play\|amus\|child | book_iv, book_x | 'Children' is in the table for παιδία, which has the same letters. |

## The advisory entries

**λόγος** is 'reason' for the faculty and for what it prescribes, 'account' for a
statement or definition, 'argument' or 'discussion' for a piece of reasoning. 'To
have reason' for λόγον ἔχειν; at the end of I.13 the Greek plays on 'take account
of' someone, so 'reason' and 'account' both have to be heard there.

**ἔργον** is 'function' in I.7 and II.6, 'product' for a thing made (I.1), and
'deed' or 'work' where the sense requires.

**ἀρχή** is 'starting point' in the method passages (I.4, I.7), 'principle' for a
first premise, which in action is the end (VI.5, VI.12, VII.8), and 'origin' in III.1–5, where the question is whether the origin
of an action is in the agent.

**τέλος** is 'end'; **τέλειος** 'complete', with 'more complete' for the
comparative. Never 'final' or 'perfect'.

**σπουδαῖος** is 'excellent': 'the excellent person'. **ἐπιεικής** is 'decent'.
**φαῦλος** is 'base', **κακός** 'bad', **πονηρός** 'vicious'. **ἀγαθός** is 'good'.

**τὸ διʼ ὃ / οὗ ἕνεκα**: 'that for the sake of which'. **καθʼ αὑτό**: 'in itself' or
'for itself'. **ἁπλῶς**: 'without qualification'; in the verse at 1106b35, 'simply'.
**ὡς ἐπὶ τὸ πολύ**: 'for the most part'. **τὰ ἐφʼ ἡμῖν**: 'what is up to us'.
**τὰ πρὸς τὸ τέλος**: 'what promotes the end', never 'means'. **ὡς δεῖ**: 'as one
should', and ὅτε δεῖ, ἐφʼ οἷς and the rest alike with 'should'. **θεωρεῖν** is
'consider' or 'study', and **θεωρία**, **θεωρητικός** 'contemplation',
'contemplative' where the life or the activity is meant. **νοῦς** is 'intellect',
but νοῦν ἔχειν 'to have sense'. **ἔθος** is 'habit', **ἐθίζειν** 'habituate', **ἦθος**
'character'. **νομοθέτης** is 'lawgiver'. **πόλις** is 'city'.

**The names in II.7**, which come back in Books III and IV:

- ἀναισθησία: insensibility
- ἀσωτία: wastefulness
- ἀνελευθερία: stinginess
- ἀπειροκαλία: tastelessness
- βαναυσία: vulgarity
- μικροπρέπεια: shabbiness
- χαυνότης: vanity
- μικροψυχία: smallness of soul
- φιλότιμος: lover of honour
- ἀφιλότιμος: indifferent to honour
- πραότης: mildness
- ὀργιλότης: irascibility
- ἀοργησία: inability to be angry
- ἀλήθεια: truthfulness
- ἀλαζονεία: boastfulness
- εἰρωνεία: self-deprecation
- εὐτραπελία: wit
- βωμολοχία: buffoonery
- ἀγροικία: boorishness
- ἄρεσκος: obsequious
- κόλαξ: flatterer
- δύσερις, δύσκολος: quarrelsome, surly
- αἰδώς: shame
- καταπλήξ: bashful
- ἀναίσχυντος: shameless
- νέμεσις: indignation
- φθόνος: envy
- ἐπιχαιρεκακία: spite

**Books IV and following**, by book:

- IV: δόσις 'giving', λῆψις 'taking'; δαπάνη 'expense'; ἀξία 'worth', ἄξιος 'worthy',
  ἀξιοῦν 'think oneself worthy of' or 'claim'; τιμή 'honour'. ἐπιδέξιος 'tactful'.
- V: ἀδικία 'injustice', ἀδίκημα 'act of injustice', ἀδικεῖν 'do injustice' or 'wrong',
  ἀδικεῖσθαι 'suffer injustice' or 'be wronged', δικαιοπραγεῖν 'act justly'. παράνομος
  'lawless'. διανεμητικόν 'distributive', διορθωτικόν and ἐπανορθωτικόν 'corrective'.
  κέρδος 'gain', ζημία 'loss'. χρεία 'need'. ἀτύχημα 'mishap', ἁμάρτημα 'mistake', βλάβη
  'harm'. The letters that stand for terms and lines are printed as Latin capitals, α = A,
  β = B, γ = C, δ = D, ε = E, ζ = F, as in a geometry book.
- VI: ἐπιστημονικόν 'the part that knows', λογιστικόν 'the part that calculates'; ποίησις
  'making'; ἀπόδειξις 'demonstration', ἐπαγωγή 'induction', συλλογισμός 'syllogism' (but
  'reasoning' where no form of argument is meant), ὑπόληψις 'supposition', δόξα
  'opinion'; καθόλου 'universal', καθ’ ἕκαστον 'particular', τὸ ἔσχατον 'what comes last',
  πρακτόν 'what can be done'; ἀγχίνοια 'quickness of mind', εὐστοχία 'good guessing',
  γνώμη 'judgment', συγγνώμη 'pardon' ('fellow judgment' where the Greek plays on
  γνώμη); πανουργία 'unscrupulousness'.
- VII: ἐγκρατής 'the self-controlled person', ἀκρατής 'the person who lacks self-control',
  ἀκρατεύεσθαι 'act without self-control'; τρυφή 'luxuriousness'; προπέτεια
  'impetuosity', ἀσθένεια 'weakness'; ἰσχυρογνώμων 'obstinate'; ἀνεμπόδιστος
  'unimpeded'; πρότασις 'premise'; τὰ ἔνδοξα 'the accepted opinions'.
- VIII and IX: χρήσιμον 'useful', ἡδύ 'pleasant'; ὑπεροχή 'superiority'; ἐραστής 'lover',
  ἐρώμενος 'beloved'; ἑταῖρος 'comrade'; συζῆν 'live together'; στέργειν 'be fond of';
  ἔγκλημα 'complaint'; παρέκβασις 'deviation', πολιτεία 'constitution'; τιμοκρατία
  'timocracy'. φίλος of a thing is 'dear'.
- X: παιδεία 'education'; νομοθετικός 'skilled in lawgiving'; συνεχής 'continuous'.

## Register

Lecture prose: plain, compressed, often abrupt. Do not smooth over a gap in the
argument, do not add a connective the Greek lacks, and do not spell out what
Aristotle leaves to be understood unless the English cannot stand without it.
