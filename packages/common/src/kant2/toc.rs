// ---------------------------------------------------------------------------
// Authoritative TOC for Kant's Kritik der praktischen Vernunft (Akademie-Ausgabe Band V)
// ---------------------------------------------------------------------------
//
// Each entry: (aa_page, depth, label, slug_override). Labels are in the source's
// original orthography (Theil, Befugniß, speculativ, …). `aa_page` is the
// Akademie-Ausgabe Band V page where the section begins.
//
// Depths form a strict tree (every node's parent sits exactly one level up). The
// book itself is the implicit depth-0 root (created by the importer); the title
// row and the AA editor's apparatus are not content nodes and are omitted.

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
        label: "Vorrede",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 15,
        depth: 1,
        label: "Einleitung. Von der Idee einer Kritik der praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 17,
        depth: 1,
        label: "Erster Theil. Elementarlehre der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 19,
        depth: 2,
        label: "Erstes Buch. Die Analytik der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 19,
        depth: 3,
        label: "Erstes Hauptstück. Von den Grundsätzen der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 19,
        depth: 4,
        label: "§ 1. Erklärung",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 21,
        depth: 4,
        label: "§ 2. Lehrsatz I",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 22,
        depth: 4,
        label: "§ 3. Lehrsatz II",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 27,
        depth: 4,
        label: "§ 4. Lehrsatz III",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 28,
        depth: 4,
        label: "§ 5. Aufgabe I",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 29,
        depth: 4,
        label: "§ 6. Aufgabe II",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 30,
        depth: 4,
        label: "§ 7. Grundgesetz der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 33,
        depth: 4,
        label: "§ 8. Lehrsatz IV",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 42,
        depth: 4,
        label: "I. Von der Deduction der Grundsätze der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 50,
        depth: 4,
        label: "II. Von der Befugniß der reinen Vernunft im praktischen Gebrauche zu einer Erweiterung, die ihr im speculativen für sich nicht möglich ist",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 57,
        depth: 3,
        label: "Zweites Hauptstück. Von dem Begriffe eines Gegenstandes der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 67,
        depth: 4,
        label: "Von der Typik der reinen praktischen Urtheilskraft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 71,
        depth: 3,
        label: "Drittes Hauptstück. Von den Triebfedern der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 89,
        depth: 3,
        label: "Kritische Beleuchtung der Analytik der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 107,
        depth: 2,
        label: "Zweites Buch. Dialektik der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 107,
        depth: 3,
        label: "Erstes Hauptstück. Von einer Dialektik der reinen praktischen Vernunft überhaupt",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 110,
        depth: 3,
        label: "Zweites Hauptstück. Von der Dialektik der reinen Vernunft in Bestimmung des Begriffs vom höchsten Gut",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 113,
        depth: 4,
        label: "I. Die Antinomie der praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 114,
        depth: 4,
        label: "II. Kritische Aufhebung der Antinomie der praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 119,
        depth: 4,
        label: "III. Von dem Primat der reinen praktischen Vernunft in ihrer Verbindung mit der speculativen",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 122,
        depth: 4,
        label: "IV. Die Unsterblichkeit der Seele, als ein Postulat der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 124,
        depth: 4,
        label: "V. Das Dasein Gottes, als ein Postulat der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 132,
        depth: 4,
        label: "VI. Über die Postulate der reinen praktischen Vernunft überhaupt",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 134,
        depth: 4,
        label: "VII. Wie eine Erweiterung der reinen Vernunft in praktischer Absicht, ohne damit ihr Erkenntniß als speculativ zugleich zu erweitern, zu denken möglich sei?",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 142,
        depth: 4,
        label: "VIII. Vom Fürwahrhalten aus einem Bedürfnisse der reinen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 146,
        depth: 4,
        label: "IX. Von der der praktischen Bestimmung des Menschen weislich angemessenen Proportion seiner Erkenntnißvermögen",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 149,
        depth: 1,
        label: "Zweiter Theil. Methodenlehre der reinen praktischen Vernunft",
        slug_override: None,
    },
    FlatEntry {
        aa_page: 161,
        depth: 2,
        label: "Beschluß",
        slug_override: None,
    },
];

/// Return the flat TOC entries in document order for content assignment.
/// Each entry: (index_in_flat_list, aa_page, depth, label, slug_override)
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

/// Return the total number of TOC entries.
pub fn toc_len() -> usize {
    TOC.len()
}

#[cfg(test)]
mod tests {
    use super::super::filenames::slugify;
    use super::*;

    #[test]
    fn test_flat_entry_count() {
        let flat = flat_toc_entries();
        assert_eq!(flat.len(), TOC.len());
        assert_eq!(flat.len(), 33);
        assert_eq!(flat[0].3, "Vorrede");
        assert_eq!(flat.last().unwrap().3, "Beschluß");
    }

    #[test]
    fn test_top_level_divisions() {
        let roots: Vec<&str> = TOC
            .iter()
            .filter(|e| e.depth == 1)
            .map(|e| e.label)
            .collect();
        assert_eq!(
            roots,
            vec![
                "Vorrede",
                "Einleitung. Von der Idee einer Kritik der praktischen Vernunft",
                "Erster Theil. Elementarlehre der reinen praktischen Vernunft",
                "Zweiter Theil. Methodenlehre der reinen praktischen Vernunft"
            ]
        );
    }

    /// Every node deeper than depth 1 must have a findable parent: scanning
    /// backwards, the nearest entry one level up appears before any entry
    /// shallower than the parent's depth. This guarantees a valid ltree path.
    #[test]
    fn test_every_node_has_findable_parent() {
        for (i, e) in TOC.iter().enumerate() {
            if e.depth <= 1 {
                continue;
            }
            let target = e.depth - 1;
            let mut found = false;
            for prev in TOC[..i].iter().rev() {
                if prev.depth == target {
                    found = true;
                    break;
                }
                if prev.depth < target {
                    break;
                }
            }
            assert!(
                found,
                "entry {i} ({}) at depth {} has no parent",
                e.label, e.depth
            );
        }
    }

    /// Sibling nodes (same parent) must have distinct slugs so ltree paths are
    /// unique. Parent is identified by the same backward scan as the importer.
    #[test]
    fn test_sibling_slugs_unique() {
        use std::collections::HashMap;
        let parent_of = |i: usize| -> Option<usize> {
            let target = TOC[i].depth.checked_sub(1)?;
            if target == 0 {
                return None;
            }
            for j in (0..i).rev() {
                if TOC[j].depth == target {
                    return Some(j);
                }
                if TOC[j].depth < target {
                    break;
                }
            }
            None
        };
        let mut seen: HashMap<(Option<usize>, String), usize> = HashMap::new();
        for (i, e) in TOC.iter().enumerate() {
            let slug = e
                .slug_override
                .map(|s| s.to_string())
                .unwrap_or_else(|| slugify(e.label));
            let key = (parent_of(i), slug.clone());
            if let Some(prev) = seen.insert(key, i) {
                panic!("sibling slug collision: entries {prev} and {i} share slug {slug:?}");
            }
        }
    }

    #[test]
    fn test_paragraph_count() {
        let para_nodes = TOC.iter().filter(|e| e.label.starts_with("§ ")).count();
        assert_eq!(para_nodes, 8);
    }
}
