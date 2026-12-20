//! Canonical TOC for the *Journal of Researches* (1860): one row per curated
//! file, in position order (flat index N = file NNN+1).

/// (printed page, depth, label)
pub const TOC: &[(Option<&str>, u16, &str)] = &[
    (None, 1, "Title Page"),
    (Some("v"), 1, "Preface"),
    (Some("vii"), 1, "Postscript"),
    (Some("1"), 1, "Chapter I. St. Jago—Cape de Verd Islands"),
    (Some("19"), 1, "Chapter II. Rio de Janeiro"),
    (Some("39"), 1, "Chapter III. Maldonado"),
    (Some("63"), 1, "Chapter IV. Rio Negro to Bahia Blanca"),
    (Some("81"), 1, "Chapter V. Bahia Blanca"),
    (Some("106"), 1, "Chapter VI. Bahia Blanca to Buenos Ayres"),
    (Some("123"), 1, "Chapter VII. Buenos Ayres to St. Fé"),
    (Some("142"), 1, "Chapter VIII. Banda Oriental and Patagonia"),
    (
        Some("177"),
        1,
        "Chapter IX. Santa Cruz, Patagonia, and the Falkland Islands",
    ),
    (Some("204"), 1, "Chapter X. Tierra del Fuego"),
    (
        Some("231"),
        1,
        "Chapter XI. Strait of Magellan.—Climate of the Southern Coasts",
    ),
    (Some("252"), 1, "Chapter XII. Central Chile"),
    (Some("273"), 1, "Chapter XIII. Chiloe and Chonos Islands"),
    (
        Some("291"),
        1,
        "Chapter XIV. Chiloe and Concepcion: Great Earthquake",
    ),
    (Some("313"), 1, "Chapter XV. Passage of the Cordillera"),
    (Some("337"), 1, "Chapter XVI. Northern Chile and Peru"),
    (Some("372"), 1, "Chapter XVII. Galapagos Archipelago"),
    (Some("402"), 1, "Chapter XVIII. Tahiti and New Zealand"),
    (Some("431"), 1, "Chapter XIX. Australia"),
    (
        Some("452"),
        1,
        "Chapter XX. Keeling Island:—Coral Formations",
    ),
    (Some("483"), 1, "Chapter XXI. Mauritius to England"),
];

pub fn flat_toc_entries() -> Vec<crate::FlatTocEntry> {
    TOC.iter()
        .enumerate()
        .map(|(i, (page, depth, label))| (i, page.map(str::to_string), *depth, *label, None))
        .collect()
}
