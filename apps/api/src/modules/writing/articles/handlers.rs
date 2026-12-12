use axum::Json;
use axum::extract::{Path, Query, State};

use crate::modules::writing::articles::models::{
    ApplyEditorialLabelRequest, ArticleDetailResponse, ArticleListQuery, ArticleListResponse,
    ArticleQuotingResponse, BatchSentencesRequest, BatchSentencesResponse, CreateArticleRequest,
    CreateTopicRequest, EditorialLabelListResponse, EditorialLabelResponse,
    PublishedArticleListResponse, PublishedArticleSearchQuery, SetArticleQuotingRequest,
    TopicAdminListResponse, TopicAdminResponse, TopicListResponse, UpdateArticleRequest,
    UpdateTopicRequest,
};
use crate::system::auth::middleware::AuthUser;
use crate::system::auth::permissions::Permission;
use crate::system::cache;
use crate::system::error::AppError;
use crate::system::state::AppState;

/// Create a new article
#[utoipa::path(
    post,
    path = "/api/articles",
    request_body = CreateArticleRequest,
    responses(
        (status = 200, description = "Article created", body = ArticleDetailResponse),
        (status = 400, description = "Invalid input or limit reached"),
        (status = 401, description = "Not authenticated"),
        (status = 403, description = "Insufficient permissions")
    ),
    tag = "articles"
)]
pub async fn create_article(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<CreateArticleRequest>,
) -> Result<Json<ArticleDetailResponse>, AppError> {
    user.require_permission(Permission::ArticlesCreate)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;

    // Check active article limit
    let (current_active, _) =
        crate::modules::writing::articles::db::get_user_article_counts(&state.pool, user.id)
            .await?;
    let (max_active, _) = crate::modules::writing::articles::db::get_article_limits(&user.roles);
    if current_active >= max_active as i64 {
        return Err(AppError::BadRequest(format!(
            "Article limit reached ({max_active}). Archive an existing article to create a new one."
        )));
    }

    let article =
        crate::modules::writing::articles::db::create_article(&state.pool, user.id, &body.title)
            .await?;
    Ok(Json(article))
}

/// List current user's articles
#[utoipa::path(
    get,
    path = "/api/user/articles",
    params(ArticleListQuery),
    responses(
        (status = 200, description = "User's articles", body = ArticleListResponse),
        (status = 401, description = "Not authenticated")
    ),
    tag = "articles"
)]
pub async fn list_user_articles(
    State(state): State<AppState>,
    user: AuthUser,
    Query(params): Query<ArticleListQuery>,
) -> Result<Json<ArticleListResponse>, AppError> {
    user.require_permission(Permission::ArticlesCreate)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;

    let mut articles = crate::modules::writing::articles::db::list_user_articles(
        &state.pool,
        user.id,
        params.status.as_deref(),
    )
    .await?;

    let article_ids: Vec<uuid::Uuid> = articles
        .iter()
        .filter_map(|a| uuid::Uuid::parse_str(&a.id).ok())
        .collect();
    let pending = crate::modules::writing::article_reviews::db::pending_requests_for_articles(
        &state.pool,
        &article_ids,
    )
    .await?;
    for article in &mut articles {
        if let Ok(id) = uuid::Uuid::parse_str(&article.id) {
            article.pending_review_request_id = pending.get(&id).map(|r| r.to_string());
        }
    }

    let limits = crate::modules::writing::articles::db::get_article_limits_response(
        &state.pool,
        user.id,
        &user.roles,
    )
    .await?;

    Ok(Json(ArticleListResponse { articles, limits }))
}

/// Get a specific article for editing (owner only)
#[utoipa::path(
    get,
    path = "/api/user/articles/{slug}",
    params(("slug" = String, Path, description = "Article slug")),
    responses(
        (status = 200, description = "Article detail", body = ArticleDetailResponse),
        (status = 401, description = "Not authenticated"),
        (status = 404, description = "Article not found")
    ),
    tag = "articles"
)]
pub async fn get_user_article(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
) -> Result<Json<ArticleDetailResponse>, AppError> {
    user.require_permission(Permission::ArticlesCreate)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;

    let mut article = crate::modules::writing::articles::db::get_user_article_by_slug(
        &state.pool,
        &slug,
        user.id,
    )
    .await?;

    let article_id = uuid::Uuid::parse_str(&article.id)
        .map_err(|_| AppError::Internal("Invalid article id".into()))?;
    let (pending, latest) = crate::modules::writing::article_reviews::db::request_ids_for_article(
        &state.pool,
        article_id,
    )
    .await?;
    article.pending_review_request_id = pending.map(|id| id.to_string());
    article.latest_review_request_id = latest.map(|id| id.to_string());

    Ok(Json(article))
}

