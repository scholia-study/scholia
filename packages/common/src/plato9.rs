//! Canonical data for plato9 — Plato's *Cratylus* (Κρατύλος) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato9",
    tei_file: "tlg0059.tlg005.perseus-grc2.xml",
    slug: "cratylus",
    title_grc: "Κρατύλος",
    title_en: "Cratylus",
    original_year: -385,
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

const ABOUT: &str = "Plato's Cratylus (Κρατύλος) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Cratylus, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus I (Oxford, 1905).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "383a",
        depth: 0,
        label: "Are Names True by Nature?",
        opens: Opening::Section,
    },
    Division {
        stephanus: "384c",
        depth: 0,
        label: "Names by Agreement",
        opens: Opening::Speech("καὶ μὴν ἔγωγε, ὦ Σώκρατες, πολλάκις"),
    },
    Division {
        stephanus: "385e",
        depth: 0,
        label: "Things Have a Being of Their Own",
        opens: Opening::Speech("φέρε δὴ ἴδωμεν, ὦ Ἑρμόγενες"),
    },
    Division {
        stephanus: "387d",
        depth: 0,
        label: "A Name Is a Tool",
        opens: Opening::Speech("οὐκοῦν καὶ ὀνομαστέον"),
    },
    Division {
        stephanus: "391b",
        depth: 0,
        label: "Homer and the Names of Heroes",
        opens: Opening::Speech("ὀρθοτάτη μὲν τῆς σκέψεως"),
    },
    Division {
        stephanus: "397a",
        depth: 0,
        label: "Gods, Spirits, Heroes, and Human Beings",
        opens: Opening::Speech("ἀλλὰ χρὴ οὕτω ποιεῖν"),
    },
    Division {
        stephanus: "400d",
        depth: 0,
        label: "The Names of the Gods",
        opens: Opening::Speech("ταῦτα μέν μοι δοκεῖ ἱκανῶς"),
    },
    Division {
        stephanus: "408d",
        depth: 0,
        label: "Sun, Moon, Fire, and Air",
        opens: Opening::Speech("τῶν γε τοιούτων, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "411a",
        depth: 0,
        label: "Wisdom and the Virtues",
        opens: Opening::Speech("ἐγείρεις μέν, ὦ ἑταῖρε"),
    },
    Division {
        stephanus: "416a",
        depth: 0,
        label: "The Fine, the Useful, and the Harmful",
        opens: Opening::Speech("τὸ μὲν τοίνυν αἰσχρὸν"),
    },
    Division {
        stephanus: "419b",
        depth: 0,
        label: "Pleasure, Pain, Desire, and Truth",
        opens: Opening::Speech("οὐ πάνυ χαλεπά"),
    },
    Division {
        stephanus: "422a",
        depth: 0,
        label: "The First Names",
        opens: Opening::Speech("πότε οὖν ἀπειπὼν"),
    },
    Division {
        stephanus: "426b",
        depth: 0,
        label: "What the Letters Imitate",
        opens: Opening::Speech("ἃ μὲν τοίνυν ἐγὼ"),
    },
    Division {
        stephanus: "427d",
        depth: 0,
        label: "Cratylus Joins In: Can Anyone Speak Falsely?",
        opens: Opening::Speech("καὶ μήν, ὦ Σώκρατες, πολλά γέ"),
    },
    Division {
        stephanus: "430b",
        depth: 0,
        label: "Names and Pictures",
        opens: Opening::Speech("φέρε δή—ἴσως"),
    },
    Division {
        stephanus: "433d",
        depth: 0,
        label: "Likeness and Custom",
        opens: Opening::Speech("ἀλλὰ τὰ πρῶτα"),
    },
    Division {
        stephanus: "435d",
        depth: 0,
        label: "Can We Learn About Things from Their Names?",
        opens: Opening::Speech("ἴσως γάρ, ὦ Κρατύλε"),
    },
    Division {
        stephanus: "439b",
        depth: 0,
        label: "Is Everything in Flux?",
        opens: Opening::Speech("ἔτι τοίνυν τόδε σκεψώμεθα"),
    },
];
