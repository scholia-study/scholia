//! Canonical data for plato36 — Plato's *Laws* (Νόμοι) in John Burnet's critical
//! text, with an English translation edition locked 1:1 to it. The twelve books are
//! the work's own; the divisions inside them and their titles are Scholia's.
//!
//! The work is published in stages: later books are appended to [`TOC`], and the
//! descriptions say which are there.

use crate::staged::{Dialogue, Division, Opening};

pub const DIALOGUE: Dialogue = Dialogue {
    corpus: "plato36",
    tei_file: "tlg0059.tlg034.perseus-grc2.xml",
    slug: "laws",
    title_grc: "Νόμοι",
    title_en: "Laws",
    original_year: -350,
    volume: "V",
    volume_year: "1907",
    source: SOURCE,
    about: ABOUT,
    about_en: ABOUT_EN,
    toc: TOC,
};

const SOURCE: &str = "Greek text of John Burnet's Platonis Opera, Tomus V (Oxford: Clarendon Press, 1907). The \
words and the Stephanus pagination are Burnet's; the transcription was taken from the \
Perseus Digital Library's canonical-greekLit corpus, and the markup, divisions and apparatus \
of this edition are Scholia's own.";

const ABOUT: &str = "Plato's Laws (Νόμοι) in the Greek text constituted by John Burnet for the Oxford \
Classical Texts, 1907. Burnet's editorial brackets are kept: ⟨ ⟩ marks what he supplied, [ ] \
what he judged interpolated.\n\nThis edition so far holds Books I to VI of the twelve. The \
others will follow.\n\nThe division into twelve books comes down with the text. The divisions \
inside each book, and their English titles, are Scholia's. Burnet prints no such \
divisions and none are transmitted with the text; they are offered as an aid to navigation, \
not as part of the work.\n\nBurnet's text is in the public domain. Only the divisions and \
their titles are licensed CC BY-NC-ND 4.0. Transcription credit to the Perseus Digital \
Library, Tufts University.\n\nThe digital edition on Scholia is a community-driven project; \
corrections are welcome.";

const ABOUT_EN: &str = "An English reading translation of Plato's Laws, prepared from the Greek text of Burnet's \
Platonis Opera, Tomus V (Oxford, 1907).\n\nThis edition so far holds Books I to VI of the \
twelve. The others will follow.\n\nThe divisions inside each book and their titles are \
Scholia's.\n\nThis translation is Scholia's own work, licensed CC BY-NC-ND 4.0. A community \
project published by Scholia Sodalitas; corrections are welcome.";

