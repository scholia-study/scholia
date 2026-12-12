use sqlx::PgPool;
use uuid::Uuid;

use crate::system::error::AppError;

/// Set (or clear) the user's own avatar, marking it custom so OAuth logins
/// leave it alone. Returns the URL it replaced.
pub async fn replace_avatar(
    pool: &PgPool,
    user_id: Uuid,
    avatar_url: Option<&str>,
) -> Result<Option<String>, AppError> {
    let previous = sqlx::query_scalar!(
        r#"UPDATE users u
           SET avatar_url = $2, avatar_custom = true, updated_at = now()
           FROM (SELECT avatar_url FROM users WHERE id = $1 FOR UPDATE) prev
           WHERE u.id = $1
           RETURNING prev.avatar_url AS "previous?""#,
        user_id,
        avatar_url,
    )
    .fetch_one(pool)
    .await?;
    Ok(previous)
}
