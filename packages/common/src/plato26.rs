//! Canonical data for plato26 — Plato's *Lysis* (Λύσις) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato26",
    tei_file: "tlg0059.tlg020.perseus-grc2.xml",
    slug: "lysis",
    title_grc: "Λύσις",
    title_en: "Lysis",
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

const ABOUT: &str = "Plato's Lysis (Λύσις) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, \
[ ] what he judged interpolated.\n\nThe dialogue is narrated from beginning to end, so \
no speakers' names stand in the text. Where Burnet runs quick questions and answers \
together in one paragraph, a dash marks each change of speaker, as it does in his \
edition. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to \
navigation, not as part of the work.\n\nBurnet's text is in the public domain. Only the \
divisions and their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the \
Perseus Digital Library, Tufts University.\n\nThe digital edition on Scholia is a \
community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Lysis, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus III (Oxford, 1903).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A \
community project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "203a",
        depth: 0,
        label: "The New Wrestling School",
        opens: Opening::Section,
    },
    Division {
        stephanus: "204b",
        depth: 0,
        label: "Hippothales in Love",
        opens: Opening::Sentence("καὶ ὃς ἐρωτηθεὶς ἠρυθρίασεν"),
    },
    Division {
        stephanus: "206e",
        depth: 0,
        label: "The Festival of Hermes",
        opens: Opening::Sentence("εἰσελθόντες δὲ κατελάβομεν"),
    },
    Division {
        stephanus: "207d",
        depth: 0,
        label: "Lysis and His Parents",
        opens: Opening::Sentence("ἐπεχείρουν δὴ μετὰ τοῦτο"),
    },
    Division {
        stephanus: "210e",
        depth: 0,
        label: "Menexenus Returns",
        opens: Opening::Sentence("καὶ ἐγὼ ἀκούσας αὐτοῦ ἀπέβλεψα"),
    },
    Division {
        stephanus: "212a",
        depth: 0,
        label: "Who Is the Friend, the Lover or the Loved?",
        opens: Opening::Sentence("καί μοι εἰπέ"),
    },
    Division {
        stephanus: "213d",
        depth: 0,
        label: "Is Like a Friend to Like?",
        opens: Opening::Sentence("ἐγὼ οὖν βουλόμενος"),
    },
    Division {
        stephanus: "215c",
        depth: 0,
        label: "Are Opposites Friends?",
        opens: Opening::Sentence("ἄθρει δή, ὦ Λύσι"),
    },
    Division {
        stephanus: "216c",
        depth: 0,
        label: "Neither Good nor Bad",
        opens: Opening::Sentence("ἔτι δὲ καὶ τόδε σκεψώμεθα"),
    },
    Division {
        stephanus: "218c",
        depth: 0,
        label: "The First Friend",
        opens: Opening::Sentence("καὶ δὴ καὶ αὐτὸς ἐγὼ πάνυ ἔχαιρον"),
    },
    Division {
        stephanus: "220b",
        depth: 0,
        label: "Desire and What Belongs to Us",
        opens: Opening::Sentence("τοῦτο μὲν δὴ ἀπήλλακται"),
    },
    Division {
        stephanus: "222e",
        depth: 0,
        label: "The Search Breaks Off",
        opens: Opening::Sentence("τί οὖν ἂν ἔτι χρησαίμεθα"),
    },
];
