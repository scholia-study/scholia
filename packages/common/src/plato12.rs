//! Canonical data for plato12 — Plato's *Statesman* (Πολιτικός) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato12",
    tei_file: "tlg0059.tlg008.perseus-grc2.xml",
    slug: "statesman",
    title_grc: "Πολιτικός",
    title_en: "Statesman",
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

const ABOUT: &str = "Plato's Statesman (Πολιτικός) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Statesman, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus I (Oxford, 1905).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "257a",
        depth: 0,
        label: "A Second Hunt",
        opens: Opening::Section,
    },
    Division {
        stephanus: "258b",
        depth: 0,
        label: "Knowledge That Commands",
        opens: Opening::Speech("τὰς ἐπιστήμας ἄρα"),
    },
    Division {
        stephanus: "262a",
        depth: 0,
        label: "Dividing at the Natural Joints",
        opens: Opening::Speech("παντάπασί γε προθυμότατα"),
    },
    Division {
        stephanus: "264b",
        depth: 0,
        label: "The Herdsman of the Two-Footed",
        opens: Opening::Speech("ταῦτʼ ἔστω. πάλιν"),
    },
    Division {
        stephanus: "267c",
        depth: 0,
        label: "The Statesman's Many Rivals",
        opens: Opening::Speech("ἆρά γʼ, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "268d",
        depth: 0,
        label: "When the World Ran Backwards",
        opens: Opening::Speech("πάλιν τοίνυν ἐξ ἄλλης"),
    },
    Division {
        stephanus: "274e",
        depth: 0,
        label: "Where the Definition Went Wrong",
        opens: Opening::Speech("τῇ μὲν βραχύτερον"),
    },
    Division {
        stephanus: "277d",
        depth: 0,
        label: "Examples, and Learning Our Letters",
        opens: Opening::Speech("χαλεπόν, ὦ δαιμόνιε"),
    },
    Division {
        stephanus: "279b",
        depth: 0,
        label: "The Weaver",
        opens: Opening::Speech("τί δῆτα οὐ, καθάπερ"),
    },
    Division {
        stephanus: "283b",
        depth: 0,
        label: "Too Long and Too Short",
        opens: Opening::Speech("εἶεν· τί δή ποτε"),
    },
    Division {
        stephanus: "287b",
        depth: 0,
        label: "Those Who Serve the City",
        opens: Opening::Speech("οὐκοῦν ἀπό γε τῶν πολλῶν"),
    },
    Division {
        stephanus: "291d",
        depth: 0,
        label: "One, Few, or Many Rulers",
        opens: Opening::Speech("ἆρʼ οὐ μοναρχία"),
    },
    Division {
        stephanus: "294a",
        depth: 0,
        label: "Should the Wise Ruler Be Bound by Law?",
        opens: Opening::Speech("τρόπον τινὰ μέντοι"),
    },
    Division {
        stephanus: "297d",
        depth: 0,
        label: "Second Best: Keeping to the Laws",
        opens: Opening::Speech("τοιόνδε τι δεῖ γε"),
    },
    Division {
        stephanus: "303d",
        depth: 0,
        label: "General, Judge, and Orator",
        opens: Opening::Speech("τούτου δέ γʼ ἕτερον"),
    },
    Division {
        stephanus: "305e",
        depth: 0,
        label: "The Royal Weaving",
        opens: Opening::Speech("οὐκοῦν δὴ καὶ κατὰ"),
    },
];
