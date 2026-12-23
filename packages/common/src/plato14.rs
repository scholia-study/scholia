//! Canonical data for plato14 — Plato's *Alcibiades I* (Ἀλκιβιάδης Αʹ) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato14",
    tei_file: "tlg0059.tlg013.perseus-grc2.xml",
    slug: "alcibiades-1",
    title_grc: "Ἀλκιβιάδης Αʹ",
    title_en: "Alcibiades I",
    original_year: -390,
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

const ABOUT: &str = "Plato's Alcibiades I (Ἀλκιβιάδης Αʹ) in the Greek text constituted by John Burnet for the \
Oxford Classical Texts, 1910. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he \
supplied, [ ] what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one \
speaker at a time. The divisions, and their English titles, are Scholia's. Burnet prints no \
such divisions and none are transmitted with the text; they are offered as an aid to \
navigation, not as part of the work. Some scholars doubt that Plato wrote it.\n\nBurnet's \
text is in the public domain. Only the divisions and their titles are licensed CC BY-NC-ND \
4.0. Transcription credit to the Perseus Digital Library, Tufts University.\n\nThe digital \
edition on Scholia is a community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Alcibiades I, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus II (Oxford, 1910). Some scholars doubt that Plato wrote \
it.\n\nThe divisions and their titles are Scholia's.\n\nThis translation is Scholia's own \
work, licensed CC BY-NC-ND 4.0. A community project published by Scholia Sodalitas; \
corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "103a",
        depth: 0,
        label: "Why Socrates Speaks at Last",
        opens: Opening::Section,
    },
    Division {
        stephanus: "106c",
        depth: 0,
        label: "What Will You Advise the Athenians About?",
        opens: Opening::Speech("φέρε δή· διανοῇ"),
    },
    Division {
        stephanus: "109d",
        depth: 0,
        label: "Who Taught You Justice?",
        opens: Opening::Speech("πῶς οὖν, ὦ φίλε Ἀλκιβιάδη"),
    },
    Division {
        stephanus: "113d",
        depth: 0,
        label: "Is What Is Just Also Advantageous?",
        opens: Opening::Speech("οἶμαι μέν, ὦ Σώκρατες, ὀλιγάκις"),
    },
    Division {
        stephanus: "116e",
        depth: 0,
        label: "The Worst Kind of Ignorance",
        opens: Opening::Speech("ἀλλὰ μὰ τοὺς θεούς"),
    },
    Division {
        stephanus: "120e",
        depth: 0,
        label: "The Kings of Sparta and Persia",
        opens: Opening::Speech("σκεψώμεθα δή, τοῖς ἐκείνων"),
    },
    Division {
        stephanus: "124b",
        depth: 0,
        label: "How Do We Become Better?",
        opens: Opening::Speech("τίνα οὖν χρὴ"),
    },
    Division {
        stephanus: "127d",
        depth: 0,
        label: "Caring for Yourself and for What Is Yours",
        opens: Opening::Speech("ἀλλὰ χρὴ θαρρεῖν"),
    },
    Division {
        stephanus: "129b",
        depth: 0,
        label: "You Are Your Soul",
        opens: Opening::Speech("φέρε δή, τίνʼ ἂν τρόπον"),
    },
    Division {
        stephanus: "132c",
        depth: 0,
        label: "The Eye That Sees Itself",
        opens: Opening::Speech("τίνʼ οὖν ἂν τρόπον"),
    },
    Division {
        stephanus: "134b",
        depth: 0,
        label: "Virtue Before Power",
        opens: Opening::Speech("εἰ δὴ μέλλεις"),
    },
];
