//! Curated filename roster + slug rules for darwin1. Filenames are the stable
//! identity of the curated files; `slugify` serves node URL slugs and ltree
//! path segments.

pub const FILENAMES: &[&str] = &[
    "001_title_page.md",
    "002_introduction.md",
    "003_chapter_i_variation_under_domestication.md",
    "004_chapter_ii_variation_under_nature.md",
    "005_chapter_iii_struggle_for_existence.md",
    "006_chapter_iv_natural_selection.md",
    "007_chapter_v_laws_of_variation.md",
    "008_chapter_vi_difficulties_on_theory.md",
    "009_chapter_vii_instinct.md",
    "010_chapter_viii_hybridism.md",
    "011_chapter_ix_on_the_imperfection_of_the_geological_record.md",
    "012_chapter_x_on_the_geological_succession_of_organic_beings.md",
    "013_chapter_xi_geographical_distribution.md",
    "014_chapter_xii_geographical_distribution_continued.md",
    "015_chapter_xiii_mutual_affinities_of_organic_beings_morphology.md",
    "016_chapter_xiv_recapitulation_and_conclusion.md",
];

pub fn all_filenames() -> Vec<(usize, String)> {
    FILENAMES
        .iter()
        .enumerate()
        .map(|(i, f)| (i, f.to_string()))
        .collect()
}

pub fn position_number(flat_index: usize) -> usize {
    flat_index + 1
}

/// ASCII slug: lowercased alphanumeric runs joined by `_`, `&` → "and".
pub fn slugify(label: &str) -> String {
    let mut s = String::new();
    let mut last_us = true;
    for ch in label.chars() {
        if ch == '&' {
            if !last_us {
                s.push('_');
            }
            s.push_str("and");
            last_us = false;
        } else if ch.is_ascii_alphanumeric() {
            s.push(ch.to_ascii_lowercase());
            last_us = false;
        } else if !last_us {
            s.push('_');
            last_us = true;
        }
    }
    s.trim_matches('_').to_string()
}
