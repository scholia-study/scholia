// ---------------------------------------------------------------------------
// Modernized-orthography TOC labels for Kritik der praktischen Vernunft
// ---------------------------------------------------------------------------
//
// The structural fields (aa_page, depth, slug_override) are reused verbatim from
// `toc`; only the labels are modernized (Theil→Teil, Urtheilskraft→Urteilskraft,
// Befugniß→Befugnis, Erkenntniß→Erkenntnis, Beschluß→Beschluss,
// speculativ→spekulativ, Deduction→Deduktion).
//
// The body modernization pass (`md_modernized/`) must follow the same choices so
// each file's front-matter label matches its entry here.

use super::toc;

/// Modernized labels, one per `toc` entry, in document order.
const MODERNIZED_LABELS: &[&str] = &[
    "Vorrede",
    "Einleitung. Von der Idee einer Kritik der praktischen Vernunft",
    "Erster Teil. Elementarlehre der reinen praktischen Vernunft",
    "Erstes Buch. Die Analytik der reinen praktischen Vernunft",
    "Erstes Hauptstück. Von den Grundsätzen der reinen praktischen Vernunft",
    "§ 1. Erklärung",
    "§ 2. Lehrsatz I",
    "§ 3. Lehrsatz II",
    "§ 4. Lehrsatz III",
    "§ 5. Aufgabe I",
    "§ 6. Aufgabe II",
    "§ 7. Grundgesetz der reinen praktischen Vernunft",
    "§ 8. Lehrsatz IV",
    "I. Von der Deduktion der Grundsätze der reinen praktischen Vernunft",
    "II. Von der Befugnis der reinen Vernunft im praktischen Gebrauche zu einer Erweiterung, die ihr im spekulativen für sich nicht möglich ist",
    "Zweites Hauptstück. Von dem Begriffe eines Gegenstandes der reinen praktischen Vernunft",
    "Von der Typik der reinen praktischen Urteilskraft",
    "Drittes Hauptstück. Von den Triebfedern der reinen praktischen Vernunft",
    "Kritische Beleuchtung der Analytik der reinen praktischen Vernunft",
    "Zweites Buch. Dialektik der reinen praktischen Vernunft",
    "Erstes Hauptstück. Von einer Dialektik der reinen praktischen Vernunft überhaupt",
    "Zweites Hauptstück. Von der Dialektik der reinen Vernunft in Bestimmung des Begriffs vom höchsten Gut",
    "I. Die Antinomie der praktischen Vernunft",
    "II. Kritische Aufhebung der Antinomie der praktischen Vernunft",
    "III. Von dem Primat der reinen praktischen Vernunft in ihrer Verbindung mit der spekulativen",
    "IV. Die Unsterblichkeit der Seele, als ein Postulat der reinen praktischen Vernunft",
    "V. Das Dasein Gottes, als ein Postulat der reinen praktischen Vernunft",
    "VI. Über die Postulate der reinen praktischen Vernunft überhaupt",
    "VII. Wie eine Erweiterung der reinen Vernunft in praktischer Absicht, ohne damit ihr Erkenntnis als spekulativ zugleich zu erweitern, zu denken möglich sei?",
    "VIII. Vom Fürwahrhalten aus einem Bedürfnisse der reinen Vernunft",
    "IX. Von der der praktischen Bestimmung des Menschen weislich angemessenen Proportion seiner Erkenntnisvermögen",
    "Zweiter Teil. Methodenlehre der reinen praktischen Vernunft",
    "Beschluss",
];

/// Flat TOC entries with modernized labels, reusing `toc`'s structural fields.
/// Each entry: (index, aa_page, depth, modernized_label, slug_override).
pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    toc::flat_toc_entries()
        .into_iter()
        .map(|(idx, aa_page, depth, _label, slug_override)| {
            (idx, aa_page, depth, MODERNIZED_LABELS[idx], slug_override)
        })
        .collect()
}

/// Return the total number of TOC entries.
pub fn toc_len() -> usize {
    MODERNIZED_LABELS.len()
}

#[cfg(test)]
mod tests {
    use super::super::filenames::slugify;
    use super::*;

    #[test]
    fn test_label_count_matches_toc() {
        assert_eq!(MODERNIZED_LABELS.len(), toc::toc_len());
    }

    #[test]
    fn test_structural_parity_with_toc() {
        // Only labels may differ; aa_page/depth/slug_override must match toc.
        for ((i, aa, d, _, s), (i2, aa2, d2, _, s2)) in
            flat_toc_entries().into_iter().zip(toc::flat_toc_entries())
        {
            assert_eq!((i, aa, d, s), (i2, aa2, d2, s2));
        }
    }

    #[test]
    fn test_labels_modernized() {
        let mod_entries = flat_toc_entries();
        assert_eq!(
            mod_entries[2].3,
            "Erster Teil. Elementarlehre der reinen praktischen Vernunft"
        );
        assert_eq!(mod_entries[32].3, "Beschluss");
        // No "Theil"/"Urtheil"/"Princip" leakage in modernized labels.
        for (_, _, _, label, _) in &mod_entries {
            assert!(!label.contains("Theil"), "stale Theil in {label:?}");
            assert!(!label.contains("Urtheil"), "stale Urtheil in {label:?}");
            assert!(!label.contains("Princip"), "stale Princip in {label:?}");
            assert!(!label.contains("ß"), "stale ß in {label:?}");
        }
    }

    /// Modernized sibling slugs must also be unique (node slug/path use these).
    #[test]
    fn test_modernized_sibling_slugs_unique() {
        use std::collections::HashMap;
        let entries = flat_toc_entries();
        let parent_of = |i: usize| -> Option<usize> {
            let target = entries[i].2.checked_sub(1)?;
            if target == 0 {
                return None;
            }
            for j in (0..i).rev() {
                if entries[j].2 == target {
                    return Some(j);
                }
                if entries[j].2 < target {
                    break;
                }
            }
            None
        };
        let mut seen: HashMap<(Option<usize>, String), usize> = HashMap::new();
        for (i, (_, _, _, label, slug_override)) in entries.iter().enumerate() {
            let slug = slug_override
                .map(|s| s.to_string())
                .unwrap_or_else(|| slugify(label));
            if let Some(prev) = seen.insert((parent_of(i), slug.clone()), i) {
                panic!("modernized sibling slug collision: {prev} and {i} ({slug:?})");
            }
        }
    }
}
