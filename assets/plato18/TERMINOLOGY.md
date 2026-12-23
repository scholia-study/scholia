# plato18 terminology standard

Governed renderings for the English *Greater Hippias*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato17`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| καλόν | καλ(οσ\|ου\|ω\|ον\|οι\|ων\|οισ\|ουσ\|η\|ησ\|ην\|αι\|ασ\|α)(?!\w) | beautiful | beaut | * | The dialogue's subject, so one word throughout, even of laws, pursuits and spoons, where plato2 has 'fine'. The adverb καλῶς is free. |
| κάλλος | καλλ(οσ\|ουσ\|ει)(?!\w) | beauty | beaut | * | |
| κάλλιστος | καλλι(στ\|ον(?! (οισθα\|εισεται))\|ω) | most beautiful | beaut | * | The adverb κάλλιον with a verb of knowing is 'better'. |
| αἰσχρός | αισχ(ρ\|ι) | ugly | ugl\|shame | * | 'Ugly', the opposite of 'beautiful' here; 'shameful' of conduct if 'ugly' will not serve. |
| πρέπον | πρεπ | fitting | fit | * | 290c–294e. |
| χρήσιμον | χρησιμ | useful | useful | * | 295c–297d. |
| δύναμις | δυναμ(ισ\|ιν\|ει\|εωσ) | power | power | * | 295e–297d. |
| φαίνεσθαι | - | appear | - | - | 294a–e, against εἶναι. |
| ἡδύς | ηδ(υ\|εα\|ιστ\|εοσ\|ονη)(?!\w*ν\w) | pleasant | pleas\|sweet\|glad | * | 297e–303e. |
| χρυσός | χρυσ | gold | gold | * | 289e–291c. |
| παρθένος | παρθεν | girl | girl | * | 287e–289d. |
| ἀμφότερος | αμφοτερ | both | both | * | 299b–303d. |
| ἑκάτερος | εκατερ | each | each\|either | * | 299b–303d. |
| ἀνάξιος | - | worth nothing | - | - | 283c and after. |
| σοφιστής | σοφιστ | sophist | sophist | * | |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| πόλις | πολι(σ\|ν)(?!\w) | city | cit | * | As plato1. Never 'state'. |
| νόμος | νομ(οσ\|ου\|ω\|ον\|οι\|ων\|οισ\|ουσ)(?!\w) | law | law | * | |
| ὠφέλιμος | ωφελ | beneficial | benefi | * | Noun, verb and adjective. |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |

## The advisory entries

**The rude man.** Socrates quotes an acquaintance who keeps interrupting and who
is plainly himself. Hippias never notices. Keep 'he will say', 'he will ask'.

**καλόν.** English has no word that does all of this work. 'Beautiful' is kept
because the examples (a girl, a mare, a pot, gold) need it and because the
refutations need one word. A burial that is 'beautiful' for a man is meant to
sound a little odd.

## Register

Comedy. Hippias is splendid, generous and impossible to insult; Socrates is all
admiration. Keep the compliments thick and the replies self-satisfied.
