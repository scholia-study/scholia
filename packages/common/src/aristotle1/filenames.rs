use super::toc;
use crate::plato1::filenames::book_slug;
pub use crate::plato1::filenames::{position_number, slugify};

/// `001_bk_i.md` for a book, `002_bk_i_1_every_craft….md` for its chapters.
fn filename(flat_index: usize, label: &str, book_label: Option<&str>) -> String {
    let position = position_number(flat_index);
    match book_label {
        Some(book) => format!("{position:03}_{}_{}.md", book_slug(book), slugify(label)),
        None => format!("{position:03}_{}.md", book_slug(label)),
    }
}

pub fn all_filenames() -> Vec<(usize, String)> {
    let mut book = None;
    toc::TOC
        .iter()
        .enumerate()
        .map(|(i, e)| {
            if e.depth == 0 {
                book = Some(e.label);
                (i, filename(i, e.label, None))
            } else {
                (i, filename(i, e.label, book))
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chapters_carry_their_book() {
        let all = all_filenames();
        assert_eq!(all[0].1, "001_bk_i.md");
        assert_eq!(
            all[1].1,
            "002_bk_i_1_every_craft_and_inquiry_aims_at_some_good.md"
        );
        assert_eq!(
            all[14].1, "015_bk_ii.md",
            "Book I has thirteen chapters before Book II"
        );
    }

    #[test]
    fn filenames_are_unique() {
        let mut names: Vec<String> = all_filenames().into_iter().map(|(_, n)| n).collect();
        let n = names.len();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), n);
    }
}