/// Update an article (owner only)
#[utoipa::path(
    put,
    path = "/api/user/articles/{slug}",
    params(("slug" = String, Path, description = "Article slug")),
    request_body = UpdateArticleRequest,
    responses(
        (status = 200, description = "Article updated", body = ArticleDetailResponse),
        (status = 400, description = "Invalid input"),
        (status = 401, description = "Not authenticated"),
        (status = 403, description = "Article edit limit reached"),
        (status = 404, description = "Article not found")
    ),
    tag = "articles"
)]
pub async fn update_article(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
    Json(body): Json<UpdateArticleRequest>,
) -> Result<Json<ArticleDetailResponse>, AppError> {
    user.require_permission(Permission::ArticlesCreate)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;

    let article = crate::modules::writing::articles::db::update_article(
        &state.pool,
        &state.config.frontend_url,
        &slug,
        user.id,
        &user.roles,
        crate::modules::writing::articles::db::ArticleUpdate {
            title: body.title.as_deref(),
            markdown: body.markdown.as_deref(),
            description: body.description.as_deref(),
            topic_ids: body.topic_ids.as_deref(),
        },
    )
    .await?;

    // Drafts have no public presence — nothing cached to purge. For a
    // published article, purge the old slug's paths (the URL caches
    // know) and, after a title-driven slug change, the new one too.
    if article.status == crate::modules::writing::articles::models::ArticleStatus::Published {
        let mut paths = article_cache_paths(&slug);
        if article.slug != slug {
            paths.extend(article_cache_paths(&article.slug));
        }
        cache::invalidate(&state, paths);
    }

    Ok(Json(article))
}

/// Publish an article
#[utoipa::path(
    post,
    path = "/api/user/articles/{slug}/publish",
    params(("slug" = String, Path, description = "Article slug")),
    responses(
        (status = 200, description = "Article published"),
        (status = 400, description = "Publish limit reached"),
        (status = 401, description = "Not authenticated"),
        (status = 403, description = "Article edit limit reached"),
        (status = 404, description = "Article not found")
    ),
    tag = "articles"
)]
pub async fn publish_article(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
) -> Result<Json<()>, AppError> {
    user.require_permission(Permission::ArticlesCreate)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;

    crate::modules::writing::articles::db::publish_article(
        &state.pool,
        &slug,
        user.id,
        &user.roles,
    )
    .await?;
    let mut paths = article_cache_paths(&slug);
    paths.extend(sitemap_cache_paths());
    paths.extend(member_series_cache_paths(&state, &slug).await?);
    cache::invalidate(&state, paths);
    Ok(Json(()))
}

/// Archive an article (one-way from published)
#[utoipa::path(
    post,
    path = "/api/user/articles/{slug}/archive",
    params(("slug" = String, Path, description = "Article slug")),
    responses(
        (status = 200, description = "Article archived"),
        (status = 401, description = "Not authenticated"),
        (status = 404, description = "Article not found")
    ),
    tag = "articles"
)]
pub async fn archive_article(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
) -> Result<Json<()>, AppError> {
    user.require_permission(Permission::ArticlesCreate)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;

    // Check archive limit
    let (_, current_archive) =
        crate::modules::writing::articles::db::get_user_article_counts(&state.pool, user.id)
            .await?;
    let (_, max_archive) = crate::modules::writing::articles::db::get_article_limits(&user.roles);
    if current_archive >= max_archive as i64 {
        return Err(AppError::BadRequest(format!(
            "Archive limit reached ({max_archive}). Upgrade your plan to archive more articles."
        )));
    }

    let article_id =
        crate::modules::writing::articles::db::archive_article(&state.pool, &slug, user.id).await?;
    // A pending review request on an archived article has nothing left
    // to review — withdraw it rather than leaving it in the queue.
    crate::modules::writing::article_reviews::db::withdraw_pending_for_article(
        &state.pool,
        article_id,
    )
    .await?;
    let mut paths = article_cache_paths(&slug);
    paths.extend(sitemap_cache_paths());
    paths.extend(member_series_cache_paths(&state, &slug).await?);
    cache::invalidate(&state, paths);
    Ok(Json(()))
}

