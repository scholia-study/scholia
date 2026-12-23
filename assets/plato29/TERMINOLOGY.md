# plato29 terminology standard

Governed renderings for the English *Lovers*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato28`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| φιλοσοφεῖν | (πε)?φιλοσοφ | do philosophy, philosophy | philosoph | * | One family throughout; the question is what it is. |
| ἐραστής | (αντ)?εραστ | lover, rival | lover\|rival | * | ἀντεραστής is 'rival'. |
| πολυμαθία | πολυμαθ | much learning | much learning | * | 133c–139a: the definition under test. |
| φιλογυμναστία | φιλογυμναστ | love of exercise | exercise | * | |
| πόνος | πον(οι\|οισ\|ουσ\|ων) | exertion | exert | * | πολυπονία is 'much exertion'. |
| μέτριος | μετρι | the right amount, in due measure | right amount\|measure | * | See below. Never 'moderate'. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| δημιουργός | δημιουργ | craftsman | craftsm | * | |
| ὕπακρος | υπακρ | second-best man | second-best | * | 136a–138e. A coinage: just short of the top. |
| δευτερεῖα | δευτερει | second place | second place | * | |
| πένταθλος | πενταθλ | pentathlete | pentathlete | * | |
| χρήσιμος | χρησιμ | useful | useful | * | |
| ἄχρηστος | αχρ(ηστ\|ει) | useless | useless | * | |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| κολάζειν | κολα(ζ\|στ) | discipline | disciplin | * | 137b–138e. One word for horses, dogs and lawbreakers, or the argument fails. |
| δικαιοσύνη | δικαιοσυν | justice | justice | * | As plato1. |
| σωφροσύνη | σωφρο | moderation, moderate | moderat | * | As plato1. |
| ἀγνοεῖν | αγνο | not know, fail to know | know | * | 137e–138a, against γιγνώσκειν 'know'. |
| βασιλεύς | βασιλ | king, kingly | king | * | |
| τύραννος | τυρανν | tyrant, tyrannical | tyran | * | |
| ἰατρός | ιατρ | doctor | doctor | * | |
| δικαστική | - | the judge's craft | - | - | 137d. |
| χρηστός, ἀγαθός | - | good | - | - | |
| πονηρός, μοχθηρός | - | bad | - | - | |
| καλόν / αἰσχρόν | - | fine / shameful | - | - | As plato2. Of the boys' looks, 'good-looking' or 'beautiful'. |
| ὠφελεῖν | - | benefit | - | - | |
| πολιτικός, οἰκονόμος, δεσπότης | - | statesman, household manager, master | - | - | 138b–c, with 'statesmanship', 'household management', 'mastery'. |
| μουσική / γυμναστική | - | music and poetry / athletics | - | - | 132d. |
| σοφός / ἀμαθής | - | wise, clever / ignorant | - | - | Of the two rivals 'the cleverer one', and at the end 'the clever one' and 'the ignorant one'. |

## The advisory entries

**μέτριος** cannot be 'moderate' here, because 'moderation' is σωφροσύνη, which the
last third is about. 'The right amount of exertion', 'food in the right amount';
at 136b, 'in due measure'. τὰ ἄμετρα is 'the wrong amount'.

**Short replies.** φημί 'I say so', φαίνεται 'it seems so', ἔοικεν 'it looks that way',
ὡμολόγει 'he agreed', συνεχώρει 'he granted it'. Vary as the Greek does, not more.

## Register

Socrates tells the story, light and a little mocking. The athlete is blunt and
tired; his rival, the clever one, is vain and eager to look good in front of the
boy. The work is plain and quick and probably not Plato's: translate it no better
than it is.
