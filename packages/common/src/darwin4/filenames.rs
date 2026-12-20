//! Curated filename roster + slug rules for darwin4. Filenames are the stable
//! identity of the curated files; `slugify` serves node URL slugs and ltree
//! path segments.

pub const FILENAMES: &[&str] = &[
    "001_title_page.md",
    "002_introduction.md",
    "003_essay_of_1842.md",
    "004_1842_part_i.md",
    "005_1842_i_variation_under_domestication.md",
    "006_1842_ii_variation_in_a_state_of_nature.md",
    "007_1842_iii_variation_in_instincts.md",
    "008_1842_part_ii.md",
    "009_1842_iv_v_evidence_from_geology.md",
    "010_1842_vi_geographical_distribution.md",
    "011_1842_vii_affinities_and_classification.md",
    "012_1842_viii_unity_of_type.md",
    "013_1842_ix_abortive_organs.md",
    "014_1842_x_recapitulation_and_conclusion.md",
    "015_essay_of_1844.md",
    "016_1844_part_i.md",
    "017_1844_chapter_i_variation_under_domestication.md",
    "018_1844_chapter_ii_variation_in_a_wild_state.md",
    "019_1844_chapter_iii_variation_of_instincts.md",
    "020_1844_part_ii.md",
    "021_1844_chapter_iv_intermediate_forms.md",
    "022_1844_chapter_v_appearance_and_disappearance_of_species.md",
    "023_1844_chapter_vi_geographical_distribution.md",
    "024_1844_chapter_vii_affinities_and_classification.md",
    "025_1844_chapter_viii_unity_of_type.md",
    "026_1844_chapter_ix_abortive_or_rudimentary_organs.md",
    "027_1844_chapter_x_recapitulation_and_conclusion.md",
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
