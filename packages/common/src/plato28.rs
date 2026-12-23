//! Canonical data for plato28 — Plato's *Apology* (Ἀπολογία Σωκράτους) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato28",
    tei_file: "tlg0059.tlg002.perseus-grc2.xml",
    slug: "apology",
    title_grc: "Ἀπολογία Σωκράτους",
    title_en: "Apology",
    original_year: -395,
    volume: "I",
    volume_year: "1905",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus I (Oxford: Clarendon Press, 1905). \
The words and the Stephanus pagination are Burnet's; the transcription was taken from \
the Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and \
apparatus of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Apology (Ἀπολογία Σωκράτους) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, \
[ ] what he judged interpolated.\n\nSocrates speaks throughout, so no speakers' names stand in the text. When he questions \
Meletus, each reply is a paragraph of its own, as it is in Burnet's edition. \
The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to \
navigation, not as part of the work.\n\nBurnet's text is in the public domain. Only the \
divisions and their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the \
Perseus Digital Library, Tufts University.\n\nThe digital edition on Scholia is a \
community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Apology, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus I (Oxford, 1905).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A \
community project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "17a",
        depth: 0,
        label: "The Defence",
        opens: Opening::Section,
    },
    Division {
        stephanus: "17a",
        depth: 1,
        label: "A Plain Speaker",
        opens: Opening::Section,
    },
    Division {
        stephanus: "18a",
        depth: 1,
        label: "Two Sets of Accusers",
        opens: Opening::Sentence("πρῶτον μὲν οὖν δίκαιός"),
    },
    Division {
        stephanus: "19a",
        depth: 1,
        label: "The Old Slanders",
        opens: Opening::Sentence("ἀναλάβωμεν οὖν ἐξ ἀρχῆς"),
    },
    Division {
        stephanus: "20c",
        depth: 1,
        label: "The Oracle at Delphi",
        opens: Opening::Sentence("ὑπολάβοι ἂν οὖν τις"),
    },
    Division {
        stephanus: "21b",
        depth: 1,
        label: "Testing the Wise",
        opens: Opening::Sentence("σκέψασθε δὴ ὧν ἕνεκα"),
    },
    Division {
        stephanus: "22e",
        depth: 1,
        label: "Why They Hate Him",
        opens: Opening::Sentence("ἐκ ταυτησὶ δὴ τῆς ἐξετάσεως"),
    },
    Division {
        stephanus: "24b",
        depth: 1,
        label: "Meletus Questioned: Corrupting the Young",
        opens: Opening::Sentence("περὶ μὲν οὖν ὧν οἱ πρῶτοί"),
    },
    Division {
        stephanus: "26a",
        depth: 1,
        label: "Meletus Questioned: Belief in the Gods",
        opens: Opening::Sentence("ἀλλὰ γάρ, ὦ ἄνδρες Ἀθηναῖοι, τοῦτο μὲν"),
    },
    Division {
        stephanus: "28a",
        depth: 1,
        label: "Keeping One's Post",
        opens: Opening::Sentence("ἀλλὰ γάρ, ὦ ἄνδρες Ἀθηναῖοι, ὡς μὲν ἐγὼ"),
    },
    Division {
        stephanus: "30c",
        depth: 1,
        label: "The Gadfly",
        opens: Opening::Sentence("μὴ θορυβεῖτε, ὦ ἄνδρες"),
    },
    Division {
        stephanus: "31c",
        depth: 1,
        label: "Why He Kept Out of Politics",
        opens: Opening::Sentence("ἴσως ἂν οὖν δόξειεν ἄτοπον"),
    },
    Division {
        stephanus: "33b",
        depth: 1,
        label: "The Young Men and Their Families",
        opens: Opening::Sentence("ἀλλὰ διὰ τί δή ποτε"),
    },
    Division {
        stephanus: "34b",
        depth: 1,
        label: "No Pleading for Pity",
        opens: Opening::Sentence("εἶεν δή, ὦ ἄνδρες"),
    },
    Division {
        stephanus: "35e",
        depth: 0,
        label: "The Penalty",
        opens: Opening::Sentence("τὸ μὲν μὴ ἀγανακτεῖν"),
    },
    Division {
        stephanus: "35e",
        depth: 1,
        label: "The Close Vote",
        opens: Opening::Sentence("τὸ μὲν μὴ ἀγανακτεῖν"),
    },
    Division {
        stephanus: "36b",
        depth: 1,
        label: "What He Deserves",
        opens: Opening::Sentence("τιμᾶται δʼ οὖν μοι"),
    },
    Division {
        stephanus: "37a",
        depth: 1,
        label: "Why Not Prison or Exile?",
        opens: Opening::Sentence("ἴσως οὖν ὑμῖν καὶ ταυτὶ"),
    },
    Division {
        stephanus: "38c",
        depth: 0,
        label: "After the Sentence",
        opens: Opening::Sentence("οὐ πολλοῦ γʼ ἕνεκα χρόνου"),
    },
    Division {
        stephanus: "38c",
        depth: 1,
        label: "To Those Who Condemned Him",
        opens: Opening::Sentence("οὐ πολλοῦ γʼ ἕνεκα χρόνου"),
    },
    Division {
        stephanus: "39e",
        depth: 1,
        label: "To Those Who Acquitted Him",
        opens: Opening::Sentence("τοῖς δὲ ἀποψηφισαμένοις"),
    },
    Division {
        stephanus: "40c",
        depth: 1,
        label: "What Death May Be",
        opens: Opening::Sentence("ἐννοήσωμεν δὲ καὶ τῇδε"),
    },
    Division {
        stephanus: "41c",
        depth: 1,
        label: "A Last Request",
        opens: Opening::Sentence("ἀλλὰ καὶ ὑμᾶς χρή"),
    },
];
