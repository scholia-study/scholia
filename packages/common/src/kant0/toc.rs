//! Authoritative TOC for the first edition (A, 1781) of Kant's Kritik der
//! reinen Vernunft, transcribed from the Deutsches Textarchiv.
//!
//! Each entry: (A page, depth, label). The page is the A page the node opens
//! on — Roman in the front matter, `None` for the unnumbered title and
//! dedication pages. Granularity and label style follow `kant1` (the B
//! edition) wherever A has the same section; the labels are in kant1's
//! orthography, not the printed one. Sections only A has (the dedication's
//! title page, the Preface) get their own nodes; A's finer subdivisions
//! below those (the Critik of each paralogism, the antinomy remarks) are `##`
//! headings inside their node. The book itself
//! is the implicit depth-0 root.

struct FlatEntry {
    page: Option<&'static str>,
    depth: u16,
    label: &'static str,
    slug_override: Option<&'static str>,
}

const fn node(page: Option<&'static str>, depth: u16, label: &'static str) -> FlatEntry {
    FlatEntry {
        page,
        depth,
        label,
        slug_override: None,
    }
}

const TOC: &[FlatEntry] = &[
    node(None, 1, "Titelblatt"),
    node(None, 1, "Zueignung"),
    node(Some("VII"), 1, "Vorrede zur ersten Auflage"),
    node(Some("1"), 1, "Einleitung"),
    node(Some("1"), 2, "I. Idee der Transscendental-Philosophie"),
    node(
        Some("13"),
        2,
        "II. Eintheilung der Transscendental-Philosophie",
    ),
    node(Some("17"), 1, "I. Transscendentale Elementarlehre"),
    node(Some("19"), 2, "Erster Theil. Die transscendentale Ästhetik"),
    node(Some("22"), 3, "1. Abschnitt. Von dem Raume"),
    node(Some("30"), 3, "2. Abschnitt. Von der Zeit"),
    node(
        Some("41"),
        3,
        "Allgemeine Anmerkungen zur transscendentalen Ästhetik",
    ),
    node(Some("50"), 2, "Zweiter Theil. Die transscendentale Logik"),
    node(
        Some("50"),
        3,
        "Einleitung. Idee einer transscendentalen Logik",
    ),
    node(Some("50"), 4, "I. Von der Logik überhaupt"),
    node(Some("55"), 4, "II. Von der transscendentalen Logik"),
    node(
        Some("57"),
        4,
        "III. Von der Eintheilung der allgemeinen Logik in Analytik und Dialektik",
    ),
    node(
        Some("62"),
        4,
        "IV. Von der Eintheilung der transscendentalen Logik in die transscendentale Analytik und Dialektik",
    ),
    node(
        Some("64"),
        3,
        "Erste Abtheilung. Die transscendentale Analytik",
    ),
    node(Some("65"), 4, "Erstes Buch. Die Analytik der Begriffe"),
    node(
        Some("66"),
        5,
        "1. Hauptstück. Von dem Leitfaden der Entdeckung aller reinen Verstandesbegriffe",
    ),
    node(
        Some("67"),
        6,
        "1. Abschnitt. Von dem logischen Verstandesgebrauche überhaupt",
    ),
    node(
        Some("70"),
        6,
        "2. Abschnitt. Von der logischen Function des Verstandes in Urtheilen",
    ),
    node(
        Some("76"),
        6,
        "3. Abschnitt. Von den reinen Verstandesbegriffen oder Kategorien",
    ),
    node(
        Some("84"),
        5,
        "2. Hauptstück. Von der Deduction der reinen Verstandesbegriffe",
    ),
    node(
        Some("84"),
        6,
        "1. Abschnitt. Von den Principien einer transscendentalen Deduction überhaupt",
    ),
    node(
        Some("92"),
        6,
        "Übergang zur transscendentalen Deduction der Kategorien",
    ),
    node(
        Some("95"),
        6,
        "2. Abschnitt. Von den Gründen _a priori_ zur Möglichkeit der Erfahrung",
    ),
    node(Some("98"), 7, "Vorläufige Erinnerung"),
    node(
        Some("98"),
        7,
        "1. Von der Synthesis der Apprehension in der Anschauung",
    ),
    node(
        Some("100"),
        7,
        "2. Von der Synthesis der Reproduction in der Einbildung",
    ),
    node(
        Some("103"),
        7,
        "3. Von der Synthesis der Recognition im Begriffe",
    ),
    node(
        Some("110"),
        7,
        "4. Vorläufige Erklärung der Möglichkeit der Kategorien, als Erkenntnissen _a priori_",
    ),
    node(
        Some("115"),
        6,
        "3. Abschnitt. Von dem Verhältnisse des Verstandes zu Gegenständen überhaupt und der Möglichkeit diese _a priori_ zu erkennen",
    ),
    node(
        Some("128"),
        6,
        "Summarische Vorstellung der Richtigkeit und einzigen Möglichkeit dieser Deduction der reinen Verstandesbegriffe",
    ),
    node(Some("130"), 4, "Zweites Buch. Die Analytik der Grundsätze"),
    node(
        Some("132"),
        5,
        "Einleitung. Von der transscendentalen Urtheilskraft überhaupt",
    ),
    node(
        Some("137"),
        5,
        "1. Hauptstück. Von dem Schematismus der reinen Verstandesbegriffe",
    ),
    node(
        Some("148"),
        5,
        "2. Hauptstück. System aller Grundsätze des reinen Verstandes",
    ),
    node(
        Some("150"),
        6,
        "1. Abschnitt. Von dem obersten Grundsatze aller analytischen Urtheile",
    ),
    node(
        Some("154"),
        6,
        "2. Abschnitt. Von dem obersten Grundsatze aller synthetischen Urtheile",
    ),
    node(
        Some("158"),
        6,
        "3. Abschnitt. Systematische Vorstellung aller synthetischen Grundsätze desselben",
    ),
    node(Some("162"), 7, "1. Axiome der Anschauung"),
    node(Some("166"), 7, "2. Anticipationen der Wahrnehmung"),
    node(Some("176"), 7, "3. Analogien der Erfahrung"),
    node(
        Some("182"),
        8,
        "Erste Analogie. Grundsatz der Beharrlichkeit",
    ),
    node(Some("189"), 8, "Zweite Analogie. Grundsatz der Erzeugung"),
    node(
        Some("211"),
        8,
        "Dritte Analogie. Grundsatz der Gemeinschaft",
    ),
    node(
        Some("218"),
        7,
        "4. Die Postulate des empirischen Denkens überhaupt",
    ),
    node(
        Some("235"),
        5,
        "3. Hauptstück. Von dem Grunde der Unterscheidung aller Gegenstände überhaupt in Phaenomena und Noumena",
    ),
    node(
        Some("260"),
        5,
        "Anhang. Von der Amphibolie der Reflexionsbegriffe",
    ),
    node(
        Some("293"),
        3,
        "Zweite Abtheilung. Die transscendentale Dialektik",
    ),
    FlatEntry {
        page: Some("293"),
        depth: 4,
        label: "Einleitung",
        slug_override: Some("einleitung-dialektik"),
    },
    node(Some("293"), 5, "I. Vom transscendentalen Schein"),
    node(
        Some("298"),
        5,
        "II. Von der reinen Vernunft als dem Sitze des transscendentalen Scheins",
    ),
    node(Some("298"), 6, "A. Von der Vernunft überhaupt"),
    node(Some("303"), 6, "B. Vom logischen Gebrauche der Vernunft"),
    node(Some("305"), 6, "C. Von dem reinen Gebrauche der Vernunft"),
    node(
        Some("310"),
        4,
        "Erstes Buch. Von den Begriffen der reinen Vernunft",
    ),
    node(Some("312"), 5, "1. Abschnitt. Von den Ideen überhaupt"),
    node(
        Some("321"),
        5,
        "2. Abschnitt. Von den transscendentalen Ideen",
    ),
    node(
        Some("333"),
        5,
        "3. Abschnitt. System der transscendentalen Ideen",
    ),
    node(
        Some("338"),
        4,
        "Zweites Buch. Von den dialektischen Schlüssen der reinen Vernunft",
    ),
    node(
        Some("341"),
        5,
        "1. Hauptstück. Von den Paralogismen der reinen Vernunft",
    ),
    node(Some("348"), 6, "Erster Paralogism der Substantialität"),
    node(Some("351"), 6, "Zweiter Paralogism der Simplicität"),
    node(Some("361"), 6, "Dritter Paralogism der Persönlichkeit"),
    node(
        Some("366"),
        6,
        "Vierter Paralogism der Idealität (des äußeren Verhältnisses)",
    ),
    node(
        Some("381"),
        6,
        "Betrachtung über die Summe der reinen Seelenlehre, zufolge dieser Paralogismen",
    ),
    node(
        Some("405"),
        5,
        "2. Hauptstück. Die Antinomie der reinen Vernunft",
    ),
    node(
        Some("408"),
        6,
        "1. Abschnitt. System der kosmologischen Ideen",
    ),
    node(
        Some("420"),
        6,
        "2. Abschnitt. Antithetik der reinen Vernunft",
    ),
    node(Some("426"), 7, "Erste Antinomie"),
    node(Some("434"), 7, "Zweite Antinomie"),
    node(Some("444"), 7, "Dritte Antinomie"),
    node(Some("452"), 7, "Vierte Antinomie"),
    node(
        Some("462"),
        6,
        "3. Abschnitt. Von dem Interesse der Vernunft bei diesem ihrem Widerstreite",
    ),
    node(
        Some("476"),
        6,
        "4. Abschnitt. Von den transscendentalen Aufgaben der reinen Vernunft, in so fern sie schlechterdings müssen aufgelöset werden können",
    ),
    node(
        Some("485"),
        6,
        "5. Abschnitt. Sceptische Vorstellung der kosmologischen Fragen durch alle vier transscendentale Ideen",
    ),
    node(
        Some("490"),
        6,
        "6. Abschnitt. Der transscendentale Idealismus, als der Schlüssel zu Auflösung der kosmologischen Dialektik",
    ),
    node(
        Some("497"),
        6,
        "7. Abschnitt. Kritische Entscheidung des kosmologischen Streits der Vernunft mit sich selbst",
    ),
    node(
        Some("508"),
        6,
        "8. Abschnitt. Regulatives Princip der reinen Vernunft in Ansehung der kosmologischen Ideen",
    ),
    node(
        Some("515"),
        6,
        "9. Abschnitt. Von dem empirischen Gebrauche des regulativen Princips der Vernunft, in Ansehung aller kosmologischen Ideen",
    ),
    node(
        Some("517"),
        7,
        "I. Auflösung der kosmologischen Idee von der Totalität der Zusammensetzung der Erscheinungen von einem Weltganzen",
    ),
    node(
        Some("523"),
        7,
        "II. Auflösung der kosmologischen Idee von der Totalität der Theilung eines gegebenen Ganzen in der Anschauung",
    ),
    node(
        Some("528"),
        8,
        "Schlußanmerkung zur Auflösung der mathematischtranscendentalen, und Vorerinnerung zur Auflösung der dynamischtranscendentalen Ideen",
    ),
    node(
        Some("532"),
        7,
        "III. Auflösung der kosmologischen Ideen von der Totalität der Ableitung der Weltbegebenheiten aus ihren Ursachen",
    ),
    node(
        Some("538"),
        8,
        "Möglichkeit der Causalität durch Freiheit, in Vereinigung mit dem allgemeinen Gesetze der Naturnothwendigkeit",
    ),
    node(
        Some("542"),
        8,
        "Erläuterung der kosmologischen Idee einer Freiheit in Verbindung mit der allgemeinen Naturnothwendigkeit",
    ),
    node(
        Some("559"),
        7,
        "IV. Auflösung der kosmologischen Idee von der Totalität der Abhängigkeit der Erscheinungen, ihrem Dasein nach überhaupt",
    ),
    node(
        Some("565"),
        7,
        "Schlußanmerkung zur ganzen Antinomie der reinen Vernunft",
    ),
    node(
        Some("567"),
        5,
        "3. Hauptstück. Das Ideal der reinen Vernunft",
    ),
    node(Some("567"), 6, "1. Abschnitt. Von dem Ideal überhaupt"),
    node(
        Some("571"),
        6,
        "2. Abschnitt. Von dem transscendentalen Ideal (Prototypon transscendentale)",
    ),
    node(
        Some("583"),
        6,
        "3. Abschnitt. Von den Beweisgründen der speculativen Vernunft, auf das Dasein eines höchsten Wesens zu schließen",
    ),
    node(
        Some("592"),
        6,
        "4. Abschnitt. Von der Unmöglichkeit eines ontologischen Beweises vom Dasein Gottes",
    ),
    node(
        Some("603"),
        6,
        "5. Abschnitt. Von der Unmöglichkeit eines kosmologischen Beweises vom Dasein Gottes",
    ),
    node(
        Some("614"),
        7,
        "Entdeckung und Erklärung des dialektischen Scheins in allen transscendentalen Beweisen vom Dasein eines nothwendigen Wesens",
    ),
    node(
        Some("620"),
        6,
        "6. Abschnitt. Von der Unmöglichkeit des physikotheologischen Beweises",
    ),
    node(
        Some("631"),
        6,
        "7. Abschnitt. Kritik aller Theologie aus speculativen Principien der Vernunft",
    ),
    node(Some("642"), 4, "Anhang zur transscendentalen Dialektik"),
    node(
        Some("642"),
        5,
        "Von dem regulativen Gebrauch der Ideen der reinen Vernunft",
    ),
    node(
        Some("669"),
        5,
        "Von der Endabsicht der natürlichen Dialektik der menschlichen Vernunft",
    ),
    node(Some("705"), 1, "II. Transscendentale Methodenlehre"),
    node(
        Some("708"),
        2,
        "Erstes Hauptstück. Die Disciplin der reinen Vernunft",
    ),
    node(
        Some("712"),
        3,
        "1. Abschnitt. Die Disciplin der reinen Vernunft im dogmatischen Gebrauche",
    ),
    node(
        Some("738"),
        3,
        "2. Abschnitt. Die Disciplin der reinen Vernunft in Ansehung ihres polemischen Gebrauchs",
    ),
    node(
        Some("758"),
        4,
        "Von der Unmöglichkeit einer skeptischen Befriedigung der mit sich selbst veruneinigten reinen Vernunft",
    ),
    node(
        Some("769"),
        3,
        "3. Abschnitt. Die Disciplin der reinen Vernunft in Ansehung der Hypothesen",
    ),
    node(
        Some("782"),
        3,
        "4. Abschnitt. Die Disciplin der reinen Vernunft in Ansehung ihrer Beweise",
    ),
    node(
        Some("795"),
        2,
        "Zweites Hauptstück. Der Kanon der reinen Vernunft",
    ),
    node(
        Some("797"),
        3,
        "1. Abschnitt. Von dem letzten Zwecke des reinen Gebrauchs unserer Vernunft",
    ),
    node(
        Some("804"),
        3,
        "2. Abschnitt. Von dem Ideal des höchsten Guts als einem Bestimmungsgrunde des letzten Zwecks der reinen Vernunft",
    ),
    node(
        Some("820"),
        3,
        "3. Abschnitt. Vom Meinen, Wissen und Glauben",
    ),
    node(
        Some("832"),
        2,
        "Drittes Hauptstück. Die Architektonik der reinen Vernunft",
    ),
    node(
        Some("852"),
        2,
        "Viertes Hauptstück. Die Geschichte der reinen Vernunft",
    ),
];

pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    TOC.iter()
        .enumerate()
        .map(|(i, e)| {
            (
                i,
                e.page.map(str::to_string),
                e.depth,
                e.label,
                e.slug_override,
            )
        })
        .collect()
}

pub fn toc_len() -> usize {
    TOC.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toc_is_a_strict_tree() {
        let mut previous = 0;
        for e in TOC {
            assert!(e.depth >= 1 && e.depth <= previous + 1, "{}", e.label);
            previous = e.depth;
        }
    }

    #[test]
    fn the_four_antinomies_open_on_their_printed_pages() {
        let flat = flat_toc_entries();
        let pages: Vec<_> = flat
            .iter()
            .filter(|e| e.3.ends_with(" Antinomie"))
            .map(|e| e.1.clone().unwrap())
            .collect();
        assert_eq!(pages, ["426", "434", "444", "452"]);
    }
}
