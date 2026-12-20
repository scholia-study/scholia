use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::IntoResponse;

use crate::modules::writing::reference_marks::db;
use crate::modules::writing::reference_marks::models::{
    ReferenceMarkQuery, ReferenceMarksResponse,
};
use crate::system::auth::middleware::AuthUser;
use crate::system::error::AppError;
use crate::system::state::AppState;

/// Count the references on each sentence of a book (logged-in readers)
#[utoipa::path(
    get,
    path = "/api/books/{slug}/reference-marks",
    params(
        ("slug" = String, Path, description = "Book slug"),
        ReferenceMarkQuery,
    ),
    responses(
        (status = 200, description = "Reference counts by sentence range", body = ReferenceMarksResponse),
        (status = 401, description = "Not authenticated"),
        (status = 404, description = "Book or node not found")
    ),
    tag = "resources"
)]
pub async fn list_reference_marks(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
    Query(params): Query<ReferenceMarkQuery>,
) -> Result<impl IntoResponse, AppError> {
    let book_id = crate::modules::corpus::get_book_id_by_slug(&state.pool, &slug).await?;
    let marks =
        db::list_reference_marks(&state.pool, book_id, params.node.as_deref(), user.id).await?;

    // Pending suggestions make the answer differ by reader.
    Ok(([(header::CACHE_CONTROL, "private")], Json(marks)))
}
