//! Authoritative TOC for Kant's Die Religion innerhalb der Grenzen der bloßen
//! Vernunft (Akademie-Ausgabe Band VI).
//!
//! Each entry: (aa_page, depth, label). Labels keep the print's orthography
//! (Princip, radicale, Abtheilung, Pfaffenthum, …). `aa_page` is the AA page
//! where the section begins. The book itself is the implicit depth-0 root;
//! the title page and the AA editor's apparatus are not content nodes. The
//! three label-only "Allgemeine Anmerkung" nodes take a counter-suffixed slug
//! after the first, since node slugs are unique per book.

struct FlatEntry {
    aa_page: u16,
    depth: u16,
    label: &'static str,
    slug_override: Option<&'static str>,
}

const TOC: &[FlatEntry] = &[
    FlatEntry {
        aa_page: 3,
        depth: 1,
        label: "Vorrede zur ersten Auflage",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 12,
        depth: 1,
        label: "Vorrede zur zweiten Auflage",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 19,
        depth: 1,
        label: "Erstes Stück. Von der Einwohnung des bösen Princips neben dem guten: oder über das radicale Böse in der menschlichen Natur",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 26,
        depth: 2,
        label: "I. Von der ursprünglichen Anlage zum Guten in der menschlichen Natur",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 28,
        depth: 2,
        label: "II. Von dem Hange zum Bösen in der menschlichen Natur",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 32,
        depth: 2,
        label: "III. Der Mensch ist von Natur böse",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 39,
        depth: 2,
        label: "IV. Vom Ursprunge des Bösen in der menschlichen Natur",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 44,
        depth: 2,
        label: "Allgemeine Anmerkung. Von der Wiederherstellung der ursprünglichen Anlage zum Guten in ihre Kraft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 57,
        depth: 1,
        label: "Zweites Stück. Von dem Kampf des guten Princips mit dem bösen um die Herrschaft über den Menschen",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 60,
        depth: 2,
        label: "Erster Abschnitt. Von dem Rechtsanspruche des guten Princips auf die Herrschaft über den Menschen",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 60,
        depth: 3,
        label: "a) Personificirte Idee des guten Princips",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 62,
        depth: 3,
        label: "b) Objective Realität dieser Idee",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 66,
        depth: 3,
        label: "c) Schwierigkeiten gegen die Realität dieser Idee und Auflösung derselben",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 78,
        depth: 2,
        label: "Zweiter Abschnitt. Von dem Rechtsanspruche des bösen Princips auf die Herrschaft über den Menschen und dem Kampf beider Principien mit einander",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 84,
        depth: 2,
        label: "Allgemeine Anmerkung",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 93,
        depth: 1,
        label: "Drittes Stück. Der Sieg des guten Princips über das böse und die Gründung eines Reichs Gottes auf Erden",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 95,
        depth: 2,
        label: "Erste Abtheilung. Philosophische Vorstellung des Sieges des guten Princips unter Gründung eines Reichs Gottes auf Erden",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 95,
        depth: 3,
        label: "I. Von dem ethischen Naturzustande",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 96,
        depth: 3,
        label: "II. Der Mensch soll aus dem ethischen Naturzustande herausgehen, um ein Glied eines ethischen gemeinen Wesens zu werden",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 98,
        depth: 3,
        label: "III. Der Begriff eines ethischen gemeinen Wesens ist der Begriff von einem Volke Gottes unter ethischen Gesetzen",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 100,
        depth: 3,
        label: "IV. Die Idee eines Volks Gottes ist (unter menschlicher Veranstaltung) nicht anders als in der Form einer Kirche auszuführen",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 102,
        depth: 3,
        label: "V. Die Constitution einer jeden Kirche geht allemal von irgend einem historischen (Offenbarungs-)Glauben aus, den man den Kirchenglauben nennen kann, und dieser wird am besten auf eine heilige Schrift gegründet",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 109,
        depth: 3,
        label: "VI. Der Kirchenglaube hat zu seinem höchsten Ausleger den reinen Religionsglauben",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 115,
        depth: 3,
        label: "VII. Der allmählige Übergang des Kirchenglaubens zur Alleinherrschaft des reinen Religionsglaubens ist die Annäherung des Reichs Gottes",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 124,
        depth: 2,
        label: "Zweite Abtheilung. Historische Vorstellung der allmähligen Gründung der Herrschaft des guten Princips auf Erden",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 137,
        depth: 2,
        label: "Allgemeine Anmerkung",
        slug_override: Some("allgemeine_anmerkung_2"),
    },
    FlatEntry {
        aa_page: 151,
        depth: 1,
        label: "Viertes Stück. Vom Dienst und Afterdienst unter der Herrschaft des guten Princips, oder Von Religion und Pfaffenthum",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 153,
        depth: 2,
        label: "Erster Theil. Vom Dienst Gottes in einer Religion überhaupt",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 157,
        depth: 3,
        label: "Des ersten Theils erster Abschnitt. Die christliche Religion als natürliche Religion",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 163,
        depth: 3,
        label: "Zweiter Abschnitt. Die christliche Religion als gelehrte Religion",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 167,
        depth: 2,
        label: "Zweiter Theil. Vom Afterdienst Gottes in einer statutarischen Religion",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 168,
        depth: 3,
        label: "§ 1. Vom allgemeinen subjectiven Grunde des Religionswahnes",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 170,
        depth: 3,
        label: "§ 2. Das dem Religionswahne entgegengesetzte moralische Princip der Religion",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 175,
        depth: 3,
        label: "§ 3. Vom Pfaffenthum als einem Regiment im Afterdienst des guten Princips",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 185,
        depth: 3,
        label: "§ 4. Vom Leitfaden des Gewissens in Glaubenssachen",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 190,
        depth: 2,
        label: "Allgemeine Anmerkung",
        slug_override: Some("allgemeine_anmerkung_3"),
    },
];

/// Return the flat TOC entries in document order for content assignment.
pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    TOC.iter()
        .enumerate()
        .map(|(i, e)| {
            (
                i,
                Some(e.aa_page.to_string()),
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
    fn test_flat_entry_count() {
        let flat = flat_toc_entries();
        assert_eq!(flat.len(), 36);
        assert_eq!(flat[0].3, "Vorrede zur ersten Auflage");
        assert_eq!(flat.last().unwrap().3, "Allgemeine Anmerkung");
    }

    #[test]
    fn test_node_slugs_unique() {
        let slugs: std::collections::HashSet<String> = flat_toc_entries()
            .iter()
            .map(|e| {
                e.4.map(str::to_string)
                    .unwrap_or_else(|| super::super::filenames::slugify(e.3))
            })
            .collect();
        assert_eq!(slugs.len(), toc_len());
    }

    #[test]
    fn test_pages_non_decreasing_and_depths_form_a_tree() {
        for pair in TOC.windows(2) {
            assert!(pair[0].aa_page <= pair[1].aa_page);
            assert!(pair[1].depth <= pair[0].depth + 1);
        }
        assert_eq!(TOC[0].depth, 1);
    }
}
