//! Canonical data for plato19 — Plato's *Lesser Hippias* (Ἱππίας Ἐλάττων) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato19",
    tei_file: "tlg0059.tlg026.perseus-grc2.xml",
    slug: "lesser-hippias",
    title_grc: "Ἱππίας Ἐλάττων",
    title_en: "Lesser Hippias",
    original_year: -390,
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

const ABOUT: &str = "Plato's Lesser Hippias (Ἱππίας Ἐλάττων) in the Greek text constituted by John Burnet for the \
Oxford Classical Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he \
supplied, [ ] what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one \
speaker at a time. The divisions, and their English titles, are Scholia's. Burnet prints no \
such divisions and none are transmitted with the text; they are offered as an aid to \
navigation, not as part of the work.\n\nBurnet's text is in the public domain. Only the \
divisions and their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus \
Digital Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven \
project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Lesser Hippias, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus III (Oxford, 1903).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "363a",
        depth: 0,
        label: "Achilles or Odysseus?",
        opens: Opening::Section,
    },
    Division {
        stephanus: "365d",
        depth: 0,
        label: "The Liar Must Know the Truth",
        opens: Opening::Speech("τοὺς ψευδεῖς λέγεις οἷον"),
    },
    Division {
        stephanus: "369b",
        depth: 0,
        label: "Achilles the Liar",
        opens: Opening::Speech("νῦν οὖν αἰσθάνῃ"),
    },
    Division {
        stephanus: "371e",
        depth: 0,
        label: "Better to Do Wrong Willingly?",
        opens: Opening::Speech("τί δέ; οὐκ ἄρτι ἐφάνησαν"),
    },
    Division {
        stephanus: "373c",
        depth: 0,
        label: "The Willing Runner and the Willing Wrongdoer",
        opens: Opening::Speech("καὶ μὴν σφόδρα γε ἐπιθυμῶ"),
    },
];