/// Publish/archive changes an article's visibility on the pages of every
/// series it belongs to — purge those too.
async fn member_series_cache_paths(
    state: &AppState,
    article_slug: &str,
) -> Result<Vec<String>, AppError> {
    let slugs = crate::modules::writing::series::db::series_slugs_for_article_slug(
        &state.pool,
        article_slug,
    )
    .await?;
    Ok(slugs
        .iter()
        .flat_map(|s| crate::modules::writing::series::handlers::series_cache_paths(s))
        .collect())
}

/// Cache paths to invalidate when a published article appears, changes,
/// or is removed. Listings get short-TTL'd already, but PURGEing them
/// makes the change visible immediately rather than after the TTL.
/// Draft-only changes purge nothing — no public URL serves a draft.
/// Shared with `article_reviews` (editor approval can publish).
pub(crate) fn article_cache_paths(slug: &str) -> Vec<String> {
    vec![
        format!("/articles/{slug}"),
        "/articles".to_string(),
        format!("/blogs/{slug}"),
        format!("/api/articles/{slug}"),
        "/api/articles".to_string(),
    ]
}

/// Sitemap paths change only when the set of published articles (or
/// qualifying author profiles) changes — publish/archive, not content
/// edits, whose lastmod drift can ride out the 1h TTL.
/// Shared with `article_reviews` (editor approval can publish).
pub(crate) fn sitemap_cache_paths() -> Vec<String> {
    vec!["/sitemap.xml".to_string(), "/sitemaps/site.xml".to_string()]
}

/// List published articles
#[utoipa::path(
    get,
    path = "/api/articles",
    params(PublishedArticleSearchQuery),
    responses(
        (status = 200, description = "Published articles", body = PublishedArticleListResponse)
    ),
    tag = "articles"
)]
pub async fn list_published_articles(
    State(state): State<AppState>,
    Query(params): Query<PublishedArticleSearchQuery>,
) -> Result<Json<PublishedArticleListResponse>, AppError> {
    let page = params.page.unwrap_or(1).max(1);
    let per_page = params.per_page.unwrap_or(20).clamp(1, 100);
    let q = params.q.as_deref().map(str::trim).filter(|s| !s.is_empty());
    let author = params
        .author
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let (articles, total) = crate::modules::writing::articles::db::list_published_articles(
        &state.pool,
        params.topic_slug.as_deref(),
        params.label_slug.as_deref(),
        q,
        author,
        page,
        per_page,
    )
    .await?;

    Ok(Json(PublishedArticleListResponse { articles, total }))
}

/// Get a published article by slug
#[utoipa::path(
    get,
    path = "/api/articles/{slug}",
    params(("slug" = String, Path, description = "Article slug")),
    responses(
        (status = 200, description = "Published article", body = ArticleDetailResponse),
        (status = 404, description = "Article not found")
    ),
    tag = "articles"
)]
pub async fn get_published_article(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<ArticleDetailResponse>, AppError> {
    let article =
        crate::modules::writing::articles::db::get_published_article_by_slug(&state.pool, &slug)
            .await?;
    Ok(Json(article))
}

/// List all topics
#[utoipa::path(
    get,
    path = "/api/topics",
    responses(
        (status = 200, description = "All topics", body = TopicListResponse)
    ),
    tag = "topics"
)]
pub async fn list_topics(
    State(state): State<AppState>,
) -> Result<Json<TopicListResponse>, AppError> {
    let topics = crate::modules::writing::articles::db::list_topics(&state.pool).await?;
    Ok(Json(TopicListResponse { topics }))
}

fn require_admin(user: &AuthUser) -> Result<(), AppError> {
    user.require_permission(Permission::AdminPanel)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))
}

fn validated_topic_name(name: &str) -> Result<&str, AppError> {
    use crate::system::validation::{MAX_TOPIC_NAME, check_max_len};
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::BadRequest("Topic name cannot be empty".into()));
    }
    check_max_len("Topic name", name, MAX_TOPIC_NAME)?;
    Ok(name)
}

/// List topics with per-topic article usage counts
#[utoipa::path(
    get,
    path = "/api/admin/topics",
    responses(
        (status = 200, description = "Topics with usage counts", body = TopicAdminListResponse),
        (status = 403, description = "Insufficient permissions")
    ),
    tag = "admin"
)]
pub async fn admin_list_topics(
    State(state): State<AppState>,
    user: AuthUser,
) -> Result<Json<TopicAdminListResponse>, AppError> {
    require_admin(&user)?;
    let topics = crate::modules::writing::articles::db::admin_list_topics(&state.pool).await?;
    Ok(Json(TopicAdminListResponse { topics }))
}

