/// One flattened TOC row shared by the prose corpora:
/// `(flat_index, page, depth, label, slug_override)`. The page is the corpus
/// page key's value as a string — kant's numeric AA page, hegel1's
/// Roman-or-Arabic 1807 page — `None` for a node opening before the first
/// numbered page.
pub type FlatTocEntry = (
    usize,
    Option<String>,
    u16,
    &'static str,
    Option<&'static str>,
);

pub mod aristotle1;
pub mod darwin1;
pub mod darwin2;
pub mod darwin3;
pub mod darwin4;
pub mod drama;
pub mod greek;
pub mod hegel1;
pub mod hegel2;
pub mod hegel3;
pub mod hegel4;
pub mod hobbes1;
pub mod ibsen1;
pub mod kant0;
pub mod kant1;
pub mod kant2;
pub mod kant3;
pub mod kant4;
pub mod kant5;
pub mod milton1;
pub mod peirce1;
pub mod plato1;
pub mod plato10;
pub mod plato11;
pub mod plato12;
pub mod plato13;
pub mod plato14;
pub mod plato15;
pub mod plato16;
pub mod plato17;
pub mod plato18;
pub mod plato19;
pub mod plato2;
pub mod plato20;
pub mod plato21;
pub mod plato22;
pub mod plato23;
pub mod plato24;
pub mod plato25;
pub mod plato26;
pub mod plato27;
pub mod plato28;
pub mod plato29;
pub mod plato3;
pub mod plato30;
pub mod plato31;
pub mod plato32;
pub mod plato33;
pub mod plato34;
pub mod plato35;
pub mod plato36;
pub mod plato4;
pub mod plato5;
pub mod plato6;
pub mod plato7;
pub mod plato8;
pub mod plato9;
pub mod sentences;
pub mod shakespeare1;
pub mod staged;
pub mod textmatch;
