//! Canonical data for plato17 — Plato's *Theages* (Θεάγης) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato17",
    tei_file: "tlg0059.tlg017.perseus-grc2.xml",
    slug: "theages",
    title_grc: "Θεάγης",
    title_en: "Theages",
    original_year: -350,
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

const ABOUT: &str = "Plato's Theages (Θεάγης) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work. Plato's authorship is widely doubted.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Theages, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus III (Oxford, 1903). Plato's authorship is widely doubted.\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "121a",
        depth: 0,
        label: "A Father's Worry",
        opens: Opening::Section,
    },
    Division {
        stephanus: "122e",
        depth: 0,
        label: "What Wisdom Does Theages Want?",
        opens: Opening::Speech("σοφοὺς δὲ καλεῖς πότερον"),
    },
    Division {
        stephanus: "125b",
        depth: 0,
        label: "Wise by the Company of the Wise",
        opens: Opening::Speech("ναὶ μὰ Δία, ὦ Σώκρατες, βουλευώμεθα"),
    },
    Division {
        stephanus: "127a",
        depth: 0,
        label: "Will Socrates Take Him On?",
        opens: Opening::Speech("τί οὖν, ὦ Σώκρατες; οὐ καὶ σὺ"),
    },
    Division {
        stephanus: "128d",
        depth: 0,
        label: "The Divine Sign",
        opens: Opening::Speech("οὔκ, ὠγαθέ"),
    },
];
