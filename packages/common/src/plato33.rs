//! Canonical data for plato33 — Plato's *Protagoras* (Πρωταγόρας) in John Burnet's
//! critical text, with an English translation edition locked 1:1 to it. The
//! divisions and their titles are Scholia's.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato33",
    tei_file: "tlg0059.tlg022.perseus-grc2.xml",
    slug: "protagoras",
    title_grc: "Πρωταγόρας",
    title_en: "Protagoras",
    original_year: -385,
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

const ABOUT: &str = "Plato's Protagoras (Πρωταγόρας) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1903. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nSocrates and his friend speak in turn at the opening. From 310a the rest is one long speech by \
Socrates, and Protagoras, Hippocrates and the others are heard only as he reports them, so no \
further speakers' names stand in the text. The divisions, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Protagoras, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus III (Oxford, 1903).\n\nThe divisions and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "309a",
        depth: 0,
        label: "A Friend Stops Socrates",
        opens: Opening::Section,
    },
    Division {
        stephanus: "310a",
        depth: 0,
        label: "Hippocrates before Dawn",
        opens: Opening::Sentence("τῆς γὰρ παρελθούσης νυκτὸς"),
    },
    Division {
        stephanus: "311a",
        depth: 0,
        label: "What Does a Sophist Teach?",
        opens: Opening::Sentence("μετὰ ταῦτα ἀναστάντες"),
    },
    Division {
        stephanus: "313a",
        depth: 0,
        label: "Food for the Soul",
        opens: Opening::Sentence("καὶ ἐγὼ εἶπον μετὰ τοῦτο"),
    },
    Division {
        stephanus: "314c",
        depth: 0,
        label: "At the House of Callias",
        opens: Opening::Sentence("δόξαν ἡμῖν ταῦτα"),
    },
    Division {
        stephanus: "316a",
        depth: 0,
        label: "Protagoras Does Not Hide His Trade",
        opens: Opening::Sentence("ἡμεῖς οὖν ὡς εἰσήλθομεν"),
    },
    Division {
        stephanus: "317e",
        depth: 0,
        label: "What Hippocrates Will Learn",
        opens: Opening::Sentence("ἐπεὶ δὲ πάντες συνεκαθεζόμεθα"),
    },
    Division {
        stephanus: "319a",
        depth: 0,
        label: "Socrates Doubts It Can Be Taught",
        opens: Opening::Sentence("ἦ καλόν, ἦν δ’ ἐγώ"),
    },
    Division {
        stephanus: "320c",
        depth: 0,
        label: "Protagoras: Prometheus and the Gifts of Zeus",
        opens: Opening::Sentence("ἀλλ’, ὦ Σώκρατες, ἔφη, οὐ φθονήσω"),
    },
    Division {
        stephanus: "323c",
        depth: 0,
        label: "Protagoras: Why We Punish",
        opens: Opening::Sentence("ὅτι μὲν οὖν πάντ’ ἄνδρα"),
    },
    Division {
        stephanus: "324d",
        depth: 0,
        label: "Protagoras: The Sons of Good Men",
        opens: Opening::Sentence("ἔτι δὴ λοιπὴ ἀπορία"),
    },
    Division {
        stephanus: "328d",
        depth: 0,
        label: "One Small Question",
        opens: Opening::Sentence("Πρωταγόρας μὲν τοσαῦτα"),
    },
    Division {
        stephanus: "329d",
        depth: 0,
        label: "The Parts of Virtue",
        opens: Opening::Sentence("ἀλλὰ ῥᾴδιον τοῦτό γ’"),
    },
    Division {
        stephanus: "333d",
        depth: 0,
        label: "What Is Good for One and Not Another",
        opens: Opening::Sentence("τὸ μὲν οὖν πρῶτον ἐκαλλωπίζετο"),
    },
    Division {
        stephanus: "334c",
        depth: 0,
        label: "Long Answers or Short",
        opens: Opening::Sentence("εἰπόντος οὖν ταῦτα αὐτοῦ"),
    },
    Division {
        stephanus: "338e",
        depth: 0,
        label: "A Poem of Simonides",
        opens: Opening::Sentence("ἤρξατο οὖν ἐρωτᾶν"),
    },
    Division {
        stephanus: "339d",
        depth: 0,
        label: "Prodicus Is Called to Help",
        opens: Opening::Sentence("εἰπὼν οὖν ταῦτα πολλοῖς"),
    },
    Division {
        stephanus: "342a",
        depth: 0,
        label: "The Hidden Wisdom of Sparta",
        opens: Opening::Sentence("ἐγὼ τοίνυν, ἦν δ’ ἐγώ, ἅ γέ"),
    },
    Division {
        stephanus: "343c",
        depth: 0,
        label: "Socrates Reads the Poem",
        opens: Opening::Sentence("ἐπισκεψώμεθα δὴ αὐτὸ κοινῇ"),
    },
    Division {
        stephanus: "347a",
        depth: 0,
        label: "Leaving the Poets Aside",
        opens: Opening::Sentence("καὶ ὁ Ἱππίας, εὖ μέν"),
    },
    Division {
        stephanus: "349d",
        depth: 0,
        label: "Courage and Confidence",
        opens: Opening::Sentence("ἀλλ’ ἐγώ σοι, ἔφη, λέγω"),
    },
    Division {
        stephanus: "351b",
        depth: 0,
        label: "Is Pleasure Good?",
        opens: Opening::Sentence("λέγεις δέ τινας, ἔφην"),
    },
    Division {
        stephanus: "352a",
        depth: 0,
        label: "Can Knowledge Be Overcome?",
        opens: Opening::Sentence("ἆρ’ οὖν, ἦν δ’ ἐγώ, τῇδέ"),
    },
    Division {
        stephanus: "353c",
        depth: 0,
        label: "Overcome by Pleasure",
        opens: Opening::Sentence("πάλιν τοίνυν, ἔφην ἐγώ, εἰ ἔροιντο"),
    },
    Division {
        stephanus: "356c",
        depth: 0,
        label: "The Art of Measurement",
        opens: Opening::Sentence("ὅτε δὴ τοῦτο οὕτως ἔχει"),
    },
    Division {
        stephanus: "358a",
        depth: 0,
        label: "No One Goes Willingly towards the Bad",
        opens: Opening::Sentence("ταῦτα μὲν τοῖς πολλοῖς"),
    },
    Division {
        stephanus: "359a",
        depth: 0,
        label: "Courage Is Knowledge",
        opens: Opening::Sentence("οὕτω δὴ τούτων ὑποκειμένων"),
    },
    Division {
        stephanus: "360e",
        depth: 0,
        label: "Each Ends on the Other's Side",
        opens: Opening::Sentence("οὔτοι, ἦν δ’ ἐγώ"),
    },
];
