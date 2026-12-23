//! Canonical data for plato13 — Plato's *Philebus* (Φίληβος) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato13",
    tei_file: "tlg0059.tlg010.perseus-grc2.xml",
    slug: "philebus",
    title_grc: "Φίληβος",
    title_en: "Philebus",
    original_year: -355,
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

const ABOUT: &str = "Plato's Philebus (Φίληβος) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1910. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Philebus, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus II (Oxford, 1910).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "11a",
        depth: 0,
        label: "Pleasure or Thought?",
        opens: Opening::Section,
    },
    Division {
        stephanus: "12c",
        depth: 0,
        label: "Pleasures Unlike One Another",
        opens: Opening::Speech("τὸ δʼ ἐμὸν δέος"),
    },
    Division {
        stephanus: "14c",
        depth: 0,
        label: "The One and the Many",
        opens: Opening::Speech("τοῦτον τοίνυν τὸν λόγον"),
    },
    Division {
        stephanus: "16c",
        depth: 0,
        label: "A Gift from the Gods",
        opens: Opening::Speech("θεῶν μὲν εἰς ἀνθρώπους"),
    },
    Division {
        stephanus: "20b",
        depth: 0,
        label: "Neither Life Is Enough Alone",
        opens: Opening::Speech("λόγων ποτέ τινων"),
    },
    Division {
        stephanus: "23c",
        depth: 0,
        label: "The Unlimited, the Limit, and Their Mixture",
        opens: Opening::Speech("πάντα τὰ νῦν ὄντα"),
    },
    Division {
        stephanus: "27c",
        depth: 0,
        label: "Where Mind Belongs",
        opens: Opening::Speech("φέρε δή, τὸ μετὰ τοῦθʼ"),
    },
    Division {
        stephanus: "31b",
        depth: 0,
        label: "How Pleasure and Pain Come About",
        opens: Opening::Speech("δεῖ δὴ τὸ μετὰ τοῦτο"),
    },
    Division {
        stephanus: "33c",
        depth: 0,
        label: "Memory and Desire",
        opens: Opening::Speech("καὶ μὴν τό γε ἕτερον"),
    },
    Division {
        stephanus: "36c",
        depth: 0,
        label: "Can a Pleasure Be False?",
        opens: Opening::Speech("ταύτῃ δὴ τῇ σκέψει"),
    },
    Division {
        stephanus: "38b",
        depth: 0,
        label: "The Scribe and the Painter in the Soul",
        opens: Opening::Speech("τῆς δὴ διαφορᾶς"),
    },
    Division {
        stephanus: "41a",
        depth: 0,
        label: "Pleasures Seen from a Distance",
        opens: Opening::Speech("τὰς μὲν τοίνυν πονηρὰς"),
    },
    Division {
        stephanus: "42c",
        depth: 0,
        label: "Is Freedom from Pain a Pleasure?",
        opens: Opening::Speech("τούτων τοίνυν ἑξῆς"),
    },
    Division {
        stephanus: "44b",
        depth: 0,
        label: "The Most Intense Pleasures",
        opens: Opening::Speech("ὄντως γὰρ τοὺς πολεμίους"),
    },
    Division {
        stephanus: "48a",
        depth: 0,
        label: "Laughter and Envy",
        opens: Opening::Speech("καὶ μὴν καὶ τάς γε τραγικὰς"),
    },
    Division {
        stephanus: "50e",
        depth: 0,
        label: "Pure Pleasures",
        opens: Opening::Speech("κατὰ φύσιν τοίνυν"),
    },
    Division {
        stephanus: "53c",
        depth: 0,
        label: "Pleasure as a Coming to Be",
        opens: Opening::Speech("τί δὲ τὸ τοιόνδε"),
    },
    Division {
        stephanus: "55c",
        depth: 0,
        label: "The Purest Knowledge",
        opens: Opening::Speech("μὴ τοίνυν ἡδονῆς"),
    },
    Division {
        stephanus: "59e",
        depth: 0,
        label: "Mixing the Good Life",
        opens: Opening::Speech("τὸ δὴ μετὰ ταῦτα"),
    },
    Division {
        stephanus: "64c",
        depth: 0,
        label: "Measure, Beauty, and Truth",
        opens: Opening::Speech("ἆρʼ οὖν ἐπὶ μὲν τοῖς"),
    },
    Division {
        stephanus: "66a",
        depth: 0,
        label: "The Final Ranking",
        opens: Opening::Speech("πάντῃ δὴ φήσεις"),
    },
];
