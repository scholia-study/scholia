//! Canonical data for plato23 — Plato's *Epinomis* (Ἐπινομίς) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato23",
    tei_file: "tlg0059.tlg035.perseus-grc2.xml",
    slug: "epinomis",
    title_grc: "Ἐπινομίς",
    title_en: "Epinomis",
    original_year: -347,
    volume: "V",
    volume_year: "1915",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus V (Oxford: Clarendon Press, 1915). The \
words and the Stephanus pagination are Burnet's; the transcription was taken from the \
Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and apparatus \
of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Epinomis (Ἐπινομίς) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1915. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work. It continues the Laws and may be the work of Plato's pupil Philip \
of Opus.\n\nBurnet's text is in the public domain. Only the divisions and their titles are \
licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital Library, Tufts \
University.\n\nThe digital edition on Scholia is a community-driven project; corrections are \
welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Epinomis, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus V (Oxford, 1915). It continues the Laws and may be the work of Plato's \
pupil Philip of Opus.\n\nThe divisions and their titles are Scholia's.\n\nThis translation \
is Scholia's own work, licensed CC BY-NC-ND 4.0. A community project published by Scholia \
Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "973a",
        depth: 0,
        label: "What Must We Learn to Become Wise?",
        opens: Opening::Section,
    },
    Division {
        stephanus: "974d",
        depth: 0,
        label: "Skills That Do Not Make Us Wise",
        opens: Opening::Sentence("πρῶτον μὲν τοίνυν ὧν"),
    },
    Division {
        stephanus: "976c",
        depth: 0,
        label: "Number, the Gift of Heaven",
        opens: Opening::Sentence("ἀλλὰ μὴν δεῖ φανῆναί"),
    },
    Division {
        stephanus: "980c",
        depth: 0,
        label: "The Five Kinds of Living Things",
        opens: Opening::Speech("θεογονίαν τοίνυν"),
    },
    Division {
        stephanus: "982a",
        depth: 0,
        label: "The Intelligence of the Stars",
        opens: Opening::Sentence("νοήσωμεν οὖν πρῶτον"),
    },
    Division {
        stephanus: "984d",
        depth: 0,
        label: "Gods and Spirits in Their Order",
        opens: Opening::Sentence("θεοὺς μὲν δή"),
    },
    Division {
        stephanus: "986a",
        depth: 0,
        label: "The Eight Powers of the Sky",
        opens: Opening::Speech("ἴστε ὀκτὼ δυνάμεις"),
    },
    Division {
        stephanus: "988e",
        depth: 0,
        label: "The Studies That Lead to Wisdom",
        opens: Opening::Sentence("ταῦτα ἡμῖν εἴρηται"),
    },
];
