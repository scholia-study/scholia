//! Canonical data for plato15 — Plato's *Alcibiades II* (Ἀλκιβιάδης Βʹ) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato15",
    tei_file: "tlg0059.tlg014.perseus-grc2.xml",
    slug: "alcibiades-2",
    title_grc: "Ἀλκιβιάδης Βʹ",
    title_en: "Alcibiades II",
    original_year: -300,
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

const ABOUT: &str = "Plato's Alcibiades II (Ἀλκιβιάδης Βʹ) in the Greek text constituted by John Burnet for the \
Oxford Classical Texts, 1910. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he \
supplied, [ ] what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one \
speaker at a time. The divisions, and their English titles, are Scholia's. Burnet prints no \
such divisions and none are transmitted with the text; they are offered as an aid to \
navigation, not as part of the work. Plato's authorship is widely doubted.\n\nBurnet's text \
is in the public domain. Only the divisions and their titles are licensed CC BY-NC-ND 4.0. \
Transcription credit to the Perseus Digital Library, Tufts University.\n\nThe digital \
edition on Scholia is a community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Alcibiades II, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus II (Oxford, 1910). Plato's authorship is widely \
doubted.\n\nThe divisions and their titles are Scholia's.\n\nThis translation is Scholia's \
own work, licensed CC BY-NC-ND 4.0. A community project published by Scholia Sodalitas; \
corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "138a",
        depth: 0,
        label: "The Danger of Prayer",
        opens: Opening::Section,
    },
    Division {
        stephanus: "138d",
        depth: 0,
        label: "Folly and Madness",
        opens: Opening::Speech("ἄφρονες δὲ καὶ φρόνιμοι"),
    },
    Division {
        stephanus: "140e",
        depth: 0,
        label: "Praying for Harm",
        opens: Opening::Speech("τούτων μέντοι ἔλεγον"),
    },
    Division {
        stephanus: "143a",
        depth: 0,
        label: "When Is It Better Not to Know?",
        opens: Opening::Speech("χαλεπόν, ὦ Σώκρατες"),
    },
    Division {
        stephanus: "144d",
        depth: 0,
        label: "Knowing Everything but the Best",
        opens: Opening::Speech("ἔτι τοίνυν εἰ βούλει"),
    },
    Division {
        stephanus: "148b",
        depth: 0,
        label: "The Prayer of the Spartans",
        opens: Opening::Speech("τοῦτον μὲν τοίνυν, ὦ Ἀλκιβιάδη"),
    },
    Division {
        stephanus: "150c",
        depth: 0,
        label: "Wait Until the Mist Is Cleared",
        opens: Opening::Speech("ὁρᾷς οὖν ὡς οὐκ ἀσφαλές"),
    },
];
