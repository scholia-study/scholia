//! Canonical TOC for *The Foundations of the Origin of Species* (1909): one row
//! per curated file, in position order (flat index N = file NNN+1). Labels
//! follow the printed table of contents, pp. vii–x.

/// (printed page, depth, label)
pub const TOC: &[(Option<&str>, u16, &str)] = &[
    (None, 1, "Title Page"),
    (Some("xi"), 1, "Introduction"),
    (Some("1"), 1, "The Essay of 1842"),
    (Some("1"), 2, "Part I"),
    (
        Some("1"),
        3,
        "§ I. On Variation under Domestication, and on the Principles of Selection",
    ),
    (
        Some("4"),
        3,
        "§ II. On Variation in a State of Nature and on the Natural Means of Selection",
    ),
    (
        Some("17"),
        3,
        "§ III. On Variation in Instincts and Other Mental Attributes",
    ),
    (Some("22"), 2, "Part II"),
    (Some("22"), 3, "§§ IV. and V. On the Evidence from Geology"),
    (Some("29"), 3, "§ VI. Geographical Distribution"),
    (Some("35"), 3, "§ VII. Affinities and Classification"),
    (Some("38"), 3, "§ VIII. Unity of Type in the Great Classes"),
    (Some("45"), 3, "§ IX. Abortive Organs"),
    (Some("48"), 3, "§ X. Recapitulation and Conclusion"),
    (Some("55"), 1, "The Essay of 1844"),
    (Some("57"), 2, "Part I"),
    (
        Some("57"),
        3,
        "Chapter I. On the Variation of Organic Beings under Domestication; and on the Principles of Selection",
    ),
    (
        Some("81"),
        3,
        "Chapter II. On the Variation of Organic Beings in a Wild State; on the Natural Means of Selection; and on the Comparison of Domestic Races and True Species",
    ),
    (
        Some("112"),
        3,
        "Chapter III. On the Variation of Instincts and Other Mental Attributes under Domestication and in State of Nature; on the Difficulties in This Subject; and on Analogous Difficulties with Respect to Corporeal Structures",
    ),
    (
        Some("133"),
        2,
        "Part II. On the Evidence Favourable and Opposed to the View That Species Are Naturally Formed Races, Descended from Common Stocks",
    ),
    (
        Some("133"),
        3,
        "Chapter IV. On the Number of Intermediate Forms Required on the Theory of Common Descent; and on Their Absence in a Fossil State",
    ),
    (
        Some("144"),
        3,
        "Chapter V. Gradual Appearance and Disappearance of Species",
    ),
    (
        Some("151"),
        3,
        "Chapter VI. On the Geographical Distribution of Organic Beings in Past and Present Times",
    ),
    (
        Some("198"),
        3,
        "Chapter VII. On the Nature of the Affinities and Classification of Organic Beings",
    ),
    (
        Some("214"),
        3,
        "Chapter VIII. Unity of Type in the Great Classes; and Morphological Structures",
    ),
    (Some("231"), 3, "Chapter IX. Abortive or Rudimentary Organs"),
    (Some("239"), 3, "Chapter X. Recapitulation and Conclusion"),
];

/// The slug is the filename without its number: the labels alone would collide
/// (both essays have a Part I) and run to some 200 characters.
pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    TOC.iter()
        .zip(super::filenames::FILENAMES)
        .enumerate()
        .map(|(i, ((page, depth, label), file))| {
            let slug = &file["000_".len()..file.len() - ".md".len()];
            (i, page.map(str::to_string), *depth, *label, Some(slug))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_row_has_a_file_and_its_own_slug() {
        let entries = flat_toc_entries();
        assert_eq!(entries.len(), TOC.len());
        assert_eq!(super::super::filenames::FILENAMES.len(), TOC.len());
        let slugs: HashSet<_> = entries.iter().map(|e| e.4).collect();
        assert_eq!(slugs.len(), TOC.len());
    }
}
