//! Modernized-orthography TOC labels for the Grundlegung. The structural
//! fields are reused verbatim from `toc`; only the labels are modernized
//! (Vernunfterkenntniß→Vernunfterkenntnis, muß→muss, Princip→Prinzip,
//! Eintheilung→Einteilung, unächt→unecht, Schlußanmerkung→Schlussanmerkung).
//! The body modernization pass (`md_modernized/`) must make the same choices so each file's front-matter label matches its entry here.

use super::toc;

const MODERNIZED_LABELS: &[&str] = &[
    "Vorrede",
    "Erster Abschnitt. Übergang von der gemeinen sittlichen Vernunfterkenntnis zur philosophischen",
    "Zweiter Abschnitt. Übergang von der populären sittlichen Weltweisheit zur Metaphysik der Sitten",
    "Die Autonomie des Willens als oberstes Prinzip der Sittlichkeit",
    "Die Heteronomie des Willens als der Quell aller unechten Prinzipien der Sittlichkeit",
    "Einteilung aller möglichen Prinzipien der Sittlichkeit aus dem angenommenen Grundbegriffe der Heteronomie",
    "Dritter Abschnitt. Übergang von der Metaphysik der Sitten zur Kritik der reinen praktischen Vernunft",
    "Der Begriff der Freiheit ist der Schlüssel zur Erklärung der Autonomie des Willens",
    "Freiheit muss als Eigenschaft des Willens aller vernünftigen Wesen vorausgesetzt werden",
    "Von dem Interesse, welches den Ideen der Sittlichkeit anhängt",
    "Wie ist ein kategorischer Imperativ möglich?",
    "Von der äußersten Grenze aller praktischen Philosophie",
    "Schlussanmerkung",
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
    use super::super::filenames::slugify;
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_label_count_matches_toc() {
        assert_eq!(MODERNIZED_LABELS.len(), toc::toc_len());
    }

    #[test]
    fn test_structural_parity_with_toc() {
        for ((i, aa, d, _, s), (i2, aa2, d2, _, s2)) in
            flat_toc_entries().into_iter().zip(toc::flat_toc_entries())
        {
            assert_eq!((i, aa, d, s), (i2, aa2, d2, s2));
        }
    }

    #[test]
    fn test_no_eszett_after_short_vowel() {
        for (_, _, _, label, _) in flat_toc_entries() {
            assert!(!label.contains("muß"), "stale muß in {label:?}");
            assert!(!label.contains("niß"), "stale -niß in {label:?}");
            assert!(!label.contains("Schluß"), "stale Schluß in {label:?}");
        }
    }

    #[test]
    fn test_modernized_slugs_unique() {
        let slugs: HashSet<String> = MODERNIZED_LABELS.iter().map(|l| slugify(l)).collect();
        assert_eq!(slugs.len(), MODERNIZED_LABELS.len());
    }
}
