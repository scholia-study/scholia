//! Canonical data for plato24 — Plato's *Critias* (Κριτίας) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato24",
    tei_file: "tlg0059.tlg032.perseus-grc2.xml",
    slug: "critias",
    title_grc: "Κριτίας",
    title_en: "Critias",
    original_year: -355,
    volume: "IV",
    volume_year: "1905",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus IV (Oxford: Clarendon Press, 1905). The \
words and the Stephanus pagination are Burnet's; the transcription was taken from the \
Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and apparatus \
of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Critias (Κριτίας) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Critias, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus IV (Oxford, 1905).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "106a",
        depth: 0,
        label: "Critias Asks for Patience",
        opens: Opening::Section,
    },
    Division {
        stephanus: "108e",
        depth: 0,
        label: "Athens in the Distant Past",
        opens: Opening::Sentence("πάντων δὴ πρῶτον"),
    },
    Division {
        stephanus: "113b",
        depth: 0,
        label: "Poseidon's Island",
        opens: Opening::Sentence("καθάπερ ἐν τοῖς πρόσθεν"),
    },
    Division {
        stephanus: "115c",
        depth: 0,
        label: "The Canals and the Palace",
        opens: Opening::Sentence("τοὺς τῆς θαλάττης τροχούς"),
    },
    Division {
        stephanus: "117e",
        depth: 0,
        label: "The Plain, the Army, and the Kings' Laws",
        opens: Opening::Sentence("τὸ μὲν οὖν ἄστυ"),
    },
    Division {
        stephanus: "120d",
        depth: 0,
        label: "The Decline of Atlantis",
        opens: Opening::Sentence("ταύτην δὴ τοσαύτην"),
    },
];
