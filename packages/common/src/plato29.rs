//! Canonical data for plato29 — Plato's *Lovers* (Ἐρασταί) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato29",
    tei_file: "tlg0059.tlg016.perseus-grc2.xml",
    slug: "lovers",
    title_grc: "Ἐρασταί",
    title_en: "Lovers",
    original_year: -350,
    volume: "II",
    volume_year: "1910",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus II (Oxford: Clarendon Press, 1910). \
The words and the Stephanus pagination are Burnet's; the transcription was taken from \
the Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and \
apparatus of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Lovers (Ἐρασταί) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1910. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, \
[ ] what he judged interpolated.\n\nThe dialogue is narrated from beginning to end, so no speakers' names stand in the \
text. \
The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to \
navigation, not as part of the work. Plato's authorship is widely doubted.\n\nBurnet's text is in the public domain. Only the \
divisions and their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the \
Perseus Digital Library, Tufts University.\n\nThe digital edition on Scholia is a \
community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Lovers, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus II (Oxford, 1910). Plato's authorship is widely doubted.\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A \
community project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "132a",
        depth: 0,
        label: "At the Schoolmaster's",
        opens: Opening::Section,
    },
    Division {
        stephanus: "133b",
        depth: 0,
        label: "Is Philosophy Much Learning?",
        opens: Opening::Sentence("καὶ ἐγὼ εἶπον, καλὸν ἄρα"),
    },
    Division {
        stephanus: "133e",
        depth: 0,
        label: "The Right Amount",
        opens: Opening::Sentence("ἠρώτησα οὖν ἐγώ"),
    },
    Division {
        stephanus: "135a",
        depth: 0,
        label: "Second Best at Everything",
        opens: Opening::Sentence("ἐπειδὴ οὖν μοι ἐδόκουν"),
    },
    Division {
        stephanus: "136b",
        depth: 0,
        label: "Is the Philosopher Useless?",
        opens: Opening::Sentence("μετὰ ταύτην δὴ"),
    },
    Division {
        stephanus: "137a",
        depth: 0,
        label: "Justice and Self-Knowledge",
        opens: Opening::Sentence("ὡμολογοῦμεν ἄρα, ὡς ἔοικε"),
    },
    Division {
        stephanus: "138b",
        depth: 0,
        label: "One Craft for City and Household",
        opens: Opening::Sentence("καὶ μὴν οὕτω γε καὶ αἱ πόλεις"),
    },
];
