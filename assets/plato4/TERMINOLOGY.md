# plato4 terminology standard

Governed renderings for the English *Crito*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow
`assets/plato1/TERMINOLOGY.md`, `assets/plato2/TERMINOLOGY.md` and
`assets/plato3/TERMINOLOGY.md`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| νόμος | νομ(οσ\|ου\|ω\|ον\|οι\|ων\|οισ\|ουσ\|ιμα)(?!\w) | law | law | * | They speak as persons from 50a on: 'the laws', and 'we' in their own mouths. |
| πείθειν | πειθει(ν\|)(?!\w)\|πεισ(α\|ῃ) | persuade | persua | * | The active verb. 'Persuade or obey' (51b–52a) is the laws' whole case, so the word must not vary. |
| πείθεσθαι | - | obey | - | - | See below. |
| ὁμολογία | (καθ)?[οω]μολογ | agreement | agree | * | Noun and verb. What Socrates and Crito agreed (49a–e) and what Socrates agreed with the laws (52a–54c) are one word in Greek, and the argument passes from the first to the second. |
| συνθήκη | συνθηκ | contract | contract | * | Always beside ὁμολογία, so it needs its own word. |
| δίκαιος | δικαι(?!σ?(?!\w)) | just | just | * | As plato1. Noun, adjective and adverb. The verdicts of the courts (δίκαι, 50b–c) are 'judgments'. |
| ἀδικεῖν | αδικ | do wrong | wrong\|unjust\|injust | * | As plato2: 'do wrong', passive 'be wronged'. |
| ἀνταδικεῖν | ανταδικ | do wrong in return | in return | * | 49b–54c. |
| κακουργεῖν | κακουργ | harm | harm | * | 49c. Apart from ἀδικεῖν, because Socrates has to argue that the two are the same. |
| ἀντικακουργεῖν | αντικακουργ | harm in return | in return | * | 49c, 54c. |
| κακῶς ποιεῖν | - | treat badly | - | - | 49c–50a. Neither 'harm' nor 'wrong': see κακουργεῖν. |
| δόξα | δοξ(ασ\|αν\|ων\|ησ\|α)(?!\w) | opinion | opinion\|reputation | * | 'Opinion', of the many and of the one. Of what people will say about Crito (44c) it is 'reputation'. |
| οἱ πολλοί | (οι\|των\|τουσ) πολλ(οι\|ων\|ουσ)(?!\w) | the many | many | * | Set against 'the one' who understands (47a–48a). |
| ἐπαΐων | επαι(ων\|οντ) | the one who understands | understand | * | 47b–48a. |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| σοφός | σοφ | wise | wis | * | |
| πόλις | πολι(σ\|ν)(?!\w) | city | city | * | As plato1. Never 'state'. |
| πατρίς | πατρι(σ\|δ) | country | country | * | 51a–c, beside πόλις. |
| πολιτεύεσθαι | πολιτευ | live as a citizen | citizen | * | 52c–d. |
| δοῦλος | δουλ(ο\|ευ) | slave | slave | * | |
| αἰσχρός | αισχ | shameful | shame | * | With αἰσχύνεσθαι, 'be ashamed'. |
| ὅσιος | οσι | pious | pious | * | As plato3. |
| διαφθείρειν | - | ruin / corrupt | - | - | See below. |
| ἐπιτήδειος | - | friend | - | - | The people close to one. φίλος is also 'friend'. |
| ξένος | - | friend abroad | - | - | A guest-friend in Thessaly (45c, 53d). At 54a, of the children, 'foreigners'. |
| βιωτόν | - | worth living | - | - | 47d–e. |
| χρηστός / πονηρός | - | good / bad | - | - | Of opinions, 47a. |
| ὁ θεός | - | the god | - | - | 54e, the last word. Not 'God'. |

## The advisory entries

**πείθεσθαι** is 'obey' of the laws and of the one who understands, but when
Crito begs πιθοῦ and πείθου μοι (44b, 45a, 46a) he is asking to be listened to:
'do as I say', 'listen to me'. Socrates' πείσομαι at 48e answers him in the same
sense. The future πείσομαι also belongs to πάσχω, 'suffer' (47c).

**διαφθείρειν** is 'ruin' of a body or of whatever justice benefits (47d–48a) and
'corrupt' in the charge against Socrates, which the laws turn on him: a corrupter
of laws and so of the young (53b–c). At 50b and 52c it is what escape does to
verdicts and to laws: 'destroy'.

## Register

Two old friends before dawn in a prison cell. Crito is anxious, warm and rushed,
and piles up reasons as they come to him. Socrates is calm and affectionate. The
laws are severe but not pompous: they question him as he questions other people.
