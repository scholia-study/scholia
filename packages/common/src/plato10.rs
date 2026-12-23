//! Canonical data for plato10 — Plato's *Theaetetus* (Θεαίτητος) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato10",
    tei_file: "tlg0059.tlg006.perseus-grc2.xml",
    slug: "theaetetus",
    title_grc: "Θεαίτητος",
    title_en: "Theaetetus",
    original_year: -369,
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

const ABOUT: &str = "Plato's Theaetetus (Θεαίτητος) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Theaetetus, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus I (Oxford, 1905).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "142a",
        depth: 0,
        label: "A Book Read Aloud in Megara",
        opens: Opening::Section,
    },
    Division {
        stephanus: "143d",
        depth: 0,
        label: "What Is Knowledge?",
        opens: Opening::Speech("εἰ μὲν τῶν ἐν Κυρήνῃ"),
    },
    Division {
        stephanus: "148e",
        depth: 0,
        label: "The Midwife's Craft",
        opens: Opening::Speech("ἀλλʼ εὖ ἴσθι, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "151d",
        depth: 0,
        label: "First Answer: Knowledge Is Perception",
        opens: Opening::Speech("ἀλλὰ μέντοι, ὦ Σώκρατες, σοῦ γε"),
    },
    Division {
        stephanus: "155d",
        depth: 0,
        label: "Wonder, and a World in Motion",
        opens: Opening::Speech("Θεόδωρος γάρ, ὦ φίλε"),
    },
    Division {
        stephanus: "157e",
        depth: 0,
        label: "Dreams, Madness, and Illness",
        opens: Opening::Speech("μὴ τοίνυν ἀπολίπωμεν"),
    },
    Division {
        stephanus: "160e",
        depth: 0,
        label: "Examining the Newborn",
        opens: Opening::Speech("τοῦτο μὲν δή, ὡς ἔοικεν"),
    },
    Division {
        stephanus: "163a",
        depth: 0,
        label: "Hearing, Seeing, Remembering",
        opens: Opening::Speech("τῇδε δὴ σκοπῶμεν"),
    },
    Division {
        stephanus: "165e",
        depth: 0,
        label: "Protagoras Defended",
        opens: Opening::Speech("ταῦτά τε δὴ πάντα"),
    },
    Division {
        stephanus: "168c",
        depth: 0,
        label: "Does the Measure Refute Itself?",
        opens: Opening::Speech("εὖ λέγεις, ὦ ἑταῖρε"),
    },
    Division {
        stephanus: "172c",
        depth: 0,
        label: "The Philosopher and the Man of the Courts",
        opens: Opening::Speech("φαινόμεθα. καὶ πολλάκις"),
    },
    Division {
        stephanus: "177c",
        depth: 0,
        label: "Who Judges the Future?",
        opens: Opening::Speech("οὐκοῦν ἐνταῦθά που"),
    },
    Division {
        stephanus: "179c",
        depth: 0,
        label: "The People of the Flux",
        opens: Opening::Speech("πολλαχῇ, ὦ Θεόδωρε"),
    },
    Division {
        stephanus: "184b",
        depth: 0,
        label: "What the Soul Sees by Itself",
        opens: Opening::Speech("ἔτι τοίνυν, ὦ Θεαίτητε"),
    },
    Division {
        stephanus: "187b",
        depth: 0,
        label: "Second Answer: Knowledge Is True Judgment",
        opens: Opening::Speech("δόξαν μὲν πᾶσαν εἰπεῖν"),
    },
    Division {
        stephanus: "191b",
        depth: 0,
        label: "The Block of Wax",
        opens: Opening::Speech("μὴ γὰρ οὕτω τιθῶμεν"),
    },
    Division {
        stephanus: "196c",
        depth: 0,
        label: "The Aviary",
        opens: Opening::Speech("οὐκοῦν ἄλλʼ ὁτιοῦν"),
    },
    Division {
        stephanus: "201c",
        depth: 0,
        label: "Third Answer: True Judgment with an Account",
        opens: Opening::Speech("ὅ γε ἐγώ, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "206c",
        depth: 0,
        label: "What Is an Account?",
        opens: Opening::Speech("ἀλλὰ δὴ τούτου μὲν"),
    },
];
