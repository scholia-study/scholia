//! Authoritative TOC for Kant's Grundlegung zur Metaphysik der Sitten
//! (Akademie-Ausgabe Band IV).
//!
//! Each entry: (aa_page, depth, label). Labels keep the print's
//! orthography (Vernunfterkenntniß, Schlußanmerkung, …). `aa_page` is the AA
//! page where the section begins. The book itself is the implicit depth-0 root;
//! the title page and the AA editor's apparatus are not content nodes.

struct FlatEntry {
    aa_page: u16,
    depth: u16,
    label: &'static str,
}

const TOC: &[FlatEntry] = &[
    FlatEntry {
        aa_page: 387,
        depth: 1,
        label: "Vorrede",
    },
    FlatEntry {
        aa_page: 393,
        depth: 1,
        label: "Erster Abschnitt. Übergang von der gemeinen sittlichen Vernunfterkenntniß zur philosophischen",
    },
    FlatEntry {
        aa_page: 406,
        depth: 1,
        label: "Zweiter Abschnitt. Übergang von der populären sittlichen Weltweisheit zur Metaphysik der Sitten",
    },
    FlatEntry {
        aa_page: 440,
        depth: 2,
        label: "Die Autonomie des Willens als oberstes Princip der Sittlichkeit",
    },
    FlatEntry {
        aa_page: 441,
        depth: 2,
        label: "Die Heteronomie des Willens als der Quell aller unächten Principien der Sittlichkeit",
    },
    FlatEntry {
        aa_page: 441,
        depth: 2,
        label: "Eintheilung aller möglichen Principien der Sittlichkeit aus dem angenommenen Grundbegriffe der Heteronomie",
    },
    FlatEntry {
        aa_page: 446,
        depth: 1,
        label: "Dritter Abschnitt. Übergang von der Metaphysik der Sitten zur Kritik der reinen praktischen Vernunft",
    },
    FlatEntry {
        aa_page: 446,
        depth: 2,
        label: "Der Begriff der Freiheit ist der Schlüssel zur Erklärung der Autonomie des Willens",
    },
    FlatEntry {
        aa_page: 447,
        depth: 2,
        label: "Freiheit muß als Eigenschaft des Willens aller vernünftigen Wesen vorausgesetzt werden",
    },
    FlatEntry {
        aa_page: 448,
        depth: 2,
        label: "Von dem Interesse, welches den Ideen der Sittlichkeit anhängt",
    },
    FlatEntry {
        aa_page: 453,
        depth: 2,
        label: "Wie ist ein kategorischer Imperativ möglich?",
    },
    FlatEntry {
        aa_page: 455,
        depth: 2,
        label: "Von der äußersten Grenze aller praktischen Philosophie",
    },
    FlatEntry {
        aa_page: 463,
        depth: 2,
        label: "Schlußanmerkung",
    },
];

/// Return the flat TOC entries in document order for content assignment.
pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    TOC.iter()
        .enumerate()
        .map(|(i, e)| (i, Some(e.aa_page.to_string()), e.depth, e.label, None))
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
        assert_eq!(flat.len(), 13);
        assert_eq!(flat[0].3, "Vorrede");
        assert_eq!(flat.last().unwrap().3, "Schlußanmerkung");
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
