# plato31 terminology standard

Governed renderings for the English *Symposium*, enforced by
`scripts/plato_staged_terminology_gate.py`. This file is the only place the
decisions live. Terms shared with the other dialogues follow the
`TERMINOLOGY.md` of `assets/plato1` to `assets/plato29`.

`stem` is a regex matched at the start of a word against accent-folded Greek.
`root` is the English substring that must then appear in the paired sentence.
`-` in the scope column means advisory: documented, not enforced.

| Greek | stem | English | root | scope | note |
|---|---|---|---|---|---|
| ἔρως, Ἔρως | ερω(σ\|τι\|τα\|τοσ\|τεσ\|τασ)(?!\w) | love, Love | love | * | The passion and the god. Never 'Eros'. See below. |
| ἐρᾶν | - | love, be in love with | - | - | |
| ἐρωτικά | ερωτικ | matters of love | love | * | What Socrates says is all he knows (177d). |
| ἐραστής | εραστ | lover | lover | * | |
| ἐρώμενος | ερωμεν | beloved | beloved\|loved | * | |
| παιδικά | παιδικ | the boy one loves | beloved\|boy\|love | * | As plato26. |
| χαρίζεσθαι | χαρι(ζ\|σ(τ\|α\|θ)) | gratify | gratif\|favour | * | As plato8. 182a–185b, 217a–219b. Plain, not coy. |
| φιλία | φιλι(α\|ασ\|αν\|ᾳ)(?!\w) | friendship, affection | friend\|affection | * | |
| ἐπιθυμεῖν | επιθυμ | desire | desir | * | 200a–207d. |
| ἐνδεής | ενδε(ησ\|εσ\|εεσ\|ια\|ιαν\|ιᾳ\|ειᾳ\|εια)(?!\w) | lacking, in need of | lack\|need\|want | * | 200a–204d. |
| κάλλος | καλλ(οσ\|ουσ\|ει\|ονη)(?!\w) | beauty | beaut | * | |
| καλός | - | beautiful / fine | - | - | See below. |
| αἰσχρός | αισχρ | shameful / ugly | sham\|ugl\|disgrac | * | See below. |
| δαίμων | δαιμ(ων\|ον(?!ιε)) | spirit | spirit | * | 202d–203a, with δαιμόνιον, 'of the spirits'. The address ὦ δαιμόνιε (223a) is 'my good fellow'. As plato28. |
| μαντική | μαντικ | divination | divin\|prophe\|seer | * | 188b–d, 202e–203a. |
| ἐπιστήμη | επιστημ | knowledge | know | * | As plato1. |
| ὀρθὴ δόξα | - | right opinion | - | - | 202a. |
| ἀμαθία | αμαθ | ignorance | ignoran | * | |
| σοφός | σοφ(ο\|ω\|ια\|ιᾳ\|οι\|η)(?!\w*στ) | wise, wisdom | wis\|clever\|skill | * | |
| φρόνησις | φρονησ(ισ\|ιν\|εωσ\|ει)(?!\w) | good sense | sense\|wisdom | * | As plato28. Kept beside σοφία. |
| φιλοσοφεῖν | φιλοσοφ | do philosophy, philosopher | philosoph\|wisdom | * | At 203d–204b 'lover of wisdom' may be needed to show why. |
| ἀρετή | αρετ | virtue | virtue | * | As plato1. |
| σωφροσύνη | σωφρ | moderation | moderat | * | As plato1. |
| ἀνδρεία | ανδρει | courage | courag | * | |
| ἀγαθόν | αγαθ(οσ\|ον\|ου\|ω\|οι\|οισ\|ουσ\|α\|η)(?!\w) | good | good | * | As plato1. |
| εὐδαίμων | ευδαιμ | happy | happ | * | As plato2. |
| ἀθάνατος | αθανα | immortal | immortal | * | 206e–212a. |
| θνητός | θνητ | mortal | mortal | * | |
| κυεῖν, κύησις | κυ(η\|ου(ν\|σ)\|εω) | be pregnant | pregnan\|conce\|bear | * | 206c–209c, of men as of women. |
| τίκτειν, τόκος | (τικτ\|τοκο) | give birth, birth | birth\|bear\|bore\|born | * | 206b–210d. |
| γεννᾶν, γέννησις | γενν(?!αι)(α\|ησ) | beget | beget\|begot | * | 206c–212a. Kept apart from τίκτειν. |
| ψυχή | ψυχ(η\|α\|ῃ\|ω) | soul | soul | * | As plato1. |
| νόμος | - | custom / law | - | - | See below. |
| ὕβρις | υβρ | insolence, insolent | insolen\|outrag | * | See below. |
| ἐγκώμιον | εγκωμ | speech in praise, praise | prais | * | |
| ἔπαινος | επαιν | praise | prais\|compliment\|commend | * | Same rendering as ἐγκώμιον: the speakers use both. |
| ἰατρική | ιατρικ | medicine | medic\|doctor | * | 186a–188d. |
| ἁρμονία | αρμονι | harmony | harmon | * | 187a–188a. |
| ὁμόνοια | ομονοι | concord | concord | * | 186e–187c. |
| πάνδημος | πανδημ | Common | common | * | 180d–185c, 187e: the Common Aphrodite and her Love. |
| οὐράνιος | ουρανι(α\|ο\|ω) | Heavenly | heaven | * | 180d–187d. |
| Πόρος / Πενία / Μῆτις | - | Plenty / Poverty / Cunning | - | - | 203b–e. πόριμος: 'resourceful'. |
| σάτυρος, σιληνός | σατυρ | satyr, Silenus | satyr | * | 215a–222d. Plural 'Silenuses'. |
| ἀγάλματα | αγαλμ | images | image\|statue | * | 215b–222a: the gods inside. |
| εἴδωλον | ειδωλ | phantom | phantom | * | 212a. As plato26. |
| μέθη, μεθύειν | μεθυ | be drunk | drunk\|drink | * | |

