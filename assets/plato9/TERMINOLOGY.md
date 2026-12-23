# plato9 terminology standard

Governed renderings for the English *Cratylus*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato8`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ὄνομα | ονομα(?!ζ\|σ) | name | name\|word\|noun | * | 'Name' throughout: the dialogue treats every noun and adjective as a name. 'Word' only where 'name' would mislead. |
| ὀνομάζειν | ονομα(ζ\|σ) | name | nam\|call | * | The verb. Same rendering as ὄνομα. |
| ὀρθότης | ορθοτη | correctness | correct | * | The dialogue's subject. |
| ὀρθῶς | ορθ(ωσ\|ον\|α\|η)(?!\w) | correctly | correct\|right | * | Same rendering as ὀρθότης where names are at issue. |
| φύσις | φυσ(ισ\|ιν\|εωσ\|ει)(?!\w) | nature | natur | * | Against νόμος and συνθήκη, 383a–391a. |
| συνθήκη | συνθηκ | agreement | agree | * | 384d, 433e–435c: against nature. Here 'agreement', since it is a settled use and no contract. |
| νομοθέτης | νομοθετ | lawgiver | lawgiver | * | 388e–390d and after: he makes the names. As plato22. |
| διαλεκτικός | διαλεκτικ | dialectician | dialectic | * | 390c–d. As plato8. |
| μίμημα | μιμη | imitation | imitat | * | 423a–434b. |
| εἰκών | εικ(ων\|ον\|οσιν)(?!\w) | image | image\|eikon | * | 430b–439b. At 420d the match is the participle eikon, "yielding". |
| ὅμοιος | ομοι(ο\|α\|ω) | like | like\|similar\|alike\|same | * | |
| δήλωμα | δηλω | make clear, show | clear\|show\|reveal\|express\|indicat | * | 423a–435d: what a name does. |
| γράμμα | γραμματ | letter | letter | * | |
| συλλαβή | συλλαβ | syllable | syllabl | * | |
| στοιχεῖον | στοιχει | element | element\|letter | * | 422a–434b. |
| ῥοή | ρο(η\|ησ\|ην\|αι\|ᾳ\|ασ)(?!\w) | flow | flow | * | 402a–440d: Heraclitus's flux. |
| κίνησις | κινη | motion | motion\|mov\|kinēsis | * | |
| φορά | (?<!\w)φορ(α\|ας\|αν)(?!\w) | movement | movement\|phora | * | Kept apart from κίνησις, "motion". |
| οὐσία | ουσι(α\|ασ\|αν\|ᾳ)(?!\w) | being | being | * | 385e–388c, 401c, 423e–424b. |
| ὄργανον | οργαν | tool | tool | * | 387d–390d. |
| κερκίς | κερκι | shuttle | shuttle\|weav | * | 387e–390b. |
| ψευδής | ψευδ | false | fals\|lie\|lying | * | 385b–c, 429c–431c. |
| ἔθος | εθο(σ\|υσ)(?!\w) | custom | custom\|habit | * | 434e–435b, 384d. |
| βάρβαρος | βαρβαρ | foreign | foreign | * | 409d–e, 421c–d: Greek for not Greek. Never 'barbarian'. |
| ἥρως | - | hero | - | - | 398c–e. |
| δαίμων | - | spirit | - | - | 397d–398c. Never 'demon'. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| σοφός | σοφ(ο\|ω\|ια\|οι\|η\|ην)(?!σ?τ) | wise | wis\|clever\|skill | * | |
| τέχνη | τεχν(η\|α\|ῃ\|ω)(?!ι) | craft | craft | * | As plato1. Never 'art'. |
| θεός | - | god | - | - | 'The god' with the article, never 'God'. |

## The advisory entries

**The etymologies.** Some hundred and forty Greek words are explained from other
Greek words (391d–427d). The reader must be able to see the pun, so give the
Greek word in transliteration with its meaning the first time it is explained:
'Hades' needs only the name; for a common noun write 'the word *psyche*, soul'
as 'psyche, the soul'. Give the words it is derived from the same way:
'anathrōn ha opōpe, one who looks up at what he has seen'. Use plain
transliteration without accents, with ē and ō, set off by commas or by 'the word'
and never by quotation marks, italics or parentheses. Keep one sentence for one
sentence, however long it grows.

**Letters** discussed as letters (426c–427d) are named: rho, iota, delta, tau,
lambda, gamma, nu, alpha, eta, omicron.

**The 'inspiration of Euthyphro'** (396d) is the Euthyphro of plato3.

## Register

Hermogenes is patient, honest and out of his depth. Socrates is having fun: the
etymologies pour out, half in earnest, and he keeps saying so. Cratylus, who
joins at 427d, is young, terse and certain. The last pages (439b–440e) are quiet
and serious.
