//! Canonical TOC for *On the Origin of Species* (1859): one row per curated
//! file, in position order (flat index N = file NNN+1).

/// (printed page, depth, label)
pub const TOC: &[(Option<&str>, u16, &str)] = &[
    (None, 1, "Title Page"),
    (Some("1"), 1, "Introduction"),
    (Some("7"), 1, "Chapter I. Variation under Domestication"),
    (Some("44"), 1, "Chapter II. Variation under Nature"),
    (Some("60"), 1, "Chapter III. Struggle for Existence"),
    (Some("80"), 1, "Chapter IV. Natural Selection"),
    (Some("131"), 1, "Chapter V. Laws of Variation"),
    (Some("171"), 1, "Chapter VI. Difficulties on Theory"),
    (Some("207"), 1, "Chapter VII. Instinct"),
    (Some("245"), 1, "Chapter VIII. Hybridism"),
    (
        Some("279"),
        1,
        "Chapter IX. On the Imperfection of the Geological Record",
    ),
    (
        Some("312"),
        1,
        "Chapter X. On the Geological Succession of Organic Beings",
    ),
    (Some("346"), 1, "Chapter XI. Geographical Distribution"),
    (
        Some("383"),
        1,
        "Chapter XII. Geographical Distribution—_continued_",
    ),
    (
        Some("411"),
        1,
        "Chapter XIII. Mutual Affinities of Organic Beings: Morphology: Embryology: Rudimentary Organs",
    ),
    (Some("459"), 1, "Chapter XIV. Recapitulation and Conclusion"),
];

pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    TOC.iter()
        .enumerate()
        .map(|(i, (page, depth, label))| (i, page.map(str::to_string), *depth, *label, None))
        .collect()
}
