//! Curated filename roster + slug rules for darwin2. Filenames are the stable
//! identity of the curated files; `slugify` serves node URL slugs and ltree
//! path segments.

pub const FILENAMES: &[&str] = &[
    "001_title_page.md",
    "002_preface_to_the_second_edition.md",
    "003_introduction.md",
    "004_part_i_the_descent_or_origin_of_man.md",
    "005_chapter_i_the_evidence_of_the_descent_of_man_from_some_lower_form.md",
    "006_chapter_ii_on_the_manner_of_development_of_man_from_some_lower_form.md",
    "007_chapter_iii_comparison_of_the_mental_powers_of_man_and_the_lower_animals.md",
    "008_chapter_iv_comparison_of_the_mental_powers_of_man_and_the_lower_animals_continued.md",
    "009_chapter_v_on_the_development_of_the_intellectual_and_moral_faculties_during_primeval_and_civilised_times.md",
    "010_chapter_vi_on_the_affinities_and_genealogy_of_man.md",
    "011_chapter_vii_on_the_races_of_man.md",
    "012_note_on_the_brain_in_man_and_apes_by_professor_huxley.md",
    "013_part_ii_sexual_selection.md",
    "014_chapter_viii_principles_of_sexual_selection.md",
    "015_chapter_ix_secondary_sexual_characters_in_the_lower_classes_of_the_animal_kingdom.md",
    "016_chapter_x_secondary_sexual_characters_of_insects.md",
    "017_chapter_xi_insects_continued_order_lepidoptera.md",
    "018_chapter_xii_secondary_sexual_characters_of_fishes_amphibians_and_reptiles.md",
    "019_chapter_xiii_secondary_sexual_characters_of_birds.md",
    "020_chapter_xiv_birds_continued.md",
    "021_chapter_xv_birds_continued.md",
    "022_chapter_xvi_birds_concluded.md",
    "023_chapter_xvii_secondary_sexual_characters_of_mammals.md",
    "024_chapter_xviii_secondary_sexual_characters_of_mammals_continued.md",
    "025_part_iii_sexual_selection_in_relation_to_man_and_conclusion.md",
    "026_chapter_xix_secondary_sexual_characters_of_man.md",
    "027_chapter_xx_secondary_sexual_characters_of_man_continued.md",
    "028_chapter_xxi_general_summary_and_conclusion.md",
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
