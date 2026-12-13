//! Modernized-orthography TOC labels for the Religion. The structural fields
//! are reused verbatim from `toc`; only the labels are modernized
//! (Princip→Prinzip, radicale→radikale, Abtheilung→Abteilung,
//! Pfaffenthum→Pfaffentum, …). Each `md_modernized` file's front-matter label
//! must match its entry here.

use super::toc;

const MODERNIZED_LABELS: &[&str] = &[
    "Vorrede zur ersten Auflage",
    "Vorrede zur zweiten Auflage",
    "Erstes Stück. Von der Einwohnung des bösen Prinzips neben dem guten: oder über das radikale Böse in der menschlichen Natur",
    "I. Von der ursprünglichen Anlage zum Guten in der menschlichen Natur",
    "II. Von dem Hange zum Bösen in der menschlichen Natur",
    "III. Der Mensch ist von Natur böse",
    "IV. Vom Ursprunge des Bösen in der menschlichen Natur",
    "Allgemeine Anmerkung. Von der Wiederherstellung der ursprünglichen Anlage zum Guten in ihre Kraft",
    "Zweites Stück. Von dem Kampf des guten Prinzips mit dem bösen um die Herrschaft über den Menschen",
    "Erster Abschnitt. Von dem Rechtsanspruche des guten Prinzips auf die Herrschaft über den Menschen",
    "a) Personifizierte Idee des guten Prinzips",
    "b) Objektive Realität dieser Idee",
    "c) Schwierigkeiten gegen die Realität dieser Idee und Auflösung derselben",
    "Zweiter Abschnitt. Von dem Rechtsanspruche des bösen Prinzips auf die Herrschaft über den Menschen und dem Kampf beider Prinzipien miteinander",
    "Allgemeine Anmerkung",
    "Drittes Stück. Der Sieg des guten Prinzips über das böse und die Gründung eines Reichs Gottes auf Erden",
    "Erste Abteilung. Philosophische Vorstellung des Sieges des guten Prinzips unter Gründung eines Reichs Gottes auf Erden",
    "I. Von dem ethischen Naturzustande",
    "II. Der Mensch soll aus dem ethischen Naturzustande herausgehen, um ein Glied eines ethischen gemeinen Wesens zu werden",
    "III. Der Begriff eines ethischen gemeinen Wesens ist der Begriff von einem Volke Gottes unter ethischen Gesetzen",
    "IV. Die Idee eines Volks Gottes ist (unter menschlicher Veranstaltung) nicht anders als in der Form einer Kirche auszuführen",
    "V. Die Konstitution einer jeden Kirche geht allemal von irgendeinem historischen (Offenbarungs-)Glauben aus, den man den Kirchenglauben nennen kann, und dieser wird am besten auf eine heilige Schrift gegründet",
    "VI. Der Kirchenglaube hat zu seinem höchsten Ausleger den reinen Religionsglauben",
    "VII. Der allmähliche Übergang des Kirchenglaubens zur Alleinherrschaft des reinen Religionsglaubens ist die Annäherung des Reichs Gottes",
    "Zweite Abteilung. Historische Vorstellung der allmählichen Gründung der Herrschaft des guten Prinzips auf Erden",
    "Allgemeine Anmerkung",
    "Viertes Stück. Vom Dienst und Afterdienst unter der Herrschaft des guten Prinzips, oder Von Religion und Pfaffentum",
    "Erster Teil. Vom Dienst Gottes in einer Religion überhaupt",
    "Des ersten Teils erster Abschnitt. Die christliche Religion als natürliche Religion",
    "Zweiter Abschnitt. Die christliche Religion als gelehrte Religion",
    "Zweiter Teil. Vom Afterdienst Gottes in einer statutarischen Religion",
    "§ 1. Vom allgemeinen subjektiven Grunde des Religionswahnes",
    "§ 2. Das dem Religionswahne entgegengesetzte moralische Prinzip der Religion",
    "§ 3. Vom Pfaffentum als einem Regiment im Afterdienst des guten Prinzips",
    "§ 4. Vom Leitfaden des Gewissens in Glaubenssachen",
    "Allgemeine Anmerkung",
];

/// Flat TOC entries with modernized labels, reusing `toc`'s structural fields.
pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    toc::flat_toc_entries()
        .into_iter()
        .map(|(idx, aa_page, depth, _label, slug_override)| {
            (idx, aa_page, depth, MODERNIZED_LABELS[idx], slug_override)
        })
        .collect()
}

pub fn toc_len() -> usize {
    MODERNIZED_LABELS.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_label_count_matches_toc() {
        assert_eq!(toc_len(), toc::toc_len());
    }
}
