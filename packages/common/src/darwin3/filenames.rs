//! Curated filename roster + slug rules for darwin3. Filenames are the stable
//! identity of the curated files; `slugify` serves node URL slugs and ltree
//! path segments.

pub const FILENAMES: &[&str] = &[
    "001_title_page.md",
    "002_preface.md",
    "003_postscript.md",
    "004_chapter_i_st_jago_cape_de_verd_islands.md",
    "005_chapter_ii_rio_de_janeiro.md",
    "006_chapter_iii_maldonado.md",
    "007_chapter_iv_rio_negro_to_bahia_blanca.md",
    "008_chapter_v_bahia_blanca.md",
    "009_chapter_vi_bahia_blanca_to_buenos_ayres.md",
    "010_chapter_vii_buenos_ayres_to_st_fe.md",
    "011_chapter_viii_banda_oriental_and_patagonia.md",
    "012_chapter_ix_santa_cruz_patagonia_and_the_falkland_islands.md",
    "013_chapter_x_tierra_del_fuego.md",
    "014_chapter_xi_strait_of_magellan_climate_of_the_southern_coasts.md",
    "015_chapter_xii_central_chile.md",
    "016_chapter_xiii_chiloe_and_chonos_islands.md",
    "017_chapter_xiv_chiloe_and_concepcion_great_earthquake.md",
    "018_chapter_xv_passage_of_the_cordillera.md",
    "019_chapter_xvi_northern_chile_and_peru.md",
    "020_chapter_xvii_galapagos_archipelago.md",
    "021_chapter_xviii_tahiti_and_new_zealand.md",
    "022_chapter_xix_australia.md",
    "023_chapter_xx_keeling_island_coral_formations.md",
    "024_chapter_xxi_mauritius_to_england.md",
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

/// ASCII slug: lowercased alphanumeric runs joined by `_`, `&` → "and",
/// `é` → "e" (St. Fé).
pub fn slugify(label: &str) -> String {
    let mut s = String::new();
    let mut last_us = true;
    for ch in label.chars() {
        let ch = if ch == 'é' { 'e' } else { ch };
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
