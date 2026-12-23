//! Canonical data for plato21 — Plato's *Cleitophon* (Κλειτοφῶν) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato21",
    tei_file: "tlg0059.tlg029.perseus-grc2.xml",
    slug: "cleitophon",
    title_grc: "Κλειτοφῶν",
    title_en: "Cleitophon",
    original_year: -380,
    volume: "IV",
    volume_year: "1905",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus IV (Oxford: Clarendon Press, 1905). The \
words and the Stephanus pagination are Burnet's; the transcription was taken from the \
Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and apparatus \
of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Cleitophon (Κλειτοφῶν) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1905. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one speaker at a \
time. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work. Its authorship is disputed.\n\nBurnet's text is in the public \
domain. Only the divisions and their titles are licensed CC BY-NC-ND 4.0. Transcription \
credit to the Perseus Digital Library, Tufts University.\n\nThe digital edition on Scholia \
is a community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Cleitophon, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus IV (Oxford, 1905). Its authorship is disputed.\n\nThe \
divisions and their titles are Scholia's.\n\nThis translation is Scholia's own work, \
licensed CC BY-NC-ND 4.0. A community project published by Scholia Sodalitas; corrections \
are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "406a",
        depth: 0,
        label: "The Speeches That Wake Us Up",
        opens: Opening::Section,
    },
    Division {
        stephanus: "407e",
        depth: 0,
        label: "And What Comes Next?",
        opens: Opening::Sentence("ταῦτʼ οὖν, ὦ Σώκρατες, ἐγὼ"),
    },
    Division {
        stephanus: "410a",
        depth: 0,
        label: "Cleitophon's Request",
        opens: Opening::Sentence("ταῦτα, ὦ Σώκρατες, ἐγὼ"),
    },
];
