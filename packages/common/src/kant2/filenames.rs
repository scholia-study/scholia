use super::toc;

/// Original 1-based TOC positions removed as spurious after review. kant2 starts
/// clean; the mechanism is kept so a future removal leaves a permanent numbering
/// gap rather than renumbering already-imported files (whose `source_ref` is the
/// zero-padded position and is the reconcile identity anchor).
const REMOVED_POSITIONS: &[u16] = &[];

/// Map a 0-based index into the flat TOC array to its 1-based document position
/// number, skipping the removed positions so numbering keeps a permanent gap.
pub fn position_number(flat_index: usize) -> usize {
    let mut pos = flat_index + 1;
    for &removed in REMOVED_POSITIONS {
        if pos >= removed as usize {
            pos += 1;
        }
    }
    pos
}

/// Slugify a label: lowercase, transliterate German characters,
/// non-alphanumeric → `_`, collapse, trim.
pub fn slugify(label: &str) -> String {
    let mut slug = String::with_capacity(label.len());
    for ch in label.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
        } else if let Some(replacement) = transliterate(ch) {
            slug.push_str(replacement);
        } else if !slug.ends_with('_') {
            slug.push('_');
        }
    }
    slug.trim_matches('_').to_string()
}

/// Transliterate common German/Latin characters to ASCII equivalents.
pub fn transliterate(ch: char) -> Option<&'static str> {
    match ch {
        'ä' | 'Ä' => Some("ae"),
        'ö' | 'Ö' => Some("oe"),
        'ü' | 'Ü' => Some("ue"),
        'ß' => Some("ss"),
        _ => None,
    }
}

/// Generate filename: `001_vorrede.md`
pub fn filename(flat_index: usize, label: &str) -> String {
    format!("{:03}_{}.md", position_number(flat_index), slugify(label))
}

/// Return the expected filename for each TOC entry (excluding 000_toc.md).
/// Vec of (flat_index, filename) pairs.
pub fn all_filenames() -> Vec<(usize, String)> {
    toc::flat_toc_entries()
        .iter()
        .map(|&(idx, _, _, label, slug_override)| {
            let name = match slug_override {
                Some(s) => format!("{:03}_{}.md", position_number(idx), s),
                None => filename(idx, label),
            };
            (idx, name)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_slugify() {
        assert_eq!(slugify("Vorrede"), "vorrede");
        assert_eq!(slugify("§ 55."), "55");
        assert_eq!(
            slugify("§ 1. Das Geschmacksurtheil ist ästhetisch"),
            "1_das_geschmacksurtheil_ist_aesthetisch"
        );
        assert_eq!(
            slugify("Eintheilung des ganzen Werks"),
            "eintheilung_des_ganzen_werks"
        );
        assert_eq!(
            slugify("A. Vom Mathematisch-Erhabenen"),
            "a_vom_mathematisch_erhabenen"
        );
    }

    #[test]
    fn test_filename() {
        assert_eq!(filename(0, "Vorrede"), "001_vorrede.md");
    }

    #[test]
    fn test_all_filenames_match_toc() {
        let fnames = all_filenames();
        assert_eq!(fnames.len(), toc::toc_len());
        let expected: Vec<&str> = vec![
            "001_vorrede.md",
            "002_einleitung_von_der_idee_einer_kritik_der_praktischen_vernunft.md",
            "003_erster_theil_elementarlehre_der_reinen_praktischen_vernunft.md",
            "004_erstes_buch_die_analytik_der_reinen_praktischen_vernunft.md",
            "005_erstes_hauptstueck_von_den_grundsaetzen_der_reinen_praktischen_vernunft.md",
            "006_1_erklaerung.md",
            "007_2_lehrsatz_i.md",
            "008_3_lehrsatz_ii.md",
            "009_4_lehrsatz_iii.md",
            "010_5_aufgabe_i.md",
            "011_6_aufgabe_ii.md",
            "012_7_grundgesetz_der_reinen_praktischen_vernunft.md",
            "013_8_lehrsatz_iv.md",
            "014_i_von_der_deduction_der_grundsaetze_der_reinen_praktischen_vernunft.md",
            "015_ii_von_der_befugniss_der_reinen_vernunft_im_praktischen_gebrauche_zu_einer_erweiterung_die_ihr_im_speculativen_fuer_sich_nicht_moeglich_ist.md",
            "016_zweites_hauptstueck_von_dem_begriffe_eines_gegenstandes_der_reinen_praktischen_vernunft.md",
            "017_von_der_typik_der_reinen_praktischen_urtheilskraft.md",
            "018_drittes_hauptstueck_von_den_triebfedern_der_reinen_praktischen_vernunft.md",
            "019_kritische_beleuchtung_der_analytik_der_reinen_praktischen_vernunft.md",
            "020_zweites_buch_dialektik_der_reinen_praktischen_vernunft.md",
            "021_erstes_hauptstueck_von_einer_dialektik_der_reinen_praktischen_vernunft_ueberhaupt.md",
            "022_zweites_hauptstueck_von_der_dialektik_der_reinen_vernunft_in_bestimmung_des_begriffs_vom_hoechsten_gut.md",
            "023_i_die_antinomie_der_praktischen_vernunft.md",
            "024_ii_kritische_aufhebung_der_antinomie_der_praktischen_vernunft.md",
            "025_iii_von_dem_primat_der_reinen_praktischen_vernunft_in_ihrer_verbindung_mit_der_speculativen.md",
            "026_iv_die_unsterblichkeit_der_seele_als_ein_postulat_der_reinen_praktischen_vernunft.md",
            "027_v_das_dasein_gottes_als_ein_postulat_der_reinen_praktischen_vernunft.md",
            "028_vi_ueber_die_postulate_der_reinen_praktischen_vernunft_ueberhaupt.md",
            "029_vii_wie_eine_erweiterung_der_reinen_vernunft_in_praktischer_absicht_ohne_damit_ihr_erkenntniss_als_speculativ_zugleich_zu_erweitern_zu_denken_moeglich_sei.md",
            "030_viii_vom_fuerwahrhalten_aus_einem_beduerfnisse_der_reinen_vernunft.md",
            "031_ix_von_der_der_praktischen_bestimmung_des_menschen_weislich_angemessenen_proportion_seiner_erkenntnissvermoegen.md",
            "032_zweiter_theil_methodenlehre_der_reinen_praktischen_vernunft.md",
            "033_beschluss.md",
        ];
        let actual: Vec<&str> = fnames.iter().map(|(_, f)| f.as_str()).collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn test_all_filenames_unique() {
        let fnames = all_filenames();
        let unique: HashSet<&String> = fnames.iter().map(|(_, f)| f).collect();
        assert_eq!(
            unique.len(),
            fnames.len(),
            "duplicate filenames in kant2 TOC"
        );
    }
}
