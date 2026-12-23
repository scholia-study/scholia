//! Canonical data for plato34 — Plato's *Euthydemus* (Εὐθύδημος) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato34",
    tei_file: "tlg0059.tlg021.perseus-grc2.xml",
    slug: "euthydemus",
    title_grc: "Εὐθύδημος",
    title_en: "Euthydemus",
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

const ABOUT: &str = "Plato's Euthydemus (Εὐθύδημος) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nSocrates and Crito speak in turn at the opening, again where Crito breaks in (290e to 293a), \
and at the close. Between, Socrates tells Crito of the day before in long speeches, and Euthydemus, \
Dionysodorus, Clinias and Ctesippus are heard only as he reports them, so no \
further speakers' names stand in the text. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Euthydemus, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus III (Oxford, 1903).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "271a",
        depth: 0,
        label: "Two New Sophists",
        opens: Opening::Section,
    },
    Division {
        stephanus: "272d",
        depth: 0,
        label: "The Brothers at the Lyceum",
        opens: Opening::Speech("οὐκ ἂν φθάνοις ἀκούων"),
    },
    Division {
        stephanus: "273c",
        depth: 0,
        label: "They Claim to Teach Virtue",
        opens: Opening::Sentence("ἠσπαζόμην οὖν αὐτὼ"),
    },
    Division {
        stephanus: "274d",
        depth: 0,
        label: "Socrates Asks for a Demonstration",
        opens: Opening::Sentence("εἶπον οὖν ἐγώ"),
    },
    Division {
        stephanus: "275c",
        depth: 0,
        label: "Who Learns, the Wise or the Ignorant?",
        opens: Opening::Sentence("τὰ δὴ μετὰ ταῦτα, ὦ Κρίτων"),
    },
    Division {
        stephanus: "277d",
        depth: 0,
        label: "Only a Game",
        opens: Opening::Sentence("ἔτι δὴ ἐπὶ τὸ τρίτον"),
    },
    Division {
        stephanus: "278e",
        depth: 0,
        label: "Wisdom Is Good Fortune",
        opens: Opening::Sentence("ἆρά γε πάντες ἄνθρωποι"),
    },
    Division {
        stephanus: "280b",
        depth: 0,
        label: "Good Things Must Be Used Well",
        opens: Opening::Sentence("συνωμολογησάμεθα τελευτῶντες"),
    },
    Division {
        stephanus: "283a",
        depth: 0,
        label: "Do You Want Clinias Dead?",
        opens: Opening::Sentence("ἐγὼ μὲν οὖν ταῦτα εἶπον"),
    },
    Division {
        stephanus: "283e",
        depth: 0,
        label: "Can Anyone Tell a Lie?",
        opens: Opening::Sentence("καὶ ὁ Κτήσιππος ἀκούσας"),
    },
    Division {
        stephanus: "285d",
        depth: 0,
        label: "Can Anyone Contradict?",
        opens: Opening::Sentence("καὶ Διονυσόδωρος, ὡς ὄντος"),
    },
    Division {
        stephanus: "286b",
        depth: 0,
        label: "If No One Is Ever Wrong",
        opens: Opening::Sentence("καὶ ὁ μὲν Κτήσιππος ἐσίγησεν"),
    },
    Division {
        stephanus: "288b",
        depth: 0,
        label: "The Knowledge That Makes and Uses",
        opens: Opening::Sentence("καὶ ἐγὼ φοβηθεὶς"),
    },
    Division {
        stephanus: "290e",
        depth: 0,
        label: "The Kingly Art",
        opens: Opening::Speech("τί λέγεις σύ"),
    },
    Division {
        stephanus: "293a",
        depth: 0,
        label: "Socrates Knows Everything",
        opens: Opening::Speech("τί οὖν; ἠθέλησέν"),
    },
    Division {
        stephanus: "293e",
        depth: 0,
        label: "The Brothers Know Everything Too",
        opens: Opening::Sentence("τί δέ, ἦν δ’ ἐγώ, ὦ Εὐθύδημε"),
    },
    Division {
        stephanus: "295a",
        depth: 0,
        label: "Always, and by the Same Thing",
        opens: Opening::Sentence("καὶ ἡμῖν μὲν ἄπιστον"),
    },
    Division {
        stephanus: "297b",
        depth: 0,
        label: "Everyone's Father",
        opens: Opening::Sentence("φεύγεις, ἔφη"),
    },
    Division {
        stephanus: "299a",
        depth: 0,
        label: "Can There Be Too Much Good?",
        opens: Opening::Sentence("ἀλλ’ οὐδὲν δεῖται"),
    },
    Division {
        stephanus: "300a",
        depth: 0,
        label: "Speaking and Silence",
        opens: Opening::Sentence("πότερον δὲ ὁρῶσιν"),
    },
    Division {
        stephanus: "300e",
        depth: 0,
        label: "Beautiful Things and Beauty Itself",
        opens: Opening::Sentence("κἀγὼ εἶπον· τί γελᾷς"),
    },
    Division {
        stephanus: "301e",
        depth: 0,
        label: "Are the Gods Socrates' to Sell?",
        opens: Opening::Sentence("τί δέ, ἦ δ’ ὅς, τὰ σαυτοῦ"),
    },
    Division {
        stephanus: "303a",
        depth: 0,
        label: "Socrates Praises the Brothers",
        opens: Opening::Sentence("ἐγὼ μὲν οὖν, ὦ Κρίτων, ὥσπερ"),
    },
    Division {
        stephanus: "304c",
        depth: 0,
        label: "A Critic of Philosophy",
        opens: Opening::Speech("καὶ μήν, ὦ Σώκρατες, φιλήκοος"),
    },
    Division {
        stephanus: "306d",
        depth: 0,
        label: "Who Will Teach Crito's Sons?",
        opens: Opening::Speech("καὶ μήν, ὦ Σώκρατες, καὶ αὐτὸς"),
    },
];