/// Create a topic; the slug is generated from the name and immutable
#[utoipa::path(
    post,
    path = "/api/admin/topics",
    request_body = CreateTopicRequest,
    responses(
        (status = 200, description = "Topic created", body = TopicAdminResponse),
        (status = 400, description = "Invalid or duplicate name"),
        (status = 403, description = "Insufficient permissions")
    ),
    tag = "admin"
)]
pub async fn create_topic(
    State(state): State<AppState>,
    user: AuthUser,
    Json(body): Json<CreateTopicRequest>,
) -> Result<Json<TopicAdminResponse>, AppError> {
    require_admin(&user)?;
    let name = validated_topic_name(&body.name)?;
    let topic = crate::modules::writing::articles::db::create_topic(&state.pool, name).await?;
    Ok(Json(topic))
}

/// Rename a topic (display name only; slug never changes)
#[utoipa::path(
    patch,
    path = "/api/admin/topics/{id}",
    params(("id" = String, Path, description = "Topic ID")),
    request_body = UpdateTopicRequest,
    responses(
        (status = 200, description = "Topic renamed", body = TopicAdminResponse),
        (status = 400, description = "Invalid or duplicate name"),
        (status = 403, description = "Insufficient permissions"),
        (status = 404, description = "Topic not found")
    ),
    tag = "admin"
)]
pub async fn update_topic(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
    Json(body): Json<UpdateTopicRequest>,
) -> Result<Json<TopicAdminResponse>, AppError> {
    require_admin(&user)?;
    let topic_id =
        uuid::Uuid::parse_str(&id).map_err(|_| AppError::BadRequest("Invalid topic ID".into()))?;
    let name = validated_topic_name(&body.name)?;
    let topic =
        crate::modules::writing::articles::db::rename_topic(&state.pool, topic_id, name).await?;
    Ok(Json(topic))
}

/// Delete a topic; refused while any article still uses it
#[utoipa::path(
    delete,
    path = "/api/admin/topics/{id}",
    params(("id" = String, Path, description = "Topic ID")),
    responses(
        (status = 200, description = "Topic deleted"),
        (status = 400, description = "Topic still in use"),
        (status = 403, description = "Insufficient permissions"),
        (status = 404, description = "Topic not found")
    ),
    tag = "admin"
)]
pub async fn delete_topic(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    require_admin(&user)?;
    let topic_id =
        uuid::Uuid::parse_str(&id).map_err(|_| AppError::BadRequest("Invalid topic ID".into()))?;
    crate::modules::writing::articles::db::delete_topic(&state.pool, topic_id).await?;
    Ok(Json(serde_json::json!({ "deleted": true })))
}

/// Get a published/archived article by UUID (stable URL)
#[utoipa::path(
    get,
    path = "/api/articles/by-id/{id}",
    params(("id" = String, Path, description = "Article UUID")),
    responses(
        (status = 200, description = "Article detail", body = ArticleDetailResponse),
        (status = 400, description = "Invalid article ID"),
        (status = 404, description = "Article not found")
    ),
    tag = "articles"
)]
pub async fn get_article_by_id(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ArticleDetailResponse>, AppError> {
    let article_id = uuid::Uuid::parse_str(&id)
        .map_err(|_| AppError::BadRequest("Invalid article ID".into()))?;

    let article =
        crate::modules::writing::articles::db::get_article_by_id(&state.pool, article_id).await?;
    Ok(Json(article))
}

/// List all editorial labels. Public — readers see chip metadata so the
/// frontend can render names/slugs without a separate lookup, and editors
/// use the same endpoint to populate the manage-labels modal.
#[utoipa::path(
    get,
    path = "/api/editorial-labels",
    responses(
        (status = 200, description = "Editorial labels", body = EditorialLabelListResponse)
    ),
    tag = "articles"
)]
pub async fn list_editorial_labels(
    State(state): State<AppState>,
) -> Result<Json<EditorialLabelListResponse>, AppError> {
    let labels =
        crate::modules::writing::articles::editorial_labels::list_labels(&state.pool).await?;
    Ok(Json(EditorialLabelListResponse { labels }))
}

