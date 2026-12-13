use super::toc;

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

pub fn transliterate(ch: char) -> Option<&'static str> {
    match ch {
        'ä' | 'Ä' => Some("ae"),
        'ö' | 'Ö' => Some("oe"),
        'ü' | 'Ü' => Some("ue"),
        'ß' => Some("ss"),
        _ => None,
    }
}

/// 1-based document position for a 0-based flat TOC index. kant5 has no
/// removed positions, so this is the identity shift.
pub fn position_number(flat_index: usize) -> usize {
    flat_index + 1
}

/// Generate filename: `001_vorrede.md` from a 0-based flat TOC index.
pub fn filename(flat_index: usize, label: &str) -> String {
    format!("{:03}_{}.md", position_number(flat_index), slugify(label))
}

/// Expected filename for each TOC entry (excluding 000_toc.md).
pub fn all_filenames() -> Vec<(usize, String)> {
    toc::flat_toc_entries()
        .iter()
        .map(|&(idx, _, _, label, _)| (idx, filename(idx, label)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn test_slugify() {
        assert_eq!(slugify("Vorrede"), "vorrede");
        assert_eq!(slugify("Schlußanmerkung"), "schlussanmerkung");
        assert_eq!(
            slugify("Vom Pfaffenthum als einem Regiment"),
            "vom_pfaffenthum_als_einem_regiment"
        );
    }

    #[test]
    fn test_all_filenames_match_toc() {
        let fnames = all_filenames();
        assert_eq!(fnames.len(), toc::toc_len());
        assert_eq!(
            fnames[0],
            (0, "001_vorrede_zur_ersten_auflage.md".to_string())
        );
    }

    #[test]
    fn test_all_filenames_unique() {
        let fnames = all_filenames();
        let unique: HashSet<&String> = fnames.iter().map(|(_, f)| f).collect();
        assert_eq!(unique.len(), fnames.len());
    }
}
