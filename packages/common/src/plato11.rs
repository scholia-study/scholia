//! Canonical data for plato11 — Plato's *Sophist* (Σοφιστής) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato11",
    tei_file: "tlg0059.tlg007.perseus-grc2.xml",
    slug: "sophist",
    title_grc: "Σοφιστής",
    title_en: "Sophist",
    original_year: -360,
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

const ABOUT: &str = "Plato's Sophist (Σοφιστής) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Sophist, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus I (Oxford, 1905).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "216a",
        depth: 0,
        label: "A Visitor from Elea",
        opens: Opening::Section,
    },
    Division {
        stephanus: "219a",
        depth: 0,
        label: "A Practice Hunt: The Angler",
        opens: Opening::Speech("φέρε δή, τῇδε ἀρχώμεθα"),
    },
    Division {
        stephanus: "221c",
        depth: 0,
        label: "The Hunter of Rich Young Men",
        opens: Opening::Speech("φέρε δή, κατὰ τοῦτο"),
    },
    Division {
        stephanus: "223c",
        depth: 0,
        label: "The Merchant of Learning",
        opens: Opening::Speech("ἔτι δὲ καὶ τῇδε"),
    },
    Division {
        stephanus: "226a",
        depth: 0,
        label: "The Cleansing of the Soul",
        opens: Opening::Speech("ὁρᾷς οὖν ὡς ἀληθῆ"),
    },
    Division {
        stephanus: "232b",
        depth: 0,
        label: "The Maker of Appearances",
        opens: Opening::Speech("μὴ τοίνυν ἡμεῖς"),
    },
    Division {
        stephanus: "236d",
        depth: 0,
        label: "Can We Speak of What Is Not?",
        opens: Opening::Speech("ὄντως, ὦ μακάριε"),
    },
    Division {
        stephanus: "241d",
        depth: 0,
        label: "A Blow Against Father Parmenides",
        opens: Opening::Speech("τόδε τοίνυν ἔτι"),
    },
    Division {
        stephanus: "245e",
        depth: 0,
        label: "The Battle of the Gods and the Giants",
        opens: Opening::Speech("τοὺς μὲν τοίνυν διακριβολογουμένους"),
    },
    Division {
        stephanus: "251a",
        depth: 0,
        label: "How Can Kinds Mix?",
        opens: Opening::Speech("λέγωμεν δὴ καθʼ ὅντινά"),
    },
    Division {
        stephanus: "254b",
        depth: 0,
        label: "The Greatest Kinds",
        opens: Opening::Speech("ὅτʼ οὖν δὴ τὰ μὲν"),
    },
    Division {
        stephanus: "257b",
        depth: 0,
        label: "What Is Not Is What Is Different",
        opens: Opening::Speech("ὁπόταν τὸ μὴ ὂν λέγωμεν"),
    },
    Division {
        stephanus: "259d",
        depth: 0,
        label: "False Speech and False Judgment",
        opens: Opening::Speech("καὶ γάρ, ὠγαθέ"),
    },
    Division {
        stephanus: "264b",
        depth: 0,
        label: "The Sophist Caught",
        opens: Opening::Speech("μὴ τοίνυν μηδʼ εἰς τὰ λοιπὰ"),
    },
];