/// Apply an editorial label to a published article. Editor/admin only.
#[utoipa::path(
    post,
    path = "/api/admin/articles/{slug}/labels",
    params(("slug" = String, Path, description = "Article slug")),
    request_body = ApplyEditorialLabelRequest,
    responses(
        (status = 200, description = "Label applied", body = EditorialLabelResponse),
        (status = 400, description = "Article not eligible (e.g. not published)"),
        (status = 401, description = "Not authenticated"),
        (status = 403, description = "Insufficient permissions"),
        (status = 404, description = "Article or label not found")
    ),
    tag = "articles"
)]
pub async fn apply_article_label(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
    Json(body): Json<ApplyEditorialLabelRequest>,
) -> Result<Json<EditorialLabelResponse>, AppError> {
    user.require_permission(Permission::ArticleLabelsManage)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;
    let label = crate::modules::writing::articles::editorial_labels::apply_label(
        &state.pool,
        &slug,
        &body.label_slug,
        user.id,
    )
    .await?;
    Ok(Json(label))
}

/// Remove an editorial label from an article. Editor/admin only.
/// Idempotent — returns 200 even if the label wasn't applied.
#[utoipa::path(
    delete,
    path = "/api/admin/articles/{slug}/labels/{label_slug}",
    params(
        ("slug" = String, Path, description = "Article slug"),
        ("label_slug" = String, Path, description = "Label slug")
    ),
    responses(
        (status = 200, description = "Label removed (or wasn't applied)"),
        (status = 401, description = "Not authenticated"),
        (status = 403, description = "Insufficient permissions")
    ),
    tag = "articles"
)]
pub async fn remove_article_label(
    State(state): State<AppState>,
    user: AuthUser,
    Path((slug, label_slug)): Path<(String, String)>,
) -> Result<Json<()>, AppError> {
    user.require_permission(Permission::ArticleLabelsManage)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;
    crate::modules::writing::articles::editorial_labels::remove_label(
        &state.pool,
        &slug,
        &label_slug,
    )
    .await?;
    Ok(Json(()))
}

/// Turn the reader's sentence-selection layer on or off for one
/// article. Admin only — authors do not control this.
#[utoipa::path(
    put,
    path = "/api/admin/articles/{slug}/quoting",
    params(("slug" = String, Path, description = "Article slug")),
    request_body = SetArticleQuotingRequest,
    responses(
        (status = 200, description = "Setting updated", body = ArticleQuotingResponse),
        (status = 401, description = "Not authenticated"),
        (status = 403, description = "Insufficient permissions"),
        (status = 404, description = "Article not found")
    ),
    tag = "articles"
)]
pub async fn set_article_quoting(
    State(state): State<AppState>,
    user: AuthUser,
    Path(slug): Path<String>,
    Json(body): Json<SetArticleQuotingRequest>,
) -> Result<Json<ArticleQuotingResponse>, AppError> {
    user.require_permission(Permission::ArticlesQuotingManage)
        .map_err(|_| AppError::Forbidden("Insufficient permissions".into()))?;

    let result = crate::modules::writing::articles::db::set_article_quoting(
        &state.pool,
        &slug,
        body.quoting_disabled,
    )
    .await?;

    // The flag rides in the cached article response, so readers keep
    // seeing the old apparatus until the URL cache is purged.
    cache::invalidate(&state, article_cache_paths(&slug));

    Ok(Json(result))
}

/// Batch fetch sentences for quotation card hydration
#[utoipa::path(
    post,
    path = "/api/sentences/batch",
    request_body = BatchSentencesRequest,
    responses(
        (status = 200, description = "Sentence data", body = BatchSentencesResponse),
        (status = 404, description = "Book or node not found")
    ),
    tag = "sentences"
)]
pub async fn batch_sentences(
    State(state): State<AppState>,
    Json(body): Json<BatchSentencesRequest>,
) -> Result<Json<BatchSentencesResponse>, AppError> {
    let mut items = Vec::with_capacity(body.items.len());

    for req in &body.items {
        let parse_id = |v: &Option<String>| -> Result<Option<uuid::Uuid>, AppError> {
            v.as_deref()
                .map(uuid::Uuid::parse_str)
                .transpose()
                .map_err(|_| AppError::BadRequest("Invalid sentence id".into()))
        };
        let start_id = parse_id(&req.start_id)?;
        let end_id = parse_id(&req.end_id)?;
        if start_id.is_none() && req.start_number.is_none() {
            return Err(AppError::BadRequest(
                "Either start_number or start_id is required".into(),
            ));
        }
        let item = crate::modules::writing::articles::db::batch_get_sentences(
            &state.pool,
            &req.book_slug,
            &req.node_slug,
            &crate::modules::writing::articles::db::SentenceRange {
                start_number: req.start_number.unwrap_or(0),
                end_number: req.end_number,
                start_id,
                end_id,
                kind: req.kind,
            },
        )
        .await?;
        items.push(item);
    }

    Ok(Json(BatchSentencesResponse { items }))
}
