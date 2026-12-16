use axum::Json;
use axum::extract::{Query, State};

use super::db;
use super::models::{ReferenceGraphResponse, ReferencePassageListResponse, ReferencePassageQuery};
use crate::system::error::AppError;
use crate::system::state::AppState;

const DEFAULT_LIMIT: i64 = 20;
const MAX_LIMIT: i64 = 50;

/// Get the graph of references between works, counted per pair.
#[utoipa::path(
    get,
    path = "/api/references/graph",
    responses(
        (status = 200, description = "Reference graph", body = ReferenceGraphResponse)
    ),
    tag = "resources"
)]
pub async fn get_reference_graph(
    State(state): State<AppState>,
) -> Result<Json<ReferenceGraphResponse>, AppError> {
    Ok(Json(db::get_reference_graph(&state.pool).await?))
}

/// List the references from one work to another, in the order of the text
/// they are anchored in.
#[utoipa::path(
    get,
    path = "/api/references/passages",
    params(ReferencePassageQuery),
    responses(
        (status = 200, description = "References with the passages at both ends", body = ReferencePassageListResponse)
    ),
    tag = "resources"
)]
pub async fn list_reference_passages(
    State(state): State<AppState>,
    Query(params): Query<ReferencePassageQuery>,
) -> Result<Json<ReferencePassageListResponse>, AppError> {
    let limit = params.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = params.offset.unwrap_or(0).max(0);
    Ok(Json(
        db::list_reference_passages(&state.pool, &params, limit, offset).await?,
    ))
}
