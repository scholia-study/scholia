//! Canonical data for plato5 — Plato's *Meno* (Μένων) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato5",
    tei_file: "tlg0059.tlg024.perseus-grc2.xml",
    slug: "meno",
    title_grc: "Μένων",
    title_en: "Meno",
    original_year: -385,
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

const ABOUT: &str = "Plato's Meno (Μένων) in the Greek text constituted by John Burnet for the Oxford Classical \
Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] what he \
judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a time. The \
divisions, and their English titles, are Scholia's. Burnet prints no such divisions and none \
are transmitted with the text; they are offered as an aid to navigation, not as part of the \
work.\n\nBurnet's text is in the public domain. Only the divisions and their titles are \
licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital Library, Tufts \
University.\n\nThe digital edition on Scholia is a community-driven project; corrections are \
welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Meno, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus III (Oxford, 1903).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "70a",
        depth: 0,
        label: "Can Virtue Be Taught?",
        opens: Opening::Section,
    },
    Division {
        stephanus: "71e",
        depth: 0,
        label: "A Swarm of Virtues",
        opens: Opening::Section,
    },
    Division {
        stephanus: "73c",
        depth: 0,
        label: "Virtue as the Power to Rule",
        opens: Opening::Speech("ἐπειδὴ τοίνυν ἡ αὐτὴ ἀρετὴ"),
    },
    Division {
        stephanus: "75b",
        depth: 0,
        label: "Shape and Colour: How to Define",
        opens: Opening::Section,
    },
    Division {
        stephanus: "77b",
        depth: 0,
        label: "Desiring Fine Things and Being Able to Get Them",
        opens: Opening::Section,
    },
    Division {
        stephanus: "79e",
        depth: 0,
        label: "The Stingray and Meno's Paradox",
        opens: Opening::Speech("ὦ Σώκρατες, ἤκουον μὲν ἔγωγε"),
    },
    Division {
        stephanus: "81a",
        depth: 0,
        label: "Learning as Recollection",
        opens: Opening::Section,
    },
    Division {
        stephanus: "82b",
        depth: 0,
        label: "The Slave and the Square",
        opens: Opening::Section,
    },
    Division {
        stephanus: "85b",
        depth: 0,
        label: "Whose Opinions Were They?",
        opens: Opening::Speech("τί σοι δοκεῖ, ὦ Μένων"),
    },
    Division {
        stephanus: "86c",
        depth: 0,
        label: "Virtue Examined on a Hypothesis",
        opens: Opening::Section,
    },
    Division {
        stephanus: "89c",
        depth: 0,
        label: "If It Can Be Taught, Where Are the Teachers?",
        opens: Opening::Speech("ἴσως νὴ Δία"),
    },
    Division {
        stephanus: "93a",
        depth: 0,
        label: "Good Fathers, Ordinary Sons",
        opens: Opening::Speech("ἔμοιγε, ὦ Ἄνυτε"),
    },
    Division {
        stephanus: "95a",
        depth: 0,
        label: "No Teachers, No Pupils",
        opens: Opening::Section,
    },
    Division {
        stephanus: "96d",
        depth: 0,
        label: "True Opinion and the Road to Larisa",
        opens: Opening::Section,
    },
    Division {
        stephanus: "99b",
        depth: 0,
        label: "Virtue by Divine Dispensation",
        opens: Opening::Section,
    },
];
