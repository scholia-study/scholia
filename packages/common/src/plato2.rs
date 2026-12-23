//! Canonical data for plato2 — Plato's *Gorgias* (Γοργίας) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it.
//!
//! The three conversations — with Gorgias, with Polus, with Callicles — are the
//! work's own turns, marked in the text by the new interlocutor taking over.
//! The depth-1 divisions beneath them are **Scholia's**: Burnet prints no such
//! divisions and the Perseus TEI carries none, so their boundaries and English
//! titles are editorial apparatus and are disclosed as such in the about text.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato2",
    tei_file: "tlg0059.tlg023.perseus-grc2.xml",
    slug: "gorgias",
    title_grc: "Γοργίας",
    title_en: "Gorgias",
    original_year: -380,
    volume: "III",
    volume_year: "1903",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus III \
(Oxford: Clarendon Press, 1903). The words and the Stephanus pagination are Burnet's; \
the transcription was taken from the Perseus Digital Library's canonical-greekLit corpus, \
and the markup, divisions and apparatus of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Gorgias (Γοργίας) in the Greek text constituted by John Burnet \
for the Oxford Classical Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he \
supplied, [ ] what he judged interpolated.\n\nThe dialogue is set out as it is spoken, one \
speaker at a time. The three conversations, with Gorgias, with Polus, with Callicles, are the \
work's own turns; the divisions within them, and their English titles, are Scholia's. Burnet \
prints no such divisions and none are transmitted with the text; they are offered as an aid to \
navigation, not as part of the work. Footnotes identifying the poets Plato quotes are likewise \
Scholia's.\n\nBurnet's text is in the public domain. Only the divisions, their titles and the \
footnotes are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital Library, \
Tufts University.\n\nThe digital edition on Scholia is a community-driven project; corrections \
are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Gorgias, prepared from the \
Greek text of Burnet's Platonis Opera, Tomus III (Oxford, 1903).\n\nThe three conversations, \
with Gorgias, with Polus, with Callicles, are the work's own turns. The divisions within them, \
and their titles, are Scholia's, as are the footnotes identifying the poets Plato quotes.\n\n\
This translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community project published \
by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    // The Conversation with Gorgias — from 447a
    Division {
        stephanus: "447a",
        depth: 0,
        label: "The Conversation with Gorgias",
        opens: Opening::Section,
    },
    Division {
        stephanus: "447a",
        depth: 1,
        label: "Arrival, and Polus Praises without Defining",
        opens: Opening::Section,
    },
    Division {
        stephanus: "449b",
        depth: 1,
        label: "Rhetoric Defined, and Tested Against the Other Crafts",
        opens: Opening::Section,
    },
    Division {
        stephanus: "452e",
        depth: 1,
        label: "Persuasion Is Belief, Not Knowledge",
        opens: Opening::Section,
    },
    Division {
        stephanus: "456a",
        depth: 1,
        label: "Gorgias Boasts of Rhetoric's Power, and Contradicts Himself",
        opens: Opening::Section,
    },
    // The Conversation with Polus — from 461b
    Division {
        stephanus: "461b",
        depth: 0,
        label: "The Conversation with Polus",
        opens: Opening::Section,
    },
    Division {
        stephanus: "461b",
        depth: 1,
        label: "Rhetoric as Flattery, Not a Craft",
        opens: Opening::Section,
    },
    Division {
        stephanus: "466b",
        depth: 1,
        label: "Tyrants and Orators Have the Least Power",
        opens: Opening::Section,
    },
    Division {
        stephanus: "469c",
        depth: 1,
        label: "Better to Suffer Than to Do Wrong: The Paradox and Archelaus",
        opens: Opening::Section,
    },
    Division {
        stephanus: "472e",
        depth: 1,
        label: "Proving Injustice Worse Than Suffering It",
        opens: Opening::Section,
    },
    Division {
        stephanus: "476b",
        depth: 1,
        label: "Punishment as Medicine for the Soul",
        opens: Opening::Section,
    },
    // The Conversation with Callicles — from 481b
    Division {
        stephanus: "481b",
        depth: 0,
        label: "The Conversation with Callicles",
        opens: Opening::Section,
    },
    Division {
        stephanus: "481b",
        depth: 1,
        label: "Callicles Interrupts: Nature Against Convention",
        opens: Opening::Section,
    },
    Division {
        stephanus: "486d",
        depth: 1,
        label: "The Many Prove Collectively Stronger Than the One",
        opens: Opening::Section,
    },
    Division {
        stephanus: "491e",
        depth: 1,
        label: "Hedonism Declared, and the Coward's Equal Pleasure",
        opens: Opening::Section,
    },
    Division {
        stephanus: "497c",
        depth: 1,
        label: "The Choice of Lives: Philosophy or Flattery of the Crowd",
        opens: Opening::Section,
    },
    Division {
        stephanus: "501d",
        depth: 1,
        label: "What a Soul-Improving Statesman Would Look Like",
        opens: Opening::Section,
    },
    Division {
        stephanus: "505e",
        depth: 1,
        label: "The Argument's Bonds of Iron and Adamant",
        opens: Opening::Section,
    },
    Division {
        stephanus: "510a",
        depth: 1,
        label: "Currying a Tyrant's Favour, and the Craft That Saves Lives",
        opens: Opening::Section,
    },
    Division {
        stephanus: "515a",
        depth: 1,
        label: "Did the Great Statesmen Make Athens Better, or Only Bigger?",
        opens: Opening::Section,
    },
    Division {
        stephanus: "519e",
        depth: 1,
        label: "The True Political Craft, and a Trial Foreseen",
        opens: Opening::Section,
    },
    Division {
        stephanus: "523a",
        depth: 1,
        label: "The Myth of Judgment",
        opens: Opening::Section,
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_three_conversations_slugged_by_interlocutor() {
        let conversations: Vec<String> = DIALOGUE
            .nodes()
            .into_iter()
            .filter(|n| n.depth == 0)
            .map(|n| n.slug)
            .collect();
        assert_eq!(conversations, ["gorgias", "polus", "callicles"]);
    }

    #[test]
    fn divisions_carry_their_conversation_in_the_filename() {
        let names: Vec<String> = DIALOGUE.nodes().into_iter().map(|n| n.filename).collect();
        assert_eq!(names.len(), 22);
        assert_eq!(names[0], "001_gorgias.md");
        assert_eq!(names[6], "007_polus_rhetoric_as_flattery_not_a_craft.md");
    }
}
