//! Canonical data for plato7 — Plato's *Laches* (Λάχης) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato7",
    tei_file: "tlg0059.tlg019.perseus-grc2.xml",
    slug: "laches",
    title_grc: "Λάχης",
    title_en: "Laches",
    original_year: -390,
    volume: "III",
    volume_year: "1903",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus III (Oxford: Clarendon Press, 1903). The \
words and the Stephanus pagination are Burnet's; the transcription was taken from the \
Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and apparatus \
of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Laches (Λάχης) in the Greek text constituted by John Burnet for the Oxford Classical \
Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] what he \
judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a time. The \
divisions, and their English titles, are Scholia's. Burnet prints no such divisions and none \
are transmitted with the text; they are offered as an aid to navigation, not as part of the \
work.\n\nBurnet's text is in the public domain. Only the divisions and their titles are \
licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital Library, Tufts \
University.\n\nThe digital edition on Scholia is a community-driven project; corrections are \
welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Laches, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus III (Oxford, 1903).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "178a",
        depth: 0,
        label: "Two Fathers Ask for Advice",
        opens: Opening::Section,
    },
    Division {
        stephanus: "180b",
        depth: 0,
        label: "Socrates Is Brought In",
        opens: Opening::Speech("ἀληθῆ γὰρ οἴει"),
    },
    Division {
        stephanus: "181d",
        depth: 0,
        label: "Fighting in Armour: Nicias For, Laches Against",
        opens: Opening::Speech("ἀλλὰ καὶ τούτων πέρι"),
    },
    Division {
        stephanus: "184c",
        depth: 0,
        label: "Not a Vote but an Expert",
        opens: Opening::Speech("ἀλλὰ δέομαι ἔγωγε"),
    },
    Division {
        stephanus: "187b",
        depth: 0,
        label: "Being Examined by Socrates",
        opens: Opening::Speech("καλῶς μὲν ἔμοιγε δοκεῖ"),
    },
    Division {
        stephanus: "189d",
        depth: 0,
        label: "From Virtue to Courage",
        opens: Opening::Speech("πειστέον, ὦ Νικία"),
    },
    Division {
        stephanus: "190e",
        depth: 0,
        label: "First Answer: Holding the Line",
        opens: Opening::Speech("οὐ μὰ τὸν Δία"),
    },
    Division {
        stephanus: "192b",
        depth: 0,
        label: "Second Answer: Endurance of the Soul",
        opens: Opening::Speech("δοκεῖ τοίνυν μοι καρτερία"),
    },
    Division {
        stephanus: "194b",
        depth: 0,
        label: "Third Answer: Knowing What Is to Be Feared",
        opens: Opening::Speech("βούλει οὖν καὶ Νικίαν"),
    },
    Division {
        stephanus: "197e",
        depth: 0,
        label: "All of Virtue, Not a Part of It",
        opens: Opening::Section,
    },
    Division {
        stephanus: "199e",
        depth: 0,
        label: "Back to School Together",
        opens: Opening::Speech("καὶ μὴν ἔγωγε, ὦ φίλε Νικία"),
    },
];
