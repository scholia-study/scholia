//! Canonical data for plato31 — Plato's *Symposium* (Συμπόσιον) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato31",
    tei_file: "tlg0059.tlg011.perseus-grc2.xml",
    slug: "symposium",
    title_grc: "Συμπόσιον",
    title_en: "Symposium",
    original_year: -380,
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

const ABOUT: &str = "Plato's Symposium (Συμπόσιον) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1910. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nApollodorus and his companion speak in turn at the opening. From 174a \
the rest is one long speech by Apollodorus, and the guests are heard only as he reports \
them, so no further speakers' names stand in the text. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Symposium, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus II (Oxford, 1910).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "172a",
        depth: 0,
        label: "Apollodorus Is Asked for the Story",
        opens: Opening::Section,
    },
    Division {
        stephanus: "174a",
        depth: 0,
        label: "On the Way to Agathon's",
        opens: Opening::Sentence("ἔφη γάρ οἱ Σωκράτη"),
    },
    Division {
        stephanus: "176a",
        depth: 0,
        label: "Speeches Instead of Drinking",
        opens: Opening::Sentence("μετὰ ταῦτα, ἔφη, κατακλινέντος"),
    },
    Division {
        stephanus: "178a",
        depth: 0,
        label: "Phaedrus: The Oldest of the Gods",
        opens: Opening::Sentence("πρῶτον μὲν γάρ, ὥσπερ λέγω"),
    },
    Division {
        stephanus: "180c",
        depth: 0,
        label: "Pausanias: Two Loves",
        opens: Opening::Sentence("Φαῖδρον μὲν τοιοῦτόν"),
    },
    Division {
        stephanus: "182a",
        depth: 0,
        label: "Pausanias: What Custom Allows",
        opens: Opening::Sentence("καὶ δὴ καὶ ὁ περὶ τὸν ἔρωτα"),
    },
    Division {
        stephanus: "185c",
        depth: 0,
        label: "Eryximachus: Love in All Things",
        opens: Opening::Sentence("Παυσανίου δὲ παυσαμένου"),
    },
    Division {
        stephanus: "189a",
        depth: 0,
        label: "Aristophanes: The Divided People",
        opens: Opening::Sentence("ἐκδεξάμενον οὖν ἔφη"),
    },
    Division {
        stephanus: "193d",
        depth: 0,
        label: "Two Speakers Left",
        opens: Opening::Sentence("οὗτος, ἔφη, ὦ Ἐρυξίμαχε"),
    },
    Division {
        stephanus: "194e",
        depth: 0,
        label: "Agathon: The Youngest of the Gods",
        opens: Opening::Sentence("ἐγὼ δὲ δὴ βούλομαι"),
    },
    Division {
        stephanus: "198a",
        depth: 0,
        label: "Socrates Asks to Speak Plainly",
        opens: Opening::Sentence("εἰπόντος δὲ τοῦ Ἀγάθωνος"),
    },
    Division {
        stephanus: "199c",
        depth: 0,
        label: "Agathon Questioned",
        opens: Opening::Sentence("καὶ μήν, ὦ φίλε Ἀγάθων"),
    },
    Division {
        stephanus: "201d",
        depth: 0,
        label: "Diotima: Between God and Mortal",
        opens: Opening::Sentence("καὶ σὲ μέν γε ἤδη"),
    },
    Division {
        stephanus: "203a",
        depth: 0,
        label: "The Child of Plenty and Poverty",
        opens: Opening::Sentence("πατρὸς δέ, ἦν δ’ ἐγώ"),
    },
    Division {
        stephanus: "204c",
        depth: 0,
        label: "What Lovers Want",
        opens: Opening::Sentence("καὶ ἐγὼ εἶπον, εἶεν δή"),
    },
    Division {
        stephanus: "206b",
        depth: 0,
        label: "Birth in Beauty",
        opens: Opening::Sentence("ὅτε δὴ τοῦτο"),
    },
    Division {
        stephanus: "207a",
        depth: 0,
        label: "How Mortals Share in Immortality",
        opens: Opening::Sentence("ταῦτά τε οὖν πάντα"),
    },
    Division {
        stephanus: "209e",
        depth: 0,
        label: "The Ascent to Beauty Itself",
        opens: Opening::Sentence("ταῦτα μὲν οὖν τὰ ἐρωτικὰ"),
    },
    Division {
        stephanus: "212c",
        depth: 0,
        label: "Alcibiades Arrives",
        opens: Opening::Sentence("εἰπόντος δὲ ταῦτα"),
    },
    Division {
        stephanus: "215a",
        depth: 0,
        label: "Alcibiades: Socrates and the Satyr",
        opens: Opening::Sentence("Σωκράτη δ’ ἐγὼ ἐπαινεῖν"),
    },
    Division {
        stephanus: "216c",
        depth: 0,
        label: "A Night with Socrates",
        opens: Opening::Sentence("καὶ ὑπὸ μὲν δὴ τῶν αὐλημάτων"),
    },
    Division {
        stephanus: "219d",
        depth: 0,
        label: "Socrates on Campaign",
        opens: Opening::Sentence("τὸ δὴ μετὰ τοῦτο"),
    },
    Division {
        stephanus: "221c",
        depth: 0,
        label: "Like No One Else",
        opens: Opening::Sentence("πολλὰ μὲν οὖν ἄν τις"),
    },
    Division {
        stephanus: "222c",
        depth: 0,
        label: "The Party Breaks Up",
        opens: Opening::Sentence("εἰπόντος δὴ ταῦτα"),
    },
];
