//! Canonical data for plato22 — Plato's *Minos* (Μίνως) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato22",
    tei_file: "tlg0059.tlg033.perseus-grc2.xml",
    slug: "minos",
    title_grc: "Μίνως",
    title_en: "Minos",
    original_year: -350,
    volume: "V",
    volume_year: "1915",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus V (Oxford: Clarendon Press, 1915). The \
words and the Stephanus pagination are Burnet's; the transcription was taken from the \
Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and apparatus \
of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Minos (Μίνως) in the Greek text constituted by John Burnet for the Oxford Classical \
Texts, 1915. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] what he \
judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a time. The \
divisions, and their English titles, are Scholia's. Burnet prints no such divisions and none \
are transmitted with the text; they are offered as an aid to navigation, not as part of the \
work. Plato's authorship is widely doubted.\n\nBurnet's text is in the public domain. Only \
the divisions and their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the \
Perseus Digital Library, Tufts University.\n\nThe digital edition on Scholia is a \
community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Minos, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus V (Oxford, 1915). Plato's authorship is widely doubted.\n\nThe \
divisions and their titles are Scholia's.\n\nThis translation is Scholia's own work, \
licensed CC BY-NC-ND 4.0. A community project published by Scholia Sodalitas; corrections \
are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "313a",
        depth: 0,
        label: "What Is Law?",
        opens: Opening::Section,
    },
    Division {
        stephanus: "315a",
        depth: 0,
        label: "Why Do Laws Differ?",
        opens: Opening::Speech("πῶς οὖν, ὦ Σώκρατες, εἰ ὁ νόμος"),
    },
    Division {
        stephanus: "316a",
        depth: 0,
        label: "What the Experts Agree On",
        opens: Opening::Speech("πότερον δὲ τὰ πλεῖον"),
    },
    Division {
        stephanus: "318b",
        depth: 0,
        label: "Minos, the Best of Lawgivers",
        opens: Opening::Speech("καλῶς τοίνυν λέγεις"),
    },
    Division {
        stephanus: "320d",
        depth: 0,
        label: "Why Minos Has a Bad Name",
        opens: Opening::Speech("διὰ τί οὖν ποτε"),
    },
];
