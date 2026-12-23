# plato23 terminology standard

Governed renderings for the English *Epinomis*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato22`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| σοφία | σοφ(ια\|ιασ\|ιαν\|οσ\|ον\|οι\|ωτ) | wisdom | wis | * | The question of the dialogue. |
| φρόνησις | φρονησ(ισ\|ιν\|εωσ\|ει)(?!\w) | understanding | understanding\|wisdom\|intelligen | * | 974b–977d. Kept beside σοφία. |
| ἀριθμός | αριθμ | number | number | * | 976d–979b, 990c–991b. |
| ἐπιστήμη | επιστημ | knowledge, science | know\|science | * | |
| σῶμα | σωμα | body | bod | * | 980d–985b. |
| ζῷον | ζῳ | living thing | living\|creature\|animal | * | 980c–985b. |
| αἰθήρ | αιθ(ηρ\|ερ) | ether | ether | * | 981c, 984b–e. |
| δαίμων | δαιμ(ων\|ον(?!ι)) | spirit | spirit\|divin | * | 984e–985b. As plato9. |
| κόσμος | - | world, order | - | - | 986b–987b. At 987b the eighth power, 'the heavens'. |
| ἄστρον | αστρ(ον\|α\|ων\|οισ)(?!\w) | star | star | * | |
| ἀστρονομία | αστρονομ | astronomy | astronom | * | 990a. |
| γεωμετρία | γεωμετρ | geometry | geometr | * | 990d. |
| εὐσέβεια | ευσεβ | reverence | reveren | * | 989b–990a. As plato3. |
| εὐδαίμων | ευδαιμ | happy | happ | * | 973c, 992b–d. |
| ἀνάγκη | - | necessity | - | - | 982b–c. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| θεός | - | god | - | - | 'The god' with the article, never 'God'. |

## The advisory entries

**The planets** (987b–d) are 'the star of Hermes', 'of Aphrodite', and so on, as
the speaker says and for the reason he gives.

## Register

Three old men, the same as in the *Laws*. The Athenian speaks almost alone, in
long, solemn, sometimes tangled sentences. Keep each sentence whole and make it
construe; keep the solemnity without padding.
