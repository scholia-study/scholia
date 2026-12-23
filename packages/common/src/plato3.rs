//! Canonical data for plato3 — Plato's *Euthyphro* (Εὐθύφρων) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato3",
    tei_file: "tlg0059.tlg001.perseus-grc1.xml",
    slug: "euthyphro",
    title_grc: "Εὐθύφρων",
    title_en: "Euthyphro",
    original_year: -395,
    volume: "I",
    volume_year: "1905",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus I \
(Oxford: Clarendon Press, 1905). The words and the Stephanus pagination are Burnet's; \
the transcription was taken from the Perseus Digital Library's canonical-greekLit corpus, \
and the markup, divisions and apparatus of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Euthyphro (Εὐθύφρων) in the Greek text constituted by John Burnet \
for the Oxford Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he \
supplied, [ ] what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a time. The \
divisions, and their English titles, are Scholia's. Burnet prints no such divisions and none are \
transmitted with the text; they are offered as an aid to navigation, not as part of the work. \
The footnote identifying the poet Plato quotes is likewise Scholia's.\n\nBurnet's text is in \
the public domain. Only the divisions, their titles and the footnote are licensed CC BY-NC-ND \
4.0. Transcription credit to the Perseus Digital Library, Tufts University.\n\nThe digital \
edition on Scholia is a community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Euthyphro, prepared from the \
Greek text of Burnet's Platonis Opera, Tomus I (Oxford, 1905).\n\nThe divisions and their \
titles are Scholia's, as is the footnote identifying the poet Plato quotes.\n\nThis \
translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community project published by \
Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "2a",
        depth: 0,
        label: "Two Prosecutions at the King's Porch",
        opens: Opening::Section,
    },
    Division {
        stephanus: "3e",
        depth: 0,
        label: "A Son Prosecutes His Father",
        opens: Opening::Section,
    },
    Division {
        stephanus: "5c",
        depth: 0,
        label: "First Answer: Prosecuting the Wrongdoer",
        opens: Opening::Section,
    },
    Division {
        stephanus: "6e",
        depth: 0,
        label: "Second Answer: What Is Dear to the Gods",
        opens: Opening::Speech("ταύτην τοίνυν με αὐτὴν δίδαξον"),
    },
    Division {
        stephanus: "9c",
        depth: 0,
        label: "Third Answer: What All the Gods Love",
        opens: Opening::Section,
    },
    Division {
        stephanus: "11b",
        depth: 0,
        label: "Daedalus' Statues, and Piety as a Part of Justice",
        opens: Opening::Section,
    },
    Division {
        stephanus: "12e",
        depth: 0,
        label: "Piety as Tending the Gods",
        opens: Opening::Section,
    },
    Division {
        stephanus: "14b",
        depth: 0,
        label: "Piety as Trade with the Gods, and Back to the Start",
        opens: Opening::Section,
    },
];
