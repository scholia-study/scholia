use axum::Json;
use axum::extract::{Multipart, State};
use axum::http::StatusCode;
use image::imageops::FilterType;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use super::db::replace_avatar;
use super::models::{AvatarResponse, AvatarUploadForm};
use crate::modules::identity::accounts::db::get_handle_by_id;
use crate::system::auth::middleware::AuthUser;
use crate::system::cache;
use crate::system::error::AppError;
use crate::system::image::{Upload, decode_upload, encode_webp, read_upload};
use crate::system::state::AppState;

/// Side of the stored square rendition: 2× the largest avatar the UI draws.
const AVATAR_SIZE: u32 = 256;

/// Only uploaded avatars live in our store under this prefix; an OAuth
/// provider's photo URL is never ours to delete.
const STORED_KEY_PREFIX: &str = "avatars/";

/// Upload a new avatar
///
/// Accepts JPEG, PNG, or WebP up to 5 MB. The image is centre-cropped to a
/// square, downscaled to 256px, and re-encoded as WebP. Replaces any
/// previous avatar, including one from an OAuth provider.
#[utoipa::path(
    put,
    path = "/api/auth/avatar",
    request_body(content = AvatarUploadForm, content_type = "multipart/form-data"),
    responses(
        (status = 200, description = "Avatar stored", body = AvatarResponse),
        (status = 400, description = "Missing, oversized, or invalid image"),
        (status = 401, description = "Not authenticated")
    ),
    tag = "auth"
)]
pub async fn upload_avatar(
    State(state): State<AppState>,
    user: AuthUser,
    mut multipart: Multipart,
) -> Result<Json<AvatarResponse>, AppError> {
    let Upload { bytes, .. } = read_upload(&mut multipart).await?;
    let webp_bytes = tokio::task::spawn_blocking(move || process_avatar(&bytes))
        .await
        .map_err(|e| AppError::Internal(format!("Image processing task failed: {e}")))??;

    let hash = hex::encode(Sha256::digest(&webp_bytes));
    let storage_key = format!("{STORED_KEY_PREFIX}{}/{}.webp", user.id, &hash[..16]);
    state
        .media
        .put(&storage_key, webp_bytes, "image/webp")
        .await
        .map_err(|e| AppError::Internal(format!("Media storage write failed: {e}")))?;

    let avatar_url = format!("/media/{storage_key}");
    let previous = replace_avatar(&state.pool, user.id, Some(&avatar_url)).await?;
    if previous.as_deref() != Some(avatar_url.as_str()) {
        delete_stored(&state, previous).await;
    }
    purge_profile(&state, user.id).await;

    Ok(Json(AvatarResponse { avatar_url }))
}

/// Remove the avatar
///
/// Falls back to initials. The provider's photo does not return on the
/// next OAuth login.
#[utoipa::path(
    delete,
    path = "/api/auth/avatar",
    responses(
        (status = 204, description = "Avatar removed"),
        (status = 401, description = "Not authenticated")
    ),
    tag = "auth"
)]
pub async fn remove_avatar(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<StatusCode, AppError> {
    let previous = replace_avatar(&state.pool, user.id, None).await?;
    delete_stored(&state, previous).await;
    purge_profile(&state, user.id).await;
    Ok(StatusCode::NO_CONTENT)
}

/// Centre-crop to a square, downscale to `AVATAR_SIZE` (never upscale),
/// and re-encode as lossy WebP.
fn process_avatar(bytes: &[u8]) -> Result<Vec<u8>, AppError> {
    let img = decode_upload(bytes)?;
    let side = img.width().min(img.height());
    let square = img.crop_imm(
        (img.width() - side) / 2,
        (img.height() - side) / 2,
        side,
        side,
    );
    let sized = if side > AVATAR_SIZE {
        square.resize_exact(AVATAR_SIZE, AVATAR_SIZE, FilterType::Lanczos3)
    } else {
        square
    };
    Ok(encode_webp(&sized))
}

/// Best-effort: a failed delete leaves an orphaned object, not a broken
/// profile.
async fn delete_stored(state: &AppState, previous: Option<String>) {
    let Some(key) = previous
        .as_deref()
        .and_then(|url| url.strip_prefix("/media/"))
        .filter(|key| key.starts_with(STORED_KEY_PREFIX))
    else {
        return;
    };
    if let Err(e) = state.media.delete(key).await {
        tracing::warn!("avatar delete failed for {key}: {e}");
    }
}

async fn purge_profile(state: &AppState, user_id: Uuid) {
    if let Ok(handle) = get_handle_by_id(&state.pool, user_id).await {
        cache::invalidate(
            state,
            [format!("/users/{handle}"), format!("/api/users/{handle}")],
        );
    }
}

#[cfg(test)]
mod tests {
    use super::process_avatar;
    use crate::system::image::test_support::png_bytes;

    fn dimensions(webp: &[u8]) -> (u32, u32) {
        let img = image::load_from_memory(webp).expect("decodes");
        (img.width(), img.height())
    }

    #[test]
    fn crops_and_downscales_to_square() {
        assert_eq!(
            dimensions(&process_avatar(&png_bytes(1200, 800)).unwrap()),
            (256, 256)
        );
        assert_eq!(
            dimensions(&process_avatar(&png_bytes(300, 900)).unwrap()),
            (256, 256)
        );
    }

    #[test]
    fn crops_small_images_without_upscaling() {
        assert_eq!(
            dimensions(&process_avatar(&png_bytes(120, 80)).unwrap()),
            (80, 80)
        );
    }
}
