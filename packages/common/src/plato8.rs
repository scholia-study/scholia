//! Canonical data for plato8 — Plato's *Phaedrus* (Φαῖδρος) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato8",
    tei_file: "tlg0059.tlg012.perseus-grc2.xml",
    slug: "phaedrus",
    title_grc: "Φαῖδρος",
    title_en: "Phaedrus",
    original_year: -370,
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

const ABOUT: &str = "Plato's Phaedrus (Φαῖδρος) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1910. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Phaedrus, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus II (Oxford, 1910).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "227a",
        depth: 0,
        label: "Out Beyond the Walls",
        opens: Opening::Section,
    },
    Division {
        stephanus: "230e",
        depth: 0,
        label: "Lysias' Speech: Favour the One Who Is Not in Love",
        opens: Opening::Speech("ἄκουε δή"),
    },
    Division {
        stephanus: "234c",
        depth: 0,
        label: "Is It Really So Fine?",
        opens: Opening::Sentence("τί σοι φαίνεται, ὦ Σώκρατες, ὁ λόγος"),
    },
    Division {
        stephanus: "237a",
        depth: 0,
        label: "Socrates' First Speech: Against the Lover",
        opens: Opening::Speech("ἄγετε δή, ὦ Μοῦσαι"),
    },
    Division {
        stephanus: "241d",
        depth: 0,
        label: "The Divine Sign",
        opens: Opening::Sentence("τοῦτʼ ἐκεῖνο, ὦ Φαῖδρε"),
    },
    Division {
        stephanus: "243e",
        depth: 0,
        label: "The Recantation: Madness as a Gift of the Gods",
        opens: Opening::Speech("οὑτωσὶ τοίνυν"),
    },
    Division {
        stephanus: "245c",
        depth: 0,
        label: "The Immortal Soul and Its Winged Chariot",
        opens: Opening::Sentence("ψυχὴ πᾶσα ἀθάνατος"),
    },
    Division {
        stephanus: "249d",
        depth: 0,
        label: "Beauty and the Lover's Madness",
        opens: Opening::Sentence("ἔστι δὴ οὖν δεῦρο"),
    },
    Division {
        stephanus: "253c",
        depth: 0,
        label: "The Charioteer and the Two Horses",
        opens: Opening::Sentence("καθάπερ ἐν ἀρχῇ"),
    },
    Division {
        stephanus: "257b",
        depth: 0,
        label: "What Makes Writing Good or Bad?",
        opens: Opening::Speech("συνεύχομαί σοι"),
    },
    Division {
        stephanus: "259e",
        depth: 0,
        label: "Must the Speaker Know the Truth?",
        opens: Opening::Speech("οὐκοῦν, ὅπερ νῦν"),
    },
    Division {
        stephanus: "262c",
        depth: 0,
        label: "Lysias' Speech on the Table",
        opens: Opening::Speech("βούλει οὖν ἐν τῷ Λυσίου"),
    },
    Division {
        stephanus: "264e",
        depth: 0,
        label: "Collection and Division",
        opens: Opening::Speech("τοῦτον μὲν τοίνυν"),
    },
    Division {
        stephanus: "266c",
        depth: 0,
        label: "The Rhetoric Books",
        opens: Opening::Speech("βασιλικοὶ μὲν"),
    },
    Division {
        stephanus: "269c",
        depth: 0,
        label: "The Real Craft of Persuading Souls",
        opens: Opening::Speech("ἀλλὰ μήν, ὦ Σώκρατες, κινδυνεύει"),
    },
    Division {
        stephanus: "274b",
        depth: 0,
        label: "Theuth and the Invention of Writing",
        opens: Opening::Speech("οὐκοῦν τὸ μὲν τέχνης"),
    },
    Division {
        stephanus: "277a",
        depth: 0,
        label: "The Verdict, and a Prayer to Pan",
        opens: Opening::Speech("πολὺ γὰρ τοῦτ"),
    },
];
