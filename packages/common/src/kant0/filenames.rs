use super::toc;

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

pub fn position_number(flat_index: usize) -> usize {
    flat_index + 1
}

pub fn filename(flat_index: usize, label: &str) -> String {
    format!("{:03}_{}.md", position_number(flat_index), slugify(label))
}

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
    fn slugify_transliterates() {
        assert_eq!(
            slugify("Erster Theil. Die transscendentale Ästhetik"),
            "erster_theil_die_transscendentale_aesthetik"
        );
        assert_eq!(slugify("Schlußanmerkung"), "schlussanmerkung");
    }

    #[test]
    fn filenames_are_unique_and_match_the_toc() {
        let names = all_filenames();
        assert_eq!(names.len(), toc::toc_len());
        let unique: HashSet<&String> = names.iter().map(|(_, f)| f).collect();
        assert_eq!(unique.len(), names.len());
        assert_eq!(names[0].1, "001_titelblatt.md");
    }
}
