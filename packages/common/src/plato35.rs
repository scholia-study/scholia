//! Canonical data for plato35 — Plato's *Letters* (Ἐπιστολαί) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato35",
    tei_file: "tlg0059.tlg036.perseus-grc2.xml",
    slug: "plato-letters",
    title_grc: "Ἐπιστολαί",
    title_en: "Letters",
    original_year: -353,
    volume: "V",
    volume_year: "1915",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus V (Oxford: Clarendon Press, 1915). \
The words and the Stephanus pagination are Burnet's; the transcription was taken from \
the Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and \
apparatus of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Letters (Ἐπιστολαί) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1915. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, \
[ ] what he judged interpolated.\n\nThirteen letters have come down under Plato's name. How many of them he wrote, if any, is disputed: \
several are widely held not to be his, and the Seventh and the Eighth are the ones most often defended.\n\nThe thirteen letters and their order come down with the text. The divisions within the longer \
ones, and all the English titles, are Scholia's; they are offered as an aid to \
navigation, not as part of the work.\n\nBurnet's text is in the public domain. Only the \
divisions and their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the \
Perseus Digital Library, Tufts University.\n\nThe digital edition on Scholia is a \
community-driven project; corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Letters, prepared from the Greek text of \
Burnet's Platonis Opera, Tomus V (Oxford, 1915). Thirteen letters have come down under Plato's name. How many of them he wrote, if any, is disputed: \
several are widely held not to be his, and the Seventh and the Eighth are the ones most often defended.\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A \
community project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "309a",
        depth: 0,
        label: "First Letter: To Dionysius",
        opens: Opening::Section,
    },
    Division {
        stephanus: "310b",
        depth: 0,
        label: "Second Letter: To Dionysius",
        opens: Opening::Section,
    },
    Division {
        stephanus: "310b",
        depth: 1,
        label: "Wisdom and Power",
        opens: Opening::Sentence("Πλάτων Διονυσίῳ εὖ πράττειν"),
    },
    Division {
        stephanus: "312d",
        depth: 1,
        label: "The King of All",
        opens: Opening::Sentence("τὸ δὲ σφαιρίον"),
    },
    Division {
        stephanus: "314c",
        depth: 1,
        label: "Polyxenus, Philistion and Others",
        opens: Opening::Sentence("ταῦτα μὲν ταύτῃ"),
    },
    Division {
        stephanus: "315a",
        depth: 0,
        label: "Third Letter: To Dionysius",
        opens: Opening::Section,
    },
    Division {
        stephanus: "315a",
        depth: 1,
        label: "The Greeting and the Charge",
        opens: Opening::Sentence("Πλάτων Διονυσίῳ χαίρειν"),
    },
    Division {
        stephanus: "316c",
        depth: 1,
        label: "First Defence: His Part in the Government",
        opens: Opening::Sentence("ἦλθον καλούμενος"),
    },
    Division {
        stephanus: "318e",
        depth: 1,
        label: "Second Defence: The Greek Cities",
        opens: Opening::Sentence("σχεδὸν δʼ εἰς λόγον"),
    },
    Division {
        stephanus: "320a",
        depth: 0,
        label: "Fourth Letter: To Dion",
        opens: Opening::Sentence("Πλάτων Δίωνι"),
    },
    Division {
        stephanus: "321c",
        depth: 0,
        label: "Fifth Letter: To Perdiccas",
        opens: Opening::Sentence("Πλάτων Περδίκκᾳ"),
    },
    Division {
        stephanus: "322c",
        depth: 0,
        label: "Sixth Letter: To Hermias, Erastus and Coriscus",
        opens: Opening::Sentence("Πλάτων Ἑρμείᾳ"),
    },
    Division {
        stephanus: "323d",
        depth: 0,
        label: "Seventh Letter: To Dion's Family and Friends",
        opens: Opening::Section,
    },
    Division {
        stephanus: "323d",
        depth: 1,
        label: "Why He Gave Up Politics",
        opens: Opening::Sentence("Πλάτων τοῖς Δίωνος"),
    },
    Division {
        stephanus: "326b",
        depth: 1,
        label: "Dion, and the Call to Syracuse",
        opens: Opening::Sentence("ταύτην δὴ τὴν διάνοιαν ἔχων"),
    },
    Division {
        stephanus: "330b",
        depth: 1,
        label: "When to Give Advice",
        opens: Opening::Sentence("καὶ ὁ πρῶτος δὴ χρόνος"),
    },
    Division {
        stephanus: "331d",
        depth: 1,
        label: "The Advice Given to Dionysius",
        opens: Opening::Sentence("κατὰ δὴ τοῦτον τὸν τρόπον"),
    },
    Division {
        stephanus: "334c",
        depth: 1,
        label: "Laws, Not Masters",
        opens: Opening::Sentence("ταῦτα εἴρηται πάντα"),
    },
    Division {
        stephanus: "337e",
        depth: 1,
        label: "The Last Voyage, and the Test",
        opens: Opening::Sentence("συμβουλὴ μὲν δὴ καὶ ἐπιστολὴ"),
    },
    Division {
        stephanus: "342a",
        depth: 1,
        label: "Name, Account, Image, Knowledge",
        opens: Opening::Sentence("ἔστιν τῶν ὄντων ἑκάστῳ"),
    },
    Division {
        stephanus: "344d",
        depth: 1,
        label: "Why Dionysius Wrote",
        opens: Opening::Sentence("τούτῳ δὴ τῷ μύθῳ"),
    },
    Division {
        stephanus: "345c",
        depth: 1,
        label: "Dion's Property",
        opens: Opening::Sentence("οὐ πολὺν χρόνον διαλιπὼν"),
    },
    Division {
        stephanus: "347e",
        depth: 1,
        label: "Heraclides, and the Break with Dionysius",
        opens: Opening::Sentence("μέχρι μὲν δὴ τούτων"),
    },
    Division {
        stephanus: "350b",
        depth: 1,
        label: "Dion's War and Death",
        opens: Opening::Sentence("ἐλθὼν δὲ εἰς Πελοπόννησον"),
    },
    Division {
        stephanus: "352b",
        depth: 0,
        label: "Eighth Letter: To Dion's Family and Friends",
        opens: Opening::Section,
    },
    Division {
        stephanus: "352b",
        depth: 1,
        label: "Kingship under Law",
        opens: Opening::Sentence("Πλάτων τοῖς Δίωνος"),
    },
    Division {
        stephanus: "355a",
        depth: 1,
        label: "What Dion Would Say",
        opens: Opening::Sentence("δέξασθε, ὦ Συρακόσιοι"),
    },
    Division {
        stephanus: "357d",
        depth: 0,
        label: "Ninth Letter: To Archytas",
        opens: Opening::Sentence("Πλάτων Ἀρχύτᾳ"),
    },
    Division {
        stephanus: "358c",
        depth: 0,
        label: "Tenth Letter: To Aristodorus",
        opens: Opening::Sentence("Πλάτων Ἀριστοδώρῳ"),
    },
    Division {
        stephanus: "358d",
        depth: 0,
        label: "Eleventh Letter: To Laodamas",
        opens: Opening::Sentence("Πλάτων Λαοδάμαντι"),
    },
    Division {
        stephanus: "359c",
        depth: 0,
        label: "Twelfth Letter: To Archytas",
        opens: Opening::Sentence("Πλάτων Ἀρχύτᾳ"),
    },
    Division {
        stephanus: "360a",
        depth: 0,
        label: "Thirteenth Letter: To Dionysius",
        opens: Opening::Section,
    },
    Division {
        stephanus: "360a",
        depth: 1,
        label: "The Token, and Helicon",
        opens: Opening::Sentence("Πλάτων Διονυσίῳ τυράννῳ"),
    },
    Division {
        stephanus: "361a",
        depth: 1,
        label: "Gifts and Money",
        opens: Opening::Sentence("περὶ δὲ ὧν ἐπέστελλές"),
    },
    Division {
        stephanus: "362e",
        depth: 1,
        label: "Dion, and Other Business",
        opens: Opening::Sentence("τὰ μετὰ ταῦτα περὶ Δίωνος"),
    },
];
