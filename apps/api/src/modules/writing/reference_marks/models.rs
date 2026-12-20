use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

#[derive(Debug, Deserialize, IntoParams)]
pub struct ReferenceMarkQuery {
    /// Slug of a TOC node: only marks inside it and its descendants.
    /// Omit for the whole book.
    pub node: Option<String>,
}

/// How many references each sentence has, as
/// `[first, last, referenced_by, refers_to]`: an inclusive range of sentence
/// numbers and the counts every sentence in it has. Ascending; sentences
/// without references are left out.
#[derive(Debug, Default, PartialEq, Serialize, ToSchema)]
pub struct ReferenceMarksResponse {
    pub body: Vec<[i32; 4]>,
    pub footnote: Vec<[i32; 4]>,
}