pub const TOC: &[Division] = &[
    Division {
        stephanus: "624a",
        depth: 0,
        label: "Book I",
        opens: Opening::Section,
    },
    Division {
        stephanus: "624a",
        depth: 1,
        label: "On the Road to the Cave of Zeus",
        opens: Opening::Section,
    },
    Division {
        stephanus: "625c",
        depth: 1,
        label: "Every City at War",
        opens: Opening::Speech("ταῦτ’ εἴη. καί μοι λέγε"),
    },
    Division {
        stephanus: "626b",
        depth: 1,
        label: "Victory over Oneself",
        opens: Opening::Speech("καλῶς γε, ὦ ξένε, φαίνῃ"),
    },
    Division {
        stephanus: "627c",
        depth: 1,
        label: "The Judge of a Divided Family",
        opens: Opening::Speech("ἔχε δή. καὶ τόδε"),
    },
    Division {
        stephanus: "628e",
        depth: 1,
        label: "Tyrtaeus and the Two Kinds of War",
        opens: Opening::Speech("φαίνεται μέν πως ὁ λόγος οὗτος"),
    },
    Division {
        stephanus: "630d",
        depth: 1,
        label: "The Whole of Virtue",
        opens: Opening::Speech("ὦ ξένε, τὸν νομοθέτην ἡμῶν"),
    },
    Division {
        stephanus: "632d",
        depth: 1,
        label: "Courage against Pleasure",
        opens: Opening::Speech("πῶς οὖν, ὦ ξένε, λέγειν χρὴ"),
    },
    Division {
        stephanus: "634c",
        depth: 1,
        label: "Criticizing the Laws",
        opens: Opening::Speech("ὦ ἄριστοι ξένων"),
    },
    Division {
        stephanus: "635e",
        depth: 1,
        label: "Gymnasia, Common Meals and Pleasure",
        opens: Opening::Speech("ἀλλ’ εἰ τὸ μετὰ ταῦτα"),
    },
    Division {
        stephanus: "637b",
        depth: 1,
        label: "Is Drunkenness to Be Blamed?",
        opens: Opening::Speech("ὦ Λακεδαιμόνιε ξένε, ἐπαινετὰ"),
    },
    Division {
        stephanus: "639a",
        depth: 1,
        label: "A Drinking Party Needs a Sober Ruler",
        opens: Opening::Speech("σκεψώμεθα δή πῃ τῇδε"),
    },
    Division {
        stephanus: "641a",
        depth: 1,
        label: "What Good Is a Drinking Party?",
        opens: Opening::Speech("παντάπασιν τοῦτό γε ἀληθὲς"),
    },
    Division {
        stephanus: "643a",
        depth: 1,
        label: "What Education Is",
        opens: Opening::Speech("τὰ μὲν τοίνυν ὑμέτερα"),
    },
    Division {
        stephanus: "644b",
        depth: 1,
        label: "Puppets of the Gods",
        opens: Opening::Speech("σαφέστερον ἔτι τοίνυν"),
    },
    Division {
        stephanus: "645d",
        depth: 1,
        label: "What Wine Does to Us",
        opens: Opening::Speech("λέγε δή· προσφέροντες"),
    },
    Division {
        stephanus: "646e",
        depth: 1,
        label: "Two Kinds of Fear",
        opens: Opening::Speech("τοῦτ’ αὐτὸ δὴ νῦν"),
    },
    Division {
        stephanus: "649a",
        depth: 1,
        label: "A Test by Wine",
        opens: Opening::Speech("πάλιν δὴ πρὸς τὸν νομοθέτην"),
    },
    Division {
        stephanus: "652a",
        depth: 0,
        label: "Book II",
        opens: Opening::Section,
    },
    Division {
        stephanus: "652a",
        depth: 1,
        label: "Education Begins with Pleasure and Pain",
        opens: Opening::Section,
    },
    Division {
        stephanus: "653c",
        depth: 1,
        label: "The Gods Give Us the Dance",
        opens: Opening::Speech("καλῶς τοίνυν. τούτων γὰρ δὴ"),
    },
    Division {
        stephanus: "654e",
        depth: 1,
        label: "Beautiful Postures and Tunes",
        opens: Opening::Speech("εἶεν· τί δὲ δὴ τὸ καλὸν"),
    },
    Division {
        stephanus: "656c",
        depth: 1,
        label: "Egypt's Unchanging Art",
        opens: Opening::Speech("ὅπου δὴ νόμοι καλῶς"),
    },
    Division {
        stephanus: "657c",
        depth: 1,
        label: "Whose Pleasure Is the Judge?",
        opens: Opening::Speech("ἆρ’ οὖν θαρροῦντες"),
    },
    Division {
        stephanus: "659c",
        depth: 1,
        label: "Songs as Charms for the Soul",
        opens: Opening::Speech("δοκεῖ μοι τρίτον"),
    },
    Division {
        stephanus: "660d",
        depth: 1,
        label: "The Unjust Man Cannot Be Happy",
        opens: Opening::Speech("φέρε δή, συνομολογησώμεθα"),
    },
    Division {
        stephanus: "662b",
        depth: 1,
        label: "The Just Life Is the Most Pleasant",
        opens: Opening::Speech("ὅπως; εἰ θεὸς ἡμῖν"),
    },
    Division {
        stephanus: "664b",
        depth: 1,
        label: "Three Choruses",
        opens: Opening::Speech("τὸ μετὰ τοῦτο τοίνυν ἐμὸν"),
    },
    Division {
        stephanus: "665b",
        depth: 1,
        label: "The Chorus of Dionysus",
        opens: Opening::Speech("πῶς δή; λέγε· μάλα γὰρ ἄτοπος"),
    },
    Division {
        stephanus: "667b",
        depth: 1,
        label: "Imitation Is Judged by Correctness",
        opens: Opening::Speech("οὐκοῦν πρῶτον μὲν δεῖ τόδε"),
    },
    Division {
        stephanus: "669b",
        depth: 1,
        label: "Where Music Goes Wrong",
        opens: Opening::Speech("μὴ τοίνυν ἀπείπωμεν"),
    },
    Division {
        stephanus: "671b",
        depth: 1,
        label: "Laws for the Drinking Party",
        opens: Opening::Speech("οὐκοῦν ἔφαμεν, ὅταν"),
    },
    Division {
        stephanus: "672a",
        depth: 1,
        label: "In Defence of Dionysus",
        opens: Opening::Speech("μὴ τοίνυν ἐκεῖνό γ’ ἔτι"),
    },
    Division {
        stephanus: "672e",
        depth: 1,
        label: "The Two Halves of the Choral Art",
        opens: Opening::Speech("καὶ τὰ μὲν δὴ τῆς χορείας"),
    },
    Division {
        stephanus: "673d",
        depth: 1,
        label: "The Final Word on Drinking",
        opens: Opening::Speech("ἐπὶ τοίνυν τῇ τῆς μέθης"),
    },
    Division {
        stephanus: "676a",
        depth: 0,
        label: "Book III",
        opens: Opening::Section,
    },
    Division {
        stephanus: "676a",
        depth: 1,
        label: "The Survivors of the Flood",
        opens: Opening::Section,
    },
    Division {
        stephanus: "678e",
        depth: 1,
        label: "A Life without War",
        opens: Opening::Speech("καὶ τοίνυν στάσις ἅμα"),
    },
    Division {
        stephanus: "679e",
        depth: 1,
        label: "The Rule of the Household",
        opens: Opening::Speech("λελέχθω δὴ ταῦτα"),
    },
    Division {
        stephanus: "680e",
        depth: 1,
        label: "The First Lawgivers",
        opens: Opening::Speech("μετὰ δὲ ταῦτά γε"),
    },
    Division {
        stephanus: "681d",
        depth: 1,
        label: "The City of Troy",
        opens: Opening::Speech("τρίτον τοίνυν εἴπωμεν"),
    },
    Division {
        stephanus: "682e",
        depth: 1,
        label: "The Three Dorian Kingdoms",
        opens: Opening::Speech("ὅθεν δὴ κατ’ ἀρχὰς"),
    },
    Division {
        stephanus: "684e",
        depth: 1,
        label: "Two of the Three Fail",
        opens: Opening::Speech("πῇ δή ποτε οὖν, ὦ ἄριστοι"),
    },
    Division {
        stephanus: "686c",
        depth: 1,
        label: "What We Should Pray For",
        opens: Opening::Speech("ἆρ’ οὖν, ὦ θαυμάσιε, λελήθαμεν"),
    },
    Division {
        stephanus: "688e",
        depth: 1,
        label: "The Greatest Ignorance",
        opens: Opening::Speech("φαμὲν δή νυν"),
    },
    Division {
        stephanus: "690a",
        depth: 1,
        label: "Seven Claims to Rule",
        opens: Opening::Speech("εἶεν· ἀξιώματα"),
    },
    Division {
        stephanus: "691b",
        depth: 1,
        label: "How Sparta Was Saved",
        opens: Opening::Speech("εἶεν· τί δὴ τὸν νομοθέτην"),
    },
    Division {
        stephanus: "692d",
        depth: 1,
        label: "The Greeks against Persia",
        opens: Opening::Speech("αἰσχρῶς γοῦν ἠμύναντο"),
    },
    Division {
        stephanus: "693d",
        depth: 1,
        label: "Monarchy and Democracy, Two Mothers",
        opens: Opening::Speech("ἄκουσον δή νυν"),
    },
    Division {
        stephanus: "694c",
        depth: 1,
        label: "The Sons of Cyrus and Darius",
        opens: Opening::Speech("μαντεύομαι δὴ νῦν"),
    },
    Division {
        stephanus: "696b",
        depth: 1,
        label: "Honours and the Ruin of Persia",
        opens: Opening::Speech("πῶς τοῦτο, ὦ ξένε, λέγεις"),
    },
    Division {
        stephanus: "698a",
        depth: 1,
        label: "Athens under Reverence",
        opens: Opening::Speech("τὰ δὲ περὶ τὴν τῆς Ἀττικῆς"),
    },
    Division {
        stephanus: "700a",
        depth: 1,
        label: "From Music to Lawless Freedom",
        opens: Opening::Speech("λέγεις εὖ· πειρῶ"),
    },
    Division {
        stephanus: "701d",
        depth: 1,
        label: "Clinias Has a City to Found",
        opens: Opening::Speech("ταῦτα τοίνυν εἴρηται"),
    },
    Division {
        stephanus: "704a",
        depth: 0,
        label: "Book IV",
        opens: Opening::Section,
    },
    Division {
        stephanus: "704a",
        depth: 1,
        label: "A City Eighty Stades from the Sea",
        opens: Opening::Section,
    },
    Division {
        stephanus: "705d",
        depth: 1,
        label: "Ships Teach Soldiers to Run",
        opens: Opening::Speech("ὦ δαιμόνιε, φύλαττέ με"),
    },
    Division {
        stephanus: "707e",
        depth: 1,
        label: "Who Are the Settlers?",
        opens: Opening::Speech("λέγε δὴ τοίνυν τὸ τούτοις"),
    },
    Division {
        stephanus: "708e",
        depth: 1,
        label: "God, Chance and Craft",
        opens: Opening::Speech("ὠγαθέ, ἔοικα περὶ νομοθετῶν"),
    },
    Division {
        stephanus: "709d",
        depth: 1,
        label: "A City with a Young Tyrant",
        opens: Opening::Speech("φέρε δή, νομοθέτα"),
    },
    Division {
        stephanus: "711c",
        depth: 1,
        label: "When Power Meets Wisdom",
        opens: Opening::Speech("μηδεὶς ἡμᾶς πειθέτω"),
    },
    Division {
        stephanus: "712b",
        depth: 1,
        label: "Which Constitution?",
        opens: Opening::Speech("θεὸν δὴ πρὸς τὴν τῆς πόλεως"),
    },
    Division {
        stephanus: "713a",
        depth: 1,
        label: "The Age of Cronus",
        opens: Opening::Speech("πάνυ μὲν οὖν. τῶν γὰρ δὴ πόλεων"),
    },
    Division {
        stephanus: "714b",
        depth: 1,
        label: "Rulers as Servants of the Laws",
        opens: Opening::Speech("ἐννοεῖς οὖν ὅτι νόμων"),
    },
    Division {
        stephanus: "715e",
        depth: 1,
        label: "God Is the Measure of All Things",
        opens: Opening::Speech("τί δὴ τὸ μετὰ ταῦτα"),
    },
    Division {
        stephanus: "718c",
        depth: 1,
        label: "The Steep Road to Virtue",
        opens: Opening::Speech("βουλοίμην ἂν αὐτοὺς"),
    },
    Division {
        stephanus: "719a",
        depth: 1,
        label: "The Poet Speaks to the Lawgiver",
        opens: Opening::Speech("λέγωμεν δὴ τῷ νομοθέτῃ"),
    },
    Division {
        stephanus: "719e",
        depth: 1,
        label: "Two Kinds of Doctor",
        opens: Opening::Speech("πότερον οὖν ἡμῖν"),
    },
    Division {
        stephanus: "720e",
        depth: 1,
        label: "The Marriage Law, Single and Double",
        opens: Opening::Speech("φέρε δὴ πρὸς θεῶν"),
    },
    Division {
        stephanus: "722a",
        depth: 1,
        label: "Every Law Needs a Preamble",
        opens: Opening::Speech("τὸ μὲν οὖν περὶ πολλῶν"),
    },
    Division {
        stephanus: "723d",
        depth: 1,
        label: "Back to the Beginning",
        opens: Opening::Speech("ἀληθέστατα δοκεῖς μοι"),
    },
    Division {
        stephanus: "726a",
        depth: 0,
        label: "Book V",
        opens: Opening::Section,
    },
    Division {
        stephanus: "726a",
        depth: 1,
        label: "Honouring the Soul",
        opens: Opening::Section,
    },
    Division {
        stephanus: "728c",
        depth: 1,
        label: "Honouring the Body, Kin and Strangers",
        opens: Opening::Sentence("ψυχῆς οὖν ἀνθρώπῳ"),
    },
    Division {
        stephanus: "730b",
        depth: 1,
        label: "Truth, Justice and Gentle Anger",
        opens: Opening::Sentence("τὰ μὲν οὖν περὶ γονέας"),
    },
    Division {
        stephanus: "731d",
        depth: 1,
        label: "Excessive Love of Self",
        opens: Opening::Sentence("πάντων δὲ μέγιστον κακῶν"),
    },
    Division {
        stephanus: "732d",
        depth: 1,
        label: "The Best Life Is the Most Pleasant",
        opens: Opening::Sentence("νῦν οὖν δὴ περὶ μὲν"),
    },
    Division {
        stephanus: "734e",
        depth: 1,
        label: "Purifying the City",
        opens: Opening::Sentence("καὶ τὸ μὲν προοίμιον"),
    },
    Division {
        stephanus: "736c",
        depth: 1,
        label: "Sharing Out the Land without a Quarrel",
        opens: Opening::Sentence("τόδε δὲ μὴ λανθανέτω"),
    },
    Division {
        stephanus: "737c",
        depth: 1,
        label: "Five Thousand and Forty Households",
        opens: Opening::Sentence("τίς οὖν δὴ τρόπος"),
    },
    Division {
        stephanus: "739a",
        depth: 1,
        label: "The Best City and the Second Best",
        opens: Opening::Sentence("ἡ δὴ τὸ μετὰ τοῦτο φορά"),
    },
    Division {
        stephanus: "739e",
        depth: 1,
        label: "The Lots Must Never Change",
        opens: Opening::Sentence("νειμάσθων μὲν δὴ"),
    },
    Division {
        stephanus: "741e",
        depth: 1,
        label: "No Gold and No Great Wealth",
        opens: Opening::Sentence("πρὸς τούτοις δ’ ἔτι νόμος"),
    },
    Division {
        stephanus: "744a",
        depth: 1,
        label: "Four Property Classes",
        opens: Opening::Sentence("ὁ δὴ λαχὼν κεκτήσθω"),
    },
    Division {
        stephanus: "745b",
        depth: 1,
        label: "The Land in Twelve Parts",
        opens: Opening::Sentence("τὸ δὴ μετὰ τοῦτο πρῶτον"),
    },
    Division {
        stephanus: "745e",
        depth: 1,
        label: "If It Cannot All Be Done",
        opens: Opening::Sentence("ἐννοεῖν δὲ ἡμᾶς"),
    },
    Division {
        stephanus: "746d",
        depth: 1,
        label: "The Power of Number",
        opens: Opening::Sentence("νῦν δὴ τοῦτ’ αὐτὸ"),
    },
    Division {
        stephanus: "751a",
        depth: 0,
        label: "Book VI",
        opens: Opening::Section,
    },
    Division {
        stephanus: "751a",
        depth: 1,
        label: "Choosing the First Officials",
        opens: Opening::Section,
    },
    Division {
        stephanus: "752d",
        depth: 1,
        label: "The Guardians of the Laws",
        opens: Opening::Speech("ἴδωμεν τοίνυν πρὸς τοῦτο"),
    },
    Division {
        stephanus: "753d",
        depth: 1,
        label: "A Child of Cnossos",
        opens: Opening::Sentence("τίνες οὖν, ὦ Κλεινία"),
    },
    Division {
        stephanus: "755b",
        depth: 1,
        label: "Generals and Cavalry Commanders",
        opens: Opening::Sentence("τὰ μὲν οὖν περὶ τῶν νομοφυλάκων"),
    },
    Division {
        stephanus: "756b",
        depth: 1,
        label: "The Council of Three Hundred and Sixty",
        opens: Opening::Sentence("βουλὴν δὲ εἶναι"),
    },
    Division {
        stephanus: "756e",
        depth: 1,
        label: "Two Kinds of Equality",
        opens: Opening::Sentence("ἡ μὲν αἵρεσις"),
    },
    Division {
        stephanus: "758a",
        depth: 1,
        label: "The Watch by Day and by Night",
        opens: Opening::Sentence("ταῦτα οὕτως διὰ ταῦτα"),
    },
    Division {
        stephanus: "758d",
        depth: 1,
        label: "Priests, Interpreters and Treasurers",
        opens: Opening::Sentence("καὶ τὰ μὲν κατὰ πόλιν"),
    },
    Division {
        stephanus: "760a",
        depth: 1,
        label: "The Country Wardens",
        opens: Opening::Sentence("ἀφρούρητον δὲ δὴ"),
    },
    Division {
        stephanus: "761d",
        depth: 1,
        label: "Whoever Would Rule Must First Serve",
        opens: Opening::Sentence("ταῦτα μὲν οὖν καὶ τὰ τοιαῦτα"),
    },
    Division {
        stephanus: "763c",
        depth: 1,
        label: "The City and Market Wardens",
        opens: Opening::Sentence("τὸ δὲ μετὰ τοῦτο ἀρχόντων"),
    },
    Division {
        stephanus: "764c",
        depth: 1,
        label: "Judges of Music and of the Games",
        opens: Opening::Sentence("μουσικῆς δὲ τὸ μετὰ τοῦτο"),
    },
    Division {
        stephanus: "765d",
        depth: 1,
        label: "The Overseer of Education",
        opens: Opening::Sentence("λοιπὸς δὲ ἄρχων"),
    },
    Division {
        stephanus: "766d",
        depth: 1,
        label: "The Courts",
        opens: Opening::Sentence("πᾶσα δὲ δήπου πόλις"),
    },
    Division {
        stephanus: "769a",
        depth: 1,
        label: "A Painting Never Finished",
        opens: Opening::Speech("οἶσθ’ ὅτι καθάπερ ζωγράφων"),
    },
    Division {
        stephanus: "770b",
        depth: 1,
        label: "What the Guardians Must Look To",
        opens: Opening::Speech("λέγωμεν δὴ πρὸς αὐτούς"),
    },
    Division {
        stephanus: "771a",
        depth: 1,
        label: "Festivals and the Sacred Number",
        opens: Opening::Sentence("ἀρχὴ δὲ ἔστω"),
    },
    Division {
        stephanus: "772d",
        depth: 1,
        label: "Whom to Marry",
        opens: Opening::Sentence("ὁπότε τις οὖν"),
    },
    Division {
        stephanus: "773e",
        depth: 1,
        label: "Those Who Will Not Marry",
        opens: Opening::Sentence("περὶ γάμων δὴ ταῦτ’"),
    },
    Division {
        stephanus: "774e",
        depth: 1,
        label: "Weddings and the New Household",
        opens: Opening::Sentence("ὅσα δὲ προτέλεια"),
    },
    Division {
        stephanus: "776b",
        depth: 1,
        label: "The Difficulty of Owning Slaves",
        opens: Opening::Sentence("κτήματα δὲ τὸ μετὰ"),
    },
    Division {
        stephanus: "778a",
        depth: 1,
        label: "Temples, Houses and No City Walls",
        opens: Opening::Speech("οὐκοῦν ὅτε τις οἰκέταις"),
    },
    Division {
        stephanus: "779d",
        depth: 1,
        label: "Common Meals for Women Too",
        opens: Opening::Speech("γάμοι μὲν τοίνυν ἡμῖν"),
    },
    Division {
        stephanus: "781d",
        depth: 1,
        label: "The Three Needs of Mankind",
        opens: Opening::Speech("ἀκούωμεν δή. θαυμάσητε"),
    },
    Division {
        stephanus: "783d",
        depth: 1,
        label: "Having Children for the City",
        opens: Opening::Speech("καλῶς. ἔλθωμεν"),
    },
];
