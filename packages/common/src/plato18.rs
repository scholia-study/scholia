//! Canonical data for plato18 — Plato's *Greater Hippias* (Ἱππίας Μείζων) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato18",
    tei_file: "tlg0059.tlg025.perseus-grc2.xml",
    slug: "greater-hippias",
    title_grc: "Ἱππίας Μείζων",
    title_en: "Greater Hippias",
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

const ABOUT: &str = "Plato's Greater Hippias (Ἱππίας Μείζων) in the Greek text constituted by John Burnet for the \
Oxford Classical Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he \
supplied, [ ] what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one \
speaker at a time. The divisions, and their English titles, are Scholia's. Burnet prints no \
such divisions and none are transmitted with the text; they are offered as an aid to \
navigation, not as part of the work. Some scholars doubt that Plato wrote it.\n\nBurnet's \
text is in the public domain. Only the divisions and their titles are licensed CC BY-NC-ND \
4.0. Transcription credit to the Perseus Digital Library, Tufts University.\n\nThe digital \
edition on Scholia is a community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Greater Hippias, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus III (Oxford, 1903). Some scholars doubt that Plato wrote \
it.\n\nThe divisions and their titles are Scholia's.\n\nThis translation is Scholia's own \
work, licensed CC BY-NC-ND 4.0. A community project published by Scholia Sodalitas; \
corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "281a",
        depth: 0,
        label: "The Wise Man and His Earnings",
        opens: Opening::Section,
    },
    Division {
        stephanus: "286c",
        depth: 0,
        label: "What Is the Beautiful?",
        opens: Opening::Speech("ἀλλὰ ταῦτʼ ἔσται"),
    },
    Division {
        stephanus: "287e",
        depth: 0,
        label: "A Beautiful Girl",
        opens: Opening::Speech("μανθάνω, ὠγαθέ"),
    },
    Division {
        stephanus: "289d",
        depth: 0,
        label: "Gold",
        opens: Opening::Speech("ἀλλὰ μέντοι, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "291d",
        depth: 0,
        label: "A Rich Life and a Splendid Funeral",
        opens: Opening::Speech("ἐγώ σοι ἐρῶ"),
    },
    Division {
        stephanus: "293d",
        depth: 0,
        label: "The Fitting",
        opens: Opening::Speech("ἐγώ σοι φράσω"),
    },
    Division {
        stephanus: "295a",
        depth: 0,
        label: "The Useful and the Beneficial",
        opens: Opening::Speech("ἆ μὴ μέγα"),
    },
    Division {
        stephanus: "297e",
        depth: 0,
        label: "Pleasure Through Sight and Hearing",
        opens: Opening::Speech("ἀλλʼ ἐγώ μοι δοκῶ"),
    },
    Division {
        stephanus: "301b",
        depth: 0,
        label: "Both Together but Neither Alone?",
        opens: Opening::Speech("ἀλλὰ γὰρ δὴ σύ"),
    },
    Division {
        stephanus: "304a",
        depth: 0,
        label: "Beautiful Things Are Difficult",
        opens: Opening::Speech("ἀλλὰ δή γʼ"),
    },
];
