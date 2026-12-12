use serde::Serialize;
use utoipa::ToSchema;

/// Documentation-only shape of the multipart upload body; the handler
/// reads the `file` part via `axum::extract::Multipart`.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct AvatarUploadForm {
    #[schema(value_type = String, format = Binary)]
    pub file: String,
}

#[derive(Serialize, ToSchema)]
pub struct AvatarResponse {
    pub avatar_url: String,
}
