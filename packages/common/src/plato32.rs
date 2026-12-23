//! Canonical data for plato32 — Plato's *Phaedo* (Φαίδων) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato32",
    tei_file: "tlg0059.tlg004.perseus-grc2.xml",
    slug: "phaedo",
    title_grc: "Φαίδων",
    title_en: "Phaedo",
    original_year: -380,
    volume: "I",
    volume_year: "1905",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus I (Oxford: Clarendon Press, 1905). The \
words and the Stephanus pagination are Burnet's; the transcription was taken from the \
Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and apparatus \
of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Phaedo (Φαίδων) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nPhaedo and Echecrates talk at the opening, twice in the middle and at the close. The rest is \
Phaedo's story of Socrates' last day, told in long speeches, and Socrates, Simmias, Cebes \
and the others are heard only as he reports them, so no further speakers' names stand in the text. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Phaedo, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus I (Oxford, 1905).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "57a",
        depth: 0,
        label: "Echecrates Asks about the Last Day",
        opens: Opening::Section,
    },
    Division {
        stephanus: "59c",
        depth: 0,
        label: "The Friends at the Prison",
        opens: Opening::Speech("ἐγώ σοι ἐξ ἀρχῆς"),
    },
    Division {
        stephanus: "60c",
        depth: 0,
        label: "Socrates Turns to Verse",
        opens: Opening::Sentence("ὁ οὖν Κέβης ὑπολαβών"),
    },
    Division {
        stephanus: "61c",
        depth: 0,
        label: "Why We May Not Take Our Own Lives",
        opens: Opening::Sentence("καὶ ὁ Σιμμίας, οἷον παρακελεύῃ"),
    },
    Division {
        stephanus: "63b",
        depth: 0,
        label: "The Philosopher's Readiness to Die",
        opens: Opening::Sentence("δίκαια, ἔφη, λέγετε"),
    },
    Division {
        stephanus: "66b",
        depth: 0,
        label: "The Body in the Way",
        opens: Opening::Sentence("οὐκοῦν ἀνάγκη, ἔφη"),
    },
    Division {
        stephanus: "68b",
        depth: 0,
        label: "True Courage and Moderation",
        opens: Opening::Sentence("οὐκοῦν ἱκανόν σοι τεκμήριον"),
    },
    Division {
        stephanus: "69e",
        depth: 0,
        label: "Cebes Doubts That the Soul Survives",
        opens: Opening::Sentence("εἰπόντος δὴ τοῦ Σωκράτους"),
    },
    Division {
        stephanus: "70c",
        depth: 0,
        label: "Opposites Come from Opposites",
        opens: Opening::Sentence("σκεψώμεθα δὲ αὐτὸ τῇδέ"),
    },
    Division {
        stephanus: "72e",
        depth: 0,
        label: "Learning Is Recollection",
        opens: Opening::Sentence("καὶ μήν, ἔφη ὁ Κέβης ὑπολαβών"),
    },
    Division {
        stephanus: "77a",
        depth: 0,
        label: "Half the Proof",
        opens: Opening::Sentence("τί δὲ δὴ Κέβητι"),
    },
    Division {
        stephanus: "78b",
        depth: 0,
        label: "The Soul Is Like What Is Unseen",
        opens: Opening::Sentence("οὐκοῦν τοιόνδε τι"),
    },
    Division {
        stephanus: "80c",
        depth: 0,
        label: "Where Souls Go",
        opens: Opening::Sentence("ἐννοεῖς οὖν, ἔφη"),
    },
    Division {
        stephanus: "82b",
        depth: 0,
        label: "How Philosophy Frees the Soul",
        opens: Opening::Sentence("εἰς δέ γε θεῶν γένος"),
    },
    Division {
        stephanus: "84c",
        depth: 0,
        label: "The Song of the Swans",
        opens: Opening::Sentence("σιγὴ οὖν ἐγένετο"),
    },
    Division {
        stephanus: "85e",
        depth: 0,
        label: "Simmias: The Soul as an Attunement",
        opens: Opening::Sentence("ταύτῃ ἔμοιγε"),
    },
    Division {
        stephanus: "86d",
        depth: 0,
        label: "Cebes: The Weaver and His Cloak",
        opens: Opening::Sentence("διαβλέψας οὖν ὁ Σωκράτης"),
    },
    Division {
        stephanus: "88c",
        depth: 0,
        label: "Echecrates Breaks In",
        opens: Opening::Speech("νὴ τοὺς θεούς, ὦ Φαίδων"),
    },
    Division {
        stephanus: "89c",
        depth: 0,
        label: "The Hatred of Argument",
        opens: Opening::Sentence("οὐδὲν διοίσει, ἔφη"),
    },
    Division {
        stephanus: "91c",
        depth: 0,
        label: "The Answer to Simmias",
        opens: Opening::Sentence("ἀλλ’ ἰτέον, ἔφη"),
    },
    Division {
        stephanus: "95a",
        depth: 0,
        label: "What Cebes Asks For",
        opens: Opening::Sentence("εἶεν δή, ἦ δ’ ὃς ὁ Σωκράτης"),
    },
    Division {
        stephanus: "96a",
        depth: 0,
        label: "Socrates and the Study of Nature",
        opens: Opening::Sentence("ἄκουε τοίνυν ὡς ἐροῦντος"),
    },
    Division {
        stephanus: "97b",
        depth: 0,
        label: "The Book of Anaxagoras",
        opens: Opening::Sentence("ἀλλ’ ἀκούσας μέν ποτε"),
    },
    Division {
        stephanus: "99d",
        depth: 0,
        label: "Beautiful Things and the Beautiful",
        opens: Opening::Sentence("ἔδοξε τοίνυν μοι"),
    },
    Division {
        stephanus: "102a",
        depth: 0,
        label: "The Tall and the Short",
        opens: Opening::Speech("ὡς μὲν ἐγὼ οἶμαι"),
    },
    Division {
        stephanus: "103c",
        depth: 0,
        label: "What Will Not Admit Its Opposite",
        opens: Opening::Sentence("ἔτι δή μοι καὶ τόδε σκέψαι"),
    },
    Division {
        stephanus: "105b",
        depth: 0,
        label: "The Soul Cannot Admit Death",
        opens: Opening::Sentence("πάλιν δή μοι, ἔφη"),
    },
    Division {
        stephanus: "107c",
        depth: 0,
        label: "The Soul's Journey",
        opens: Opening::Sentence("ἀλλὰ τόδε γ’, ἔφη, ὦ ἄνδρες"),
    },
    Division {
        stephanus: "108d",
        depth: 0,
        label: "We Live in the Hollows of the Earth",
        opens: Opening::Sentence("καὶ ὁ Σιμμίας, πῶς ταῦτα"),
    },
    Division {
        stephanus: "110b",
        depth: 0,
        label: "The True Earth",
        opens: Opening::Sentence("ἀλλὰ μήν, ἔφη ὁ Σιμμίας, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "111c",
        depth: 0,
        label: "The Rivers under the Earth",
        opens: Opening::Sentence("καὶ ὅλην μὲν δὴ τὴν γῆν"),
    },
    Division {
        stephanus: "113d",
        depth: 0,
        label: "The Judgment of the Dead",
        opens: Opening::Sentence("τούτων δὲ οὕτως πεφυκότων"),
    },
    Division {
        stephanus: "114d",
        depth: 0,
        label: "A Risk Worth Taking",
        opens: Opening::Sentence("τὸ μὲν οὖν ταῦτα διισχυρίσασθαι"),
    },
    Division {
        stephanus: "115b",
        depth: 0,
        label: "Crito Asks about the Burial",
        opens: Opening::Sentence("ταῦτα δὴ εἰπόντος αὐτοῦ ὁ Κρίτων"),
    },
    Division {
        stephanus: "116a",
        depth: 0,
        label: "The Last Farewells",
        opens: Opening::Sentence("ταῦτ’ εἰπὼν ἐκεῖνος μὲν ἀνίστατο"),
    },
    Division {
        stephanus: "116e",
        depth: 0,
        label: "The Cup",
        opens: Opening::Sentence("καὶ ὁ Σωκράτης, εἰκότως γε"),
    },
];
