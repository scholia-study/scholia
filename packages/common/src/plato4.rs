//! Canonical data for plato4 — Plato's *Crito* (Κρίτων) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato4",
    tei_file: "tlg0059.tlg003.perseus-grc2.xml",
    slug: "crito",
    title_grc: "Κρίτων",
    title_en: "Crito",
    original_year: -395,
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

const ABOUT: &str = "Plato's Crito (Κρίτων) in the Greek text constituted by John Burnet for the Oxford Classical \
Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] what he \
judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a time. The \
divisions, and their English titles, are Scholia's. Burnet prints no such divisions and none \
are transmitted with the text; they are offered as an aid to navigation, not as part of the \
work.\n\nBurnet's text is in the public domain. Only the divisions and their titles are \
licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital Library, Tufts \
University.\n\nThe digital edition on Scholia is a community-driven project; corrections are \
welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Crito, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus I (Oxford, 1905).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "43a",
        depth: 0,
        label: "Before Dawn in the Prison",
        opens: Opening::Section,
    },
    Division {
        stephanus: "44b",
        depth: 0,
        label: "Crito's Plea to Escape",
        opens: Opening::Speech("λίαν γε, ὡς ἔοικεν"),
    },
    Division {
        stephanus: "46b",
        depth: 0,
        label: "Whose Opinion Should Count?",
        opens: Opening::Section,
    },
    Division {
        stephanus: "48b",
        depth: 0,
        label: "Never Do Wrong, Even in Return",
        opens: Opening::Speech("ἀλλ’, ὦ θαυμάσιε, οὗτός τε ὁ λόγος"),
    },
    Division {
        stephanus: "50a",
        depth: 0,
        label: "The Laws Speak: City and Parent",
        opens: Opening::Speech("ἀλλ’ ὧδε σκόπει"),
    },
    Division {
        stephanus: "51c",
        depth: 0,
        label: "The Laws Speak: An Agreement Freely Made",
        opens: Opening::Speech("σκόπει τοίνυν, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "52d",
        depth: 0,
        label: "The Laws Speak: What Escape Would Bring",
        opens: Opening::Speech("ἄλλο τι οὖν, ἂν φαῖεν"),
    },
];
