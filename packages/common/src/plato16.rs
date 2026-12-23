//! Canonical data for plato16 — Plato's *Hipparchus* (Ἵππαρχος) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato16",
    tei_file: "tlg0059.tlg015.perseus-grc2.xml",
    slug: "hipparchus",
    title_grc: "Ἵππαρχος",
    title_en: "Hipparchus",
    original_year: -350,
    volume: "II",
    volume_year: "1910",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus II (Oxford: Clarendon Press, 1910). The \
words and the Stephanus pagination are Burnet's; the transcription was taken from the \
Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and apparatus \
of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Hipparchus (Ἵππαρχος) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1910. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work. Plato's authorship is widely doubted.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Hipparchus, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus II (Oxford, 1910). Plato's authorship is widely doubted.\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "225a",
        depth: 0,
        label: "Profiting from What Is Worthless?",
        opens: Opening::Section,
    },
    Division {
        stephanus: "226d",
        depth: 0,
        label: "Everyone Loves Gain",
        opens: Opening::Speech("ἀλλʼ ἐγώ, ὦ Σώκρατες, βούλομαι"),
    },
    Division {
        stephanus: "228b",
        depth: 0,
        label: "Hipparchus and the Herms",
        opens: Opening::Speech("πολίτῃ μὲν ἐμῷ"),
    },
    Division {
        stephanus: "229e",
        depth: 0,
        label: "Good Gain and Bad Gain",
        opens: Opening::Speech("ἀλλὰ μὴν καὶ ὥσπερ πεττεύων"),
    },
    Division {
        stephanus: "231c",
        depth: 0,
        label: "Gain and Worth",
        opens: Opening::Speech("ὁρᾷς οὖν ὡς πάλιν"),
    },
];
