# plato30 terminology standard

Governed renderings for the English *Timaeus*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato29`; the story of Atlantis
follows `assets/plato24`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| δημιουργός | δημιουργ | craftsman | craft | * | Never 'Demiurge'. The verb: 'craft'. |
| παράδειγμα | παραδειγμ | pattern | pattern\|example | * | As plato27. 28a–49a. |
| εἰκών | εικον(α\|οσ\|ι) | likeness | likeness\|image | * | 29b–c, 37d, 52c, 92c. |
| εἰκὼς λόγος, εἰκὼς μῦθος | εικο(σ(?!ι)\|τ) | likely | likel\|probab\|reasonabl\|natural\|expect | * | 'A likely account', 'a likely story', wherever the phrase comes back. |
| νοῦς | (νουσ\|νουν\|νου\|νῳ)(?!\w) | reason | reason\|sense\|mind\|attent | * | See below. |
| νοητός | νοητ | intelligible | intelligib | * | 30c–92c. |
| λογισμός | λογισμ | reasoning | reason\|calculat | * | |
| λόγος | - | account | - | - | See below. |
| δόξα | δοξ(ασ\|αν\|ησ\|α\|αι)(?!\w) | opinion | opinion | * | As plato1. |
| ἀλήθεια | - | truth | - | - | 29c: truth stands to belief (πίστις) as being to becoming. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| φρόνησις | φρονησ(ισ\|ιν\|εωσ\|ει\|εισ)(?!\w) | understanding | understand\|wisdom\|intelligen | * | As plato23. |
| αἴσθησις | αισθησ | perception | percept\|percei\|sens | * | As plato10. |
| οὐσία | ουσι(α\|ασ\|αν\|ᾳ)(?!\w) | being | being | * | As plato13. |
| γένεσις | γενεσ(?!θ) | becoming, coming to be | becom\|coming\|come\|came\|birth\|generation\|origin | * | See below. |
| ταὐτόν / θάτερον | θατερ | the same / the different | different\|other | * | 35a–44b. Lowercase, with the article. As plato11. |
| ὁ κόσμος | κοσμ(οσ\|ον\|ου\|ῳ)(?!\w) | world | world\|order\|adorn | * | |
| οὐρανός | ουραν(οσ\|ον\|ου\|ῳ)(?!\w) | heaven | heaven\|sky | * | At 28b Timaeus says it is another name for the world. |
| τὸ πᾶν | - | the universe | - | - | 'The whole' for τὸ ὅλον. |
| ζῷον | ζῳ(ον\|ου\|α\|ων\|οισ) | living thing | living\|creature\|animal | * | As plato23. The world is one. |
| ψυχή | ψυχ(η\|ησ\|ην\|ασ)(?!\w) | soul | soul | * | As plato1. |
| σῶμα | σωμα(?!τοειδ) | body | bod | * | |
| χρόνος | χρον(οσ\|ου\|ον\|ῳ)(?!\w) | time | time\|long\|while | * | |
| αἰών, αἰώνιος | αιων | eternity, eternal | etern\|life | * | 37d–38c. |
| ἀίδιος | αιδι | everlasting | everlasting | * | 29a, 37c–40b. Kept apart from αἰώνιος. |
| περίοδος | περιοδ | revolution | revolution\|circuit | * | 34a–47d, 90d. |
| ἀνάγκη | αναγκη(σ\|ν)?(?!\w) | necessity | necess\|must\|need\|bound\|compel\|forc | * | 47e–48a, 68e–69a: the other cause, beside reason. |
| αἰτία | αιτια(σ\|ν\|ι\|ισ)?(?!\w) | cause | cause\|reason\|responsib\|blame | * | |
| συναίτιον | συναιτι | contributory cause | contribut | * | 46c–e, 76d. |
| ὑποδοχή | υποδοχ | receptacle | recept\|receiv | * | 49a–51a, 73a. |
| τιθήνη | τιθην | nurse | nurse | * | 49a, 52d, 88d. |
| χώρα | - | space | - | - | 52a–53a. 'Country', 'land' or 'place' elsewhere. |
| στοιχεῖον | στοιχει | element | element | * | 48b–61a. The word also means a letter of the alphabet, hence 'syllables' at 48c. |
| τρίγωνον | τριγων | triangle | triang | * | 53c–89c. |
| εἶδος, ἰδέα | - | form / kind / shape | - | - | 'Form' of what is grasped by thought (51b–52a); 'kind' where things are sorted; 'shape' of what is seen. Never 'idea'. |
| γένος | - | kind | - | - | |
| δύναμις | δυναμ(ισ\|ιν\|ει\|εισ\|εων\|εωσ)(?!\w) | power | power\|force\|propert\|abil | * | |
| πάθος, πάθημα | - | effect / what a thing undergoes | - | - | See below. |
| συμμετρία | συμμετρ | proportion | proportion\|commensur\|measure | * | 87c–90a. |
| ἀναλογία | αναλογ(ι(α\|ασ\|ων)\|α)(?!\w) | proportion | proportion | * | Same rendering as συμμετρία. 31c–32c, 56c, 69b: of numbers. |
| ἁρμονία | αρμονι | harmony | harmon | * | |
| ἡδονή | ηδον | pleasure | pleas | * | |
| λύπη | λυπ | pain | pain\|distress | * | |
| θυμός | θυμο(σ\|υ\|ν)(?!\w) | spirit | spirit\|anger | * | 69d–70d. As plato1. |
| ἐπιθυμία | επιθυμ | desire, appetite | desir\|appetit | * | |
| μυελός | μυελ | marrow | marrow | * | |
| ὀστοῦν | οστ(ου\|ω\|ᾳ\|α\|ει) | bone | bon | * | |
| σάρξ | σαρ(κ\|ξ) | flesh | flesh | * | |
| νεῦρον | νευρ | sinew | sinew | * | Never 'nerve'. |
| φλέψ | φλεβ | vein | vein | * | Arteries are not yet told apart. |
| χολή | χολ(η\|ησ\|ην\|ασ\|ωδ) | bile | bil | * | |
| φλέγμα | φλεγμα(?!ιν) | phlegm | phlegm | * | |
| ἧπαρ | ηπα | liver | liver | * | |
| ὄψις | οψ(ισ\|ιν\|εωσ\|ει)(?!\w) | sight | sight\|eye\|vision\|look | * | 45b–47c, 67c–68b. At 67d–e the stream that leaves the eye. |
| νόσος, νόσημα | νοσ(ο\|ημ) | disease | disease\|ill\|sick | * | 81e–89d. |
| μαντική | μαντ(ικ\|ε) | divination | divin\|prophe\|oracle | * | 71a–72b. |
| ἀρετή | αρετ | virtue | virtue\|excellence\|fertil | * | As plato24. |
| ἀγαθόν | αγαθ(οσ\|ον\|ου\|ων\|οι\|α\|η)(?!\w) | good | good\|best\|better | * | As plato1. |
| μίμημα, μιμεῖσθαι | μιμ(η\|ο\|ε) | imitation | imitat\|cop | * | 38a–51b. |

## The advisory entries

**νοῦς** is 'reason', the partner of necessity in the plan of the whole work (47e–48a),
and the thing set against true opinion at 51d–e. Not 'mind' or 'intellect'. In the
idioms (νοῦν ἔχειν, προσέχειν τὸν νοῦν) 'have sense', 'pay attention'.

**λόγος** is 'account' or 'speech', and at 53c, 87c or in arithmetic 'proportion' or
'ratio'. Not 'reason', which is νοῦς. It stays 'account' where the lower parts of the soul
hear it or fail to (70a–b, 71a, 71d, 91b), so the link shows. ἄλογος is 'without an account' at 28a and
51e, otherwise 'irrational' or 'unreasoning'. μῦθος is 'story'.

**γίγνεσθαι** against **εἶναι** is the hinge at 27d–29d, 37e–38b and 49a–52d: 'come to be'
or 'become' against 'be', and never let one do for the other. γεγονώς is 'having come
to be', 'which has come to be'. Read every tense: at 37e–38a the tenses are the
subject.

**πάθος, πάθημα** cover what is done to a thing, what it is like as a result, and what
is felt. From 61c to 68d, on heat, taste and colour, 'effect' (on the body) or
'sensation'; of the marrow or the soul 'what happens to it', 'condition'. Not
'affection'.

**The father, the maker, the one who put it together** are the craftsman's other
descriptions: keep each as the Greek has it. 'The god' or 'god', never 'God'.

**Numbers and fractions** (35b–36d, 53c–55c) are exact. Write them as words, and check
each against the Greek.

**Colours, metals, juices and ailments** have Greek names with no sure match. Choose
the plain English word and report the doubtful ones; do not transliterate.

## Register

Socrates, Critias and Hermocrates talk like well-bred men on a holiday, with old
courtesies. Critias' tale is an old man's story, clear and quick. Timaeus gives a
lecture: one voice for a hundred pages, dense, sometimes lofty, often apologizing for
being only likely. His sentences are the longest in Plato. Keep each one whole, but
build it out of clear English clauses in an order that English can follow; use `;`,
`:` and the dash freely. A reader must be able to follow the anatomy and the geometry
without the Greek.
