//! Canonical data for plato27 — Plato's *Parmenides* (Παρμενίδης) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato27",
    tei_file: "tlg0059.tlg009.perseus-grc2.xml",
    slug: "parmenides",
    title_grc: "Παρμενίδης",
    title_en: "Parmenides",
    original_year: -370,
    volume: "II",
    volume_year: "1901",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus II (Oxford: Clarendon Press, 1901). \
The words and the Stephanus pagination are Burnet's; the transcription was taken from \
the Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and \
apparatus of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Parmenides (Παρμενίδης) in the Greek text constituted by John Burnet for the \
Oxford Classical Texts, 1901. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he \
supplied, [ ] what he judged interpolated.\n\nThe dialogue is narrated from beginning to \
end, so no speakers' names stand in the text. Where Burnet runs quick questions and \
answers together in one paragraph, a dash marks each change of speaker, as it does in \
his edition. The divisions, and their English titles, are Scholia's. Burnet prints no \
such divisions and none are transmitted with the text; they are offered as an aid to \
navigation, not as part of the work.\n\nBurnet's text is in the public domain. Only the \
divisions and their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the \
Perseus Digital Library, Tufts University.\n\nThe digital edition on Scholia is a \
community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Parmenides, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus II (Oxford, 1901).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A \
community project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "126a",
        depth: 0,
        label: "Cephalus Comes from Clazomenae",
        opens: Opening::Section,
    },
    Division {
        stephanus: "127d",
        depth: 0,
        label: "Zeno's Book",
        opens: Opening::Sentence("τὸν οὖν Σωκράτη ἀκούσαντα"),
    },
    Division {
        stephanus: "128e",
        depth: 0,
        label: "Socrates on Likeness and Unlikeness",
        opens: Opening::Sentence("ἀλλʼ ἀποδέχομαι, φάναι τὸν Σωκράτη"),
    },
    Division {
        stephanus: "130a",
        depth: 0,
        label: "Of What Things Are There Forms?",
        opens: Opening::Sentence("λέγοντος δή, ἔφη ὁ Πυθόδωρος"),
    },
    Division {
        stephanus: "131a",
        depth: 0,
        label: "How Things Share in Forms",
        opens: Opening::Sentence("οὐκοῦν ἤτοι ὅλου τοῦ εἴδους"),
    },
    Division {
        stephanus: "132a",
        depth: 0,
        label: "Largeness without End",
        opens: Opening::Sentence("οἶμαί σε ἐκ τοῦ τοιοῦδε"),
    },
    Division {
        stephanus: "132b",
        depth: 0,
        label: "Forms as Thoughts and as Patterns",
        opens: Opening::Sentence("ἀλλά, φάναι, ὦ Παρμενίδη, τὸν Σωκράτη"),
    },
    Division {
        stephanus: "133a",
        depth: 0,
        label: "The Greatest Difficulty",
        opens: Opening::Sentence("ὁρᾷς οὖν, φάναι, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "135c",
        depth: 0,
        label: "The Exercise",
        opens: Opening::Sentence("τί οὖν ποιήσεις φιλοσοφίας πέρι"),
    },
    Division {
        stephanus: "137c",
        depth: 0,
        label: "If It Is One",
        opens: Opening::Sentence("εἶεν δή"),
    },
    Division {
        stephanus: "142b",
        depth: 0,
        label: "If the One Is",
        opens: Opening::Sentence("βούλει οὖν ἐπὶ τὴν ὑπόθεσιν"),
    },
    Division {
        stephanus: "146a",
        depth: 0,
        label: "The Same and Different",
        opens: Opening::Sentence("καὶ μὴν ταὐτόν γε δεῖ εἶναι"),
    },
    Division {
        stephanus: "151e",
        depth: 0,
        label: "The One in Time",
        opens: Opening::Sentence("ἆρʼ οὖν καὶ χρόνου μετέχει"),
    },
    Division {
        stephanus: "155e",
        depth: 0,
        label: "The Instant",
        opens: Opening::Sentence("ἔτι δὴ τὸ τρίτον λέγωμεν"),
    },
    Division {
        stephanus: "157b",
        depth: 0,
        label: "The Others, If the One Is",
        opens: Opening::Sentence("τί δὲ τοῖς ἄλλοις προσήκοι"),
    },
    Division {
        stephanus: "159b",
        depth: 0,
        label: "The Others Apart from the One",
        opens: Opening::Sentence("οὐκοῦν, εἰ ταῦτα μὲν ἤδη"),
    },
    Division {
        stephanus: "160b",
        depth: 0,
        label: "If the One Is Not",
        opens: Opening::Sentence("εἶεν· εἰ δὲ δὴ μὴ ἔστι"),
    },
    Division {
        stephanus: "163b",
        depth: 0,
        label: "If the One Is in No Way",
        opens: Opening::Sentence("αὖθις δὴ ἐπὶ τὴν ἀρχὴν"),
    },
    Division {
        stephanus: "164b",
        depth: 0,
        label: "The Others, If the One Is Not",
        opens: Opening::Sentence("ἔτι δὴ λέγωμεν"),
    },
    Division {
        stephanus: "165e",
        depth: 0,
        label: "Without the One, Nothing",
        opens: Opening::Sentence("ἔτι δὴ ἅπαξ ἐλθόντες"),
    },
];
