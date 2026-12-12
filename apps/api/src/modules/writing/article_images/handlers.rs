use axum::Json;
use axum::extract::{Multipart, State};
use sha2::{Digest, Sha256};

use crate::modules::writing::article_images::db::ArticleImageEntry;
use crate::modules::writing::article_images::models::{UploadImageForm, UploadedImageResponse};
use crate::system::auth::middleware::AuthUser;
use crate::system::auth::permissions::Permission;
use crate::system::error::AppError;
use crate::system::image::{Upload, decode_upload, encode_webp, read_upload};
use crate::system::state::AppState;

/// Longest image side after processing; larger uploads are downscaled.
const MAX_DIMENSION: u32 = 2000;

/// Upload an image for embedding in an article figure
///
/// Accepts JPEG, PNG, or WebP up to 5 MB. The image is re-encoded
/// server-side (downscaled to at most 2000px on the longest side, lossy
/// WebP, metadata stripped) and stored under a content-addressed key.
#[utoipa::path(
    post,
    path = "/api/user/article-images",
    request_body(content = UploadImageForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, description = "Image stored", body = UploadedImageResponse),
        (status = 400, description = "Missing, oversized, or invalid image"),
        (status = 401, description = "Not authenticated"),
        (status = 403, description = "Insufficient permissions")
    ),
    tag = "article-images"
)]
pub async fn upload_article_image(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> Result<Json<UploadedImageResponse>, AppError> {
    user.require_permission(Permission::ArticlesCreate)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;

    let Upload {
        filename: original_filename,
        bytes,
    } = read_upload(&mut multipart).await?;

    let (webp_bytes, width, height) = tokio::task::spawn_blocking(move || process_image(&bytes))
        .await
        .map_err(|e| AppError::Internal(format!("Image processing task failed: {e}")))??;

    let hash = hex::encode(Sha256::digest(&webp_bytes));
    let storage_key = format!("articles/{}/{}.webp", user.id, &hash[..16]);
    let byte_size = webp_bytes.len() as i32;

    state
        .media
        .put(&storage_key, webp_bytes, "image/webp")
        .await
        .map_err(|e| AppError::Internal(format!("Media storage write failed: {e}")))?;

    crate::modules::writing::article_images::db::insert_article_image(
        &state.pool,
        &ArticleImageEntry {
            user_id: user.id,
            storage_key: &storage_key,
            original_filename: original_filename.as_deref(),
            content_type: "image/webp",
            byte_size,
            width: width as i32,
            height: height as i32,
        },
    )
    .await?;

    Ok(Json(UploadedImageResponse {
        url: format!("/media/{storage_key}"),
        storage_key,
        width: width as i32,
        height: height as i32,
        byte_size,
    }))
}

/// Downscale an upload to at most `MAX_DIMENSION` on its longest side
/// and re-encode it as lossy WebP.
fn process_image(bytes: &[u8]) -> Result<(Vec<u8>, u32, u32), AppError> {
    let mut img = decode_upload(bytes)?;
    if img.width() > MAX_DIMENSION || img.height() > MAX_DIMENSION {
        img = img.thumbnail(MAX_DIMENSION, MAX_DIMENSION);
    }
    Ok((encode_webp(&img), img.width(), img.height()))
}

#[cfg(test)]
mod tests {
    use super::process_image;
    use crate::system::image::test_support::png_bytes;

    #[test]
    fn downscales_to_max_dimension() {
        let (_, w, h) = process_image(&png_bytes(3000, 1500)).expect("processes");
        assert_eq!((w, h), (2000, 1000));
    }

    #[test]
    fn never_upscales() {
        let (_, w, h) = process_image(&png_bytes(120, 80)).expect("processes");
        assert_eq!((w, h), (120, 80));
    }
}
