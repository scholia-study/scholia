//! Canonical data for plato25 — Plato's *Charmides* (Χαρμίδης) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato25",
    tei_file: "tlg0059.tlg018.perseus-grc2.xml",
    slug: "charmides",
    title_grc: "Χαρμίδης",
    title_en: "Charmides",
    original_year: -390,
    volume: "III",
    volume_year: "1903",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus III (Oxford: Clarendon Press, 1903). \
The words and the Stephanus pagination are Burnet's; the transcription was taken from \
the Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and \
apparatus of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Charmides (Χαρμίδης) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, \
[ ] what he judged interpolated.\n\nThe dialogue is narrated from beginning to end, so \
no speakers' names stand in the text. The divisions, and their English titles, are \
Scholia's. Burnet prints no such divisions and none are transmitted with the text; they \
are offered as an aid to navigation, not as part of the work.\n\nBurnet's text is in the \
public domain. Only the divisions and their titles are licensed CC BY-NC-ND 4.0. \
Transcription credit to the Perseus Digital Library, Tufts University.\n\nThe digital \
edition on Scholia is a community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Charmides, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus III (Oxford, 1903).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A \
community project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "153a",
        depth: 0,
        label: "The Return from Potidaea",
        opens: Opening::Section,
    },
    Division {
        stephanus: "155b",
        depth: 0,
        label: "The Headache and the Charm",
        opens: Opening::Sentence("ὃ οὖν καὶ ἐγένετο"),
    },
    Division {
        stephanus: "158e",
        depth: 0,
        label: "First Answer: Quietness",
        opens: Opening::Sentence("τῇδε τοίνυν, ἔφην ἐγώ"),
    },
    Division {
        stephanus: "160d",
        depth: 0,
        label: "Second Answer: Modesty",
        opens: Opening::Sentence("πάλιν τοίνυν, ἦν δʼ ἐγώ, ὦ Χαρμίδη"),
    },
    Division {
        stephanus: "161b",
        depth: 0,
        label: "Third Answer: Doing One's Own",
        opens: Opening::Sentence("ἀλλʼ ἔμοιγε δοκεῖ, ἔφη, ὦ Σώκρατες, τοῦτο μὲν"),
    },
    Division {
        stephanus: "162c",
        depth: 0,
        label: "Critias Takes Over",
        opens: Opening::Sentence("καὶ ὁ Κριτίας δῆλος μὲν ἦν"),
    },
    Division {
        stephanus: "164c",
        depth: 0,
        label: "Fourth Answer: Knowing Oneself",
        opens: Opening::Sentence("ἀλλὰ τοῦτο μέν, ἔφη, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "167a",
        depth: 0,
        label: "Can There Be Knowledge of Knowledge?",
        opens: Opening::Sentence("πάλιν τοίνυν, ἦν δʼ ἐγώ, τὸ τρίτον"),
    },
    Division {
        stephanus: "169c",
        depth: 0,
        label: "Knowing That, Not Knowing What",
        opens: Opening::Sentence("καὶ ὁ Κριτίας ἀκούσας ταῦτα"),
    },
    Division {
        stephanus: "171d",
        depth: 0,
        label: "What Good Would It Do?",
        opens: Opening::Sentence("τίς οὖν, ἦν δʼ ἐγώ, ὦ Κριτία, ὠφελία"),
    },
    Division {
        stephanus: "173a",
        depth: 0,
        label: "Socrates' Dream",
        opens: Opening::Sentence("ἄκουε δή, ἔφην, τὸ ἐμὸν ὄναρ"),
    },
    Division {
        stephanus: "175a",
        depth: 0,
        label: "The Search Fails",
        opens: Opening::Sentence("ὁρᾷς οὖν, ὦ Κριτία, ὡς ἐγὼ πάλαι"),
    },
];