## The advisory entries

**Ἔρως** is 'Love' where the god is spoken of and 'love' where the passion is. The
speakers slide from one to the other; follow the capital in the Greek, and the
sense where a sentence would read oddly. Love is 'he' as a god.

**καλός / αἰσχρός.** 'Beautiful' of faces, bodies and speeches, and without exception
from 197b to 212c, where the argument depends on it: 'beautiful' against 'ugly', and
'the beautiful' for τὸ καλόν. Of conduct, chiefly in the speeches of Phaedrus and
Pausanias, 'fine' or 'honourable' against 'shameful'. In Pausanias' argument
(180e–185b) hold to 'fine' and 'shameful'.

**νόμος** is 'custom' in Pausanias' speech, where it is what each city thinks of
lovers, and 'law' elsewhere (196c, 209d, 210c). At 181d–e he wishes for a rule that
does not exist and says that good men lay it down for themselves: 'law' there too.

**ὕβρις.** 'You're an insolent man, Socrates' (175e, 215b): he makes fun of people to
their faces. The word comes back at 219c, where Alcibiades has him on trial for it,
and must be recognizable there.

**ποίησις** at 205b–c is 'making' in the wide sense, of which 'poetry' is one part.
Both words must be there or the point is lost.

**Names as jokes.** The rhyme Παυσανίου παυσαμένου (185c) is remarked on by the
speaker and needs an English equivalent in sound.

## Register

Six men and a gatecrasher, each with a voice. Phaedrus is earnest and bookish.
Pausanias is a pleader, long and qualified. Eryximachus is a doctor and lectures.
Aristophanes tells a tall story with a straight face and then stops joking. Agathon
is all balance and jingle, and his last page is meant to be too much. Socrates is
plain, quick with questions; Diotima is brisk with him, then exalted (210a–212a),
where the sentences are long and must climb. Alcibiades is drunk, frank and hurt.
Between the speeches it is easy talk.
