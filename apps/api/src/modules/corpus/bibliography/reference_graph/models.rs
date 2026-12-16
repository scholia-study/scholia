use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;

use crate::modules::corpus::bibliography::models::{LinkedPassage, ResourceType};

/// Every work on Scholia, every external source referenced, and how often
/// each cites the others.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReferenceGraphResponse {
    pub works: Vec<ReferenceGraphWork>,
    pub edges: Vec<ReferenceGraphEdge>,
}

/// A work, not an edition: translations share one entry.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReferenceGraphWork {
    pub work_id: String,
    /// The English edition's title where there is one, as in the library.
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub short_title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Negative is BCE. Absent for a work of no single date (the Bible).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<i16>,
    pub year_circa: bool,
    /// The edition to open. Absent for an external source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub book_slug: Option<String>,
    /// The works inside a compilation, in reading order.
    pub parts: Vec<ReferenceGraphPart>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReferenceGraphPart {
    pub slug: String,
    pub label: String,
}

/// References of one type from one end to the other. An end inside a
/// compilation names its part, so a whole work's count is a sum over parts.
#[derive(Debug, Serialize, ToSchema)]
pub struct ReferenceGraphEdge {
    pub citing_work_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citing_part: Option<String>,
    pub cited_work_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cited_part: Option<String>,
    pub resource_type: ResourceType,
    pub count: i64,
}

/// Picks the references along one line of the graph. Ends are addressed the
/// way `ReferenceGraphEdge` reports them.
#[derive(Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct ReferencePassageQuery {
    pub citing_work_id: Uuid,
    /// Limits the citing end to one part of a compilation.
    pub citing_part: Option<String>,
    pub cited_work_id: Uuid,
    /// Limits the cited end to one part of a compilation.
    pub cited_part: Option<String>,
    pub resource_type: Option<ResourceType>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReferencePassage {
    pub id: String,
    pub resource_type: ResourceType,
    /// Absent when this end is an external source, or is anchored on a whole
    /// section rather than on sentences.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub citing: Option<ReferencePassageEnd>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cited: Option<ReferencePassageEnd>,
    /// Where in the external source, when one end is external.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_location: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_note: Option<String>,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReferencePassageEnd {
    /// Where the passage stands in its work: "Isaiah 45:10", "Book II · 1000",
    /// or the section and sentence where the edition numbers neither verses
    /// nor lines.
    pub locator: String,
    pub passage: LinkedPassage,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ReferencePassageListResponse {
    pub passages: Vec<ReferencePassage>,
    pub total: i64,
}
