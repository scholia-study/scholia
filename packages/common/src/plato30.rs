//! Canonical data for plato30 — Plato's *Timaeus* (Τίμαιος) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato30",
    tei_file: "tlg0059.tlg031.perseus-grc2.xml",
    slug: "timaeus",
    title_grc: "Τίμαιος",
    title_en: "Timaeus",
    original_year: -358,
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

const ABOUT: &str = "Plato's Timaeus (Τίμαιος) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Timaeus, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus IV (Oxford, 1905).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "17a",
        depth: 0,
        label: "Before the Speech",
        opens: Opening::Section,
    },
    Division {
        stephanus: "17a",
        depth: 1,
        label: "Yesterday's City",
        opens: Opening::Section,
    },
    Division {
        stephanus: "20d",
        depth: 1,
        label: "The Story Solon Brought from Egypt",
        opens: Opening::Speech("ἄκουε δή, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "25d",
        depth: 1,
        label: "The Plan for the Day",
        opens: Opening::Sentence("τὰ μὲν δὴ ῥηθέντα"),
    },
    Division {
        stephanus: "27c",
        depth: 0,
        label: "The Works of Reason",
        opens: Opening::Section,
    },
    Division {
        stephanus: "27c",
        depth: 1,
        label: "A Likely Account",
        opens: Opening::Section,
    },
    Division {
        stephanus: "29d",
        depth: 1,
        label: "Why the World Was Made",
        opens: Opening::Speech("λέγωμεν δὴ"),
    },
    Division {
        stephanus: "31b",
        depth: 1,
        label: "The Body of the World",
        opens: Opening::Sentence("σωματοειδὲς δὲ δὴ"),
    },
    Division {
        stephanus: "34b",
        depth: 1,
        label: "The Soul of the World",
        opens: Opening::Sentence("τὴν δὲ δὴ ψυχὴν"),
    },
    Division {
        stephanus: "37c",
        depth: 1,
        label: "Time and the Planets",
        opens: Opening::Sentence("ὡς δὲ κινηθὲν αὐτὸ"),
    },
    Division {
        stephanus: "39e",
        depth: 1,
        label: "The Stars and the Earth",
        opens: Opening::Sentence("καὶ τὰ μὲν ἄλλα ἤδη"),
    },
    Division {
        stephanus: "40d",
        depth: 1,
        label: "The Making of Mortals",
        opens: Opening::Sentence("περὶ δὲ τῶν ἄλλων δαιμόνων"),
    },
    Division {
        stephanus: "44d",
        depth: 1,
        label: "Head, Limbs, and Eyes",
        opens: Opening::Sentence("τὰς μὲν δὴ θείας"),
    },
    Division {
        stephanus: "47e",
        depth: 0,
        label: "The Works of Necessity",
        opens: Opening::Sentence("τὰ μὲν οὖν παρεληλυθότα"),
    },
    Division {
        stephanus: "47e",
        depth: 1,
        label: "A Second Beginning",
        opens: Opening::Sentence("τὰ μὲν οὖν παρεληλυθότα"),
    },
    Division {
        stephanus: "48e",
        depth: 1,
        label: "That in Which Things Come to Be",
        opens: Opening::Sentence("ἡ δ’ οὖν αὖθις ἀρχὴ"),
    },
    Division {
        stephanus: "52d",
        depth: 1,
        label: "Before the World Was Ordered",
        opens: Opening::Sentence("οὗτος μὲν οὖν δὴ"),
    },
    Division {
        stephanus: "53c",
        depth: 1,
        label: "Triangles and Solids",
        opens: Opening::Sentence("πρῶτον μὲν δὴ πῦρ"),
    },
    Division {
        stephanus: "56c",
        depth: 1,
        label: "How the Elements Change",
        opens: Opening::Sentence("ἐκ δὴ πάντων"),
    },
    Division {
        stephanus: "58c",
        depth: 1,
        label: "Kinds of Fire, Water, and Earth",
        opens: Opening::Sentence("μετὰ δὴ ταῦτα"),
    },
    Division {
        stephanus: "61c",
        depth: 1,
        label: "What Touch Feels",
        opens: Opening::Sentence("καὶ τὰ μὲν δὴ σχήμασι"),
    },
    Division {
        stephanus: "64a",
        depth: 1,
        label: "Pleasure and Pain",
        opens: Opening::Sentence("μέγιστον δὲ καὶ λοιπὸν"),
    },
    Division {
        stephanus: "65b",
        depth: 1,
        label: "Taste, Smell, and Sound",
        opens: Opening::Sentence("καὶ τὰ μὲν δὴ κοινὰ"),
    },
    Division {
        stephanus: "67c",
        depth: 1,
        label: "Colours",
        opens: Opening::Sentence("τέταρτον δὴ λοιπὸν"),
    },
    Division {
        stephanus: "69a",
        depth: 0,
        label: "Reason and Necessity Together",
        opens: Opening::Sentence("ὅτ’ οὖν δὴ τὰ νῦν"),
    },
    Division {
        stephanus: "69a",
        depth: 1,
        label: "The Mortal Soul",
        opens: Opening::Sentence("ὅτ’ οὖν δὴ τὰ νῦν"),
    },
    Division {
        stephanus: "70d",
        depth: 1,
        label: "Belly, Liver, and Spleen",
        opens: Opening::Sentence("τὸ δὲ δὴ σίτων"),
    },
    Division {
        stephanus: "72d",
        depth: 1,
        label: "Marrow, Bone, and Flesh",
        opens: Opening::Sentence("τὰ μὲν οὖν περὶ ψυχῆς"),
    },
    Division {
        stephanus: "76e",
        depth: 1,
        label: "Plants and Veins",
        opens: Opening::Sentence("ἐπειδὴ δὲ πάντ’ ἦν"),
    },
    Division {
        stephanus: "79a",
        depth: 1,
        label: "Breathing",
        opens: Opening::Sentence("πάλιν δὲ τὸ τῆς ἀναπνοῆς"),
    },
    Division {
        stephanus: "80d",
        depth: 1,
        label: "Blood, Growth, and Old Age",
        opens: Opening::Sentence("καὶ δὴ καὶ τὸ τῆς ἀναπνοῆς"),
    },
    Division {
        stephanus: "81e",
        depth: 1,
        label: "Diseases of the Body",
        opens: Opening::Sentence("τὸ δὲ τῶν νόσων"),
    },
    Division {
        stephanus: "86b",
        depth: 1,
        label: "Diseases of the Soul",
        opens: Opening::Sentence("καὶ τὰ μὲν περὶ τὸ σῶμα"),
    },
    Division {
        stephanus: "87c",
        depth: 1,
        label: "Body and Soul in Proportion",
        opens: Opening::Sentence("τὸ δὲ τούτων ἀντίστροφον"),
    },
    Division {
        stephanus: "89d",
        depth: 1,
        label: "The Care of the Soul",
        opens: Opening::Sentence("καὶ περὶ μὲν τοῦ κοινοῦ"),
    },
    Division {
        stephanus: "90e",
        depth: 1,
        label: "Women and the Animals",
        opens: Opening::Sentence("καὶ δὴ καὶ τὰ νῦν ἡμῖν"),
    },
];
