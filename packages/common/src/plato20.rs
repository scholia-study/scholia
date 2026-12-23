//! Canonical data for plato20 — Plato's *Menexenus* (Μενέξενος) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato20",
    tei_file: "tlg0059.tlg028.perseus-grc2.xml",
    slug: "menexenus",
    title_grc: "Μενέξενος",
    title_en: "Menexenus",
    original_year: -386,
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

const ABOUT: &str = "Plato's Menexenus (Μενέξενος) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Menexenus, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus III (Oxford, 1903).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "234a",
        depth: 0,
        label: "How the Orators Bewitch Us",
        opens: Opening::Section,
    },
    Division {
        stephanus: "236d",
        depth: 0,
        label: "Aspasia's Speech: The Land and Its Government",
        opens: Opening::Sentence("ἔργῳ μὲν ἡμῖν"),
    },
    Division {
        stephanus: "239a",
        depth: 0,
        label: "Athens Against Persia",
        opens: Opening::Sentence("ὅθεν δὴ ἐν πάσῃ"),
    },
    Division {
        stephanus: "241e",
        depth: 0,
        label: "Greeks Against Greeks",
        opens: Opening::Sentence("καὶ οὗτος μὲν δὴ"),
    },
    Division {
        stephanus: "246d",
        depth: 0,
        label: "The Fathers Speak to Their Sons and Parents",
        opens: Opening::Sentence("ὦ παῖδες, ὅτι"),
    },
];
