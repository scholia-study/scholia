//! Canonical TOC for *The Descent of Man* (1875): one row per curated file,
//! in position order (flat index N = file NNN+1). The three Parts are
//! depth 1 with their chapters (and Huxley's note, printed after chapter VII)
//! at depth 2 beneath them.

/// (printed page, depth, label)
pub const TOC: &[(Option<&str>, u16, &str)] = &[
    (None, 1, "Title Page"),
    (Some("v"), 1, "Preface to the Second Edition"),
    (Some("1"), 1, "Introduction"),
    (Some("5"), 1, "Part I. The Descent or Origin of Man"),
    (
        Some("5"),
        2,
        "Chapter I. The Evidence of the Descent of Man from some Lower Form",
    ),
    (
        Some("26"),
        2,
        "Chapter II. On the Manner of Development of Man from some Lower Form",
    ),
    (
        Some("65"),
        2,
        "Chapter III. Comparison of the Mental Powers of Man and the Lower Animals",
    ),
    (
        Some("97"),
        2,
        "Chapter IV. Comparison of the Mental Powers of Man and the Lower Animals—continued",
    ),
    (
        Some("127"),
        2,
        "Chapter V. On the Development of the Intellectual and Moral Faculties during Primeval and Civilised Times",
    ),
    (
        Some("146"),
        2,
        "Chapter VI. On the Affinities and Genealogy of Man",
    ),
    (Some("166"), 2, "Chapter VII. On the Races of Man"),
    (
        Some("199"),
        2,
        "Note on the Resemblances and Differences in the Structure and the Development of the Brain in Man and Apes, by Professor Huxley",
    ),
    (Some("207"), 1, "Part II. Sexual Selection"),
    (
        Some("207"),
        2,
        "Chapter VIII. Principles of Sexual Selection",
    ),
    (
        Some("260"),
        2,
        "Chapter IX. Secondary Sexual Characters in the Lower Classes of the Animal Kingdom",
    ),
    (
        Some("274"),
        2,
        "Chapter X. Secondary Sexual Characters of Insects",
    ),
    (
        Some("307"),
        2,
        "Chapter XI. Insects, continued.—Order Lepidoptera",
    ),
    (
        Some("330"),
        2,
        "Chapter XII. Secondary Sexual Characters of Fishes, Amphibians, and Reptiles",
    ),
    (
        Some("358"),
        2,
        "Chapter XIII. Secondary Sexual Characters of Birds",
    ),
    (Some("404"), 2, "Chapter XIV. Birds—continued"),
    (Some("444"), 2, "Chapter XV. Birds—continued"),
    (Some("463"), 2, "Chapter XVI. Birds—concluded"),
    (
        Some("500"),
        2,
        "Chapter XVII. Secondary Sexual Characters of Mammals",
    ),
    (
        Some("525"),
        2,
        "Chapter XVIII. Secondary Sexual Characters of Mammals—continued",
    ),
    (
        Some("556"),
        1,
        "Part III. Sexual Selection in Relation to Man, and Conclusion",
    ),
    (
        Some("556"),
        2,
        "Chapter XIX. Secondary Sexual Characters of Man",
    ),
    (
        Some("585"),
        2,
        "Chapter XX. Secondary Sexual Characters of Man—continued",
    ),
    (
        Some("606"),
        2,
        "Chapter XXI. General Summary and Conclusion",
    ),
];

/// Huxley's note keeps a short slug; its full title would make an unwieldy URL.
const SLUG_OVERRIDES: &[(usize, &str)] =
    &[(11, "note_on_the_brain_in_man_and_apes_by_professor_huxley")];

pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    TOC.iter()
        .enumerate()
        .map(|(i, (page, depth, label))| {
            let slug = SLUG_OVERRIDES
                .iter()
                .find(|(j, _)| *j == i)
                .map(|(_, s)| *s);
            (i, page.map(str::to_string), *depth, *label, slug)
        })
        .collect()
}
