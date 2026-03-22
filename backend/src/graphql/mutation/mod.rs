pub mod auth;

use std::sync::Arc;

use async_graphql::{Context, MergedObject, Object, Result};

use crate::auth::middleware::require_auth;
use crate::db::DynDb;
use crate::graphql::types::*;
use crate::services::{ai_metadata::AiMetadataService, embedding::EmbeddingService, post_service};

use auth::AuthMutation;

fn normalize_setting(value: &Option<String>) -> Option<String> {
    value.as_ref().map(|v| v.trim().to_string()).and_then(
        |v| {
            if v.is_empty() { None } else { Some(v) }
        },
    )
}

async fn upsert_site_setting(db: &DynDb, key: &str, value: Option<String>) -> anyhow::Result<()> {
    match value {
        Some(value) => {
            db.execute(
                "INSERT INTO site_settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = ?2",
                vec![
                    crate::db::DbValue::Text(key.to_string()),
                    crate::db::DbValue::Text(value),
                ],
            )
            .await?;
        }
        None => {
            db.execute(
                "DELETE FROM site_settings WHERE key = ?1",
                vec![crate::db::DbValue::Text(key.to_string())],
            )
            .await?;
        }
    }
    Ok(())
}

fn load_site_settings(rows: &[crate::db::Row]) -> SiteSettings {
    let mut title = "AstroPaper".to_string();
    let mut description = "A minimal, responsive and SEO-friendly blog.".to_string();
    let mut github = Some("https://github.com".to_string());
    let mut instagram = Some("https://instagram.com".to_string());
    let mut linkedin = Some("https://linkedin.com".to_string());
    let mut email = Some("mailto:contact@example.com".to_string());
    let mut x = Some("https://x.com".to_string());
    let mut telegram = Some("https://t.me".to_string());
    let mut mastodon = Some("https://mastodon.social".to_string());
    let mut bluesky = Some("https://bsky.app".to_string());

    for row in rows {
        match row.get_str("key") {
            Some("site_title") => title = row.get_string("value").unwrap_or(title),
            Some("site_description") => {
                description = row.get_string("value").unwrap_or(description)
            }
            Some("social_github") => github = row.get_string("value"),
            Some("social_instagram") => instagram = row.get_string("value"),
            Some("social_linkedin") => linkedin = row.get_string("value"),
            Some("social_email") => email = row.get_string("value"),
            Some("social_x") => x = row.get_string("value"),
            Some("social_telegram") => telegram = row.get_string("value"),
            Some("social_mastodon") => mastodon = row.get_string("value"),
            Some("social_bluesky") => bluesky = row.get_string("value"),
            _ => {}
        }
    }

    SiteSettings {
        site_title: title,
        site_description: description,
        social_github: github,
        social_instagram: instagram,
        social_linkedin: linkedin,
        social_email: email,
        social_x: x,
        social_telegram: telegram,
        social_mastodon: mastodon,
        social_bluesky: bluesky,
    }
}

#[derive(MergedObject, Default)]
pub struct MutationRoot(PostMutation, AuthMutation, SettingsMutation);

/// Validate a slug: must be non-empty, max 200 chars, only lowercase alphanumeric + hyphens.
fn validate_slug(slug: &str) -> Result<()> {
    if slug.is_empty() || slug.len() > 200 {
        return Err("Slug must be 1-200 characters".into());
    }
    if !slug
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    {
        return Err("Slug must contain only lowercase letters, numbers, and hyphens".into());
    }
    if slug.starts_with('-') || slug.ends_with('-') {
        return Err("Slug must not start or end with a hyphen".into());
    }
    Ok(())
}

fn validate_title(title: &str) -> Result<()> {
    if title.trim().is_empty() || title.len() > 500 {
        return Err("Title must be 1-500 characters".into());
    }
    Ok(())
}

const MAX_CONTENT_SIZE: usize = 2 * 1024 * 1024; // 2MB

#[derive(Default)]
pub struct PostMutation;

/// Trigger async embedding sync if the service is available.
fn spawn_embedding_sync(
    ctx: &Context<'_>,
    db: &DynDb,
    post_id: String,
    title: String,
    slug: String,
    content: String,
    status: String,
) {
    if let Some(svc) = ctx.data_opt::<Arc<EmbeddingService>>() {
        let svc = svc.clone();
        let db = db.clone();
        tokio::spawn(async move {
            if let Err(e) = svc
                .sync_post(&db, &post_id, &title, &slug, &content, &status)
                .await
            {
                tracing::error!("Embedding sync failed for post {post_id}: {e}");
            }
        });
    }
}

fn spawn_ai_metadata(ctx: &Context<'_>, db: &DynDb, post: &Post) {
    if let Some(svc) = ctx.data_opt::<Arc<AiMetadataService>>() {
        let svc = svc.clone();
        let db = db.clone();
        let post_id = post.id.clone();
        let title = post.title.clone();
        let excerpt = post.excerpt.clone();
        let content = post.content_markdown.clone();
        let slug = post.slug.clone();
        let author = post
            .author
            .as_ref()
            .map(|a| a.display_name.clone())
            .unwrap_or_else(|| "Author".to_string());
        let site_url =
            std::env::var("RP_ORIGIN").unwrap_or_else(|_| "http://localhost:4321".into());
        tokio::spawn(async move {
            if let Err(e) = svc
                .generate_and_save(
                    &db, &post_id, &title, &excerpt, &content, &slug, &author, &site_url,
                )
                .await
            {
                tracing::error!("AI metadata generation failed for post {post_id}: {e}");
            }
        });
    }
}

fn spawn_embedding_delete(ctx: &Context<'_>, db: &DynDb, post_id: String) {
    if let Some(svc) = ctx.data_opt::<Arc<EmbeddingService>>() {
        let svc = svc.clone();
        let db = db.clone();
        tokio::spawn(async move {
            if let Err(e) = svc.delete_post(&db, &post_id).await {
                tracing::error!("Embedding delete failed for post {post_id}: {e}");
            }
        });
    }
}

#[Object]
impl PostMutation {
    /// Create a new post (requires authentication).
    async fn create_post(&self, ctx: &Context<'_>, input: CreatePostInput) -> Result<Post> {
        let user = require_auth(ctx)?;
        validate_title(&input.title)?;
        validate_slug(&input.slug)?;
        if input.content_markdown.len() > MAX_CONTENT_SIZE {
            return Err("Content too large (max 2MB)".into());
        }
        let db = ctx.data::<DynDb>()?;
        if post_service::post_slug_taken(db, &input.slug, None).await? {
            let suggestion =
                post_service::suggest_available_post_slug(db, &input.slug, None).await?;
            return Err(format!(
                "Slug '{}' already exists. Try '{}'.",
                input.slug, suggestion
            )
            .into());
        }
        let post = post_service::create_post(db, input, &user.user_id).await?;

        spawn_embedding_sync(
            ctx,
            db,
            post.id.clone(),
            post.title.clone(),
            post.slug.clone(),
            post.content_markdown.clone(),
            post.status.as_str().to_string(),
        );

        Ok(post)
    }

    /// Update an existing post (requires authentication).
    async fn update_post(
        &self,
        ctx: &Context<'_>,
        id: String,
        input: UpdatePostInput,
    ) -> Result<Post> {
        require_auth(ctx)?;
        if let Some(ref t) = input.title {
            validate_title(t)?;
        }
        if let Some(ref s) = input.slug {
            validate_slug(s)?;
        }
        if let Some(ref c) = input.content_markdown
            && c.len() > MAX_CONTENT_SIZE
        {
            return Err("Content too large (max 2MB)".into());
        }
        let db = ctx.data::<DynDb>()?;
        if let Some(ref slug) = input.slug
            && post_service::post_slug_taken(db, slug, Some(&id)).await?
        {
            let suggestion = post_service::suggest_available_post_slug(db, slug, Some(&id)).await?;
            return Err(format!("Slug '{}' already exists. Try '{}'.", slug, suggestion).into());
        }
        let post = post_service::update_post(db, &id, input).await?;

        spawn_embedding_sync(
            ctx,
            db,
            post.id.clone(),
            post.title.clone(),
            post.slug.clone(),
            post.content_markdown.clone(),
            post.status.as_str().to_string(),
        );

        Ok(post)
    }

    /// Delete a post by ID (requires authentication).
    async fn delete_post(&self, ctx: &Context<'_>, id: String) -> Result<bool> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;

        spawn_embedding_delete(ctx, db, id.clone());

        Ok(post_service::delete_post(db, &id).await?)
    }

    /// Duplicate a post into a new draft (requires authentication).
    async fn duplicate_post(&self, ctx: &Context<'_>, id: String) -> Result<Post> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        let post = post_service::duplicate_post(db, &id).await?;

        spawn_embedding_sync(
            ctx,
            db,
            post.id.clone(),
            post.title.clone(),
            post.slug.clone(),
            post.content_markdown.clone(),
            post.status.as_str().to_string(),
        );

        Ok(post)
    }

    /// Publish a draft post (requires authentication).
    async fn publish_post(&self, ctx: &Context<'_>, id: String) -> Result<Post> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        let post = post_service::publish_post(db, &id).await?;

        // AI: generate vector embeddings for semantic search
        spawn_embedding_sync(
            ctx,
            db,
            post.id.clone(),
            post.title.clone(),
            post.slug.clone(),
            post.content_markdown.clone(),
            post.status.as_str().to_string(),
        );

        // AI: generate SEO metadata (title, description, JSON-LD, OG tags)
        spawn_ai_metadata(ctx, db, &post);

        Ok(post)
    }

    /// Schedule a post for future publication (requires authentication).
    async fn schedule_post(
        &self,
        ctx: &Context<'_>,
        id: String,
        publish_at: String,
    ) -> Result<Post> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        let post = post_service::schedule_post(db, &id, &publish_at).await?;

        spawn_embedding_sync(
            ctx,
            db,
            post.id.clone(),
            post.title.clone(),
            post.slug.clone(),
            post.content_markdown.clone(),
            post.status.as_str().to_string(),
        );

        Ok(post)
    }

    /// Save a post revision snapshot without updating the live post.
    async fn save_post_revision(
        &self,
        ctx: &Context<'_>,
        id: String,
        input: UpdatePostInput,
        kind: Option<PostRevisionKind>,
    ) -> Result<PostRevision> {
        require_auth(ctx)?;
        if let Some(ref t) = input.title {
            validate_title(t)?;
        }
        if let Some(ref s) = input.slug {
            validate_slug(s)?;
        }
        if let Some(ref c) = input.content_markdown
            && c.len() > MAX_CONTENT_SIZE
        {
            return Err("Content too large (max 2MB)".into());
        }
        let db = ctx.data::<DynDb>()?;
        if let Some(ref slug) = input.slug
            && post_service::post_slug_taken(db, slug, Some(&id)).await?
        {
            let suggestion = post_service::suggest_available_post_slug(db, slug, Some(&id)).await?;
            return Err(format!("Slug '{}' already exists. Try '{}'.", slug, suggestion).into());
        }

        Ok(post_service::save_post_revision(
            db,
            &id,
            input,
            kind.unwrap_or(PostRevisionKind::Autosave),
        )
        .await?)
    }

    /// Restore a post from a saved revision.
    async fn restore_post_revision(
        &self,
        ctx: &Context<'_>,
        post_id: String,
        revision_id: String,
    ) -> Result<Post> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        let post = post_service::restore_post_revision(db, &post_id, &revision_id).await?;

        spawn_embedding_sync(
            ctx,
            db,
            post.id.clone(),
            post.title.clone(),
            post.slug.clone(),
            post.content_markdown.clone(),
            post.status.as_str().to_string(),
        );

        if post.status == PostStatus::Published {
            spawn_ai_metadata(ctx, db, &post);
        }

        Ok(post)
    }

    /// Publish multiple posts (requires authentication).
    async fn bulk_publish_posts(
        &self,
        ctx: &Context<'_>,
        ids: Vec<String>,
    ) -> Result<BulkMutationResult> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;

        for id in &ids {
            if let Ok(Some(post)) = post_service::get_post_by_id(db, id).await {
                spawn_embedding_sync(
                    ctx,
                    db,
                    post.id.clone(),
                    post.title.clone(),
                    post.slug.clone(),
                    post.content_markdown.clone(),
                    PostStatus::Published.as_str().to_string(),
                );
            }
        }

        let affected_count = post_service::bulk_publish_posts(db, &ids).await?;
        Ok(BulkMutationResult { affected_count })
    }

    /// Unpublish a post (requires authentication).
    async fn unpublish_post(&self, ctx: &Context<'_>, id: String) -> Result<Post> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::unpublish_post(db, &id).await?)
    }

    /// Unpublish multiple posts (requires authentication).
    async fn bulk_unpublish_posts(
        &self,
        ctx: &Context<'_>,
        ids: Vec<String>,
    ) -> Result<BulkMutationResult> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        let affected_count = post_service::bulk_unpublish_posts(db, &ids).await?;
        Ok(BulkMutationResult { affected_count })
    }

    /// Delete multiple posts (requires authentication).
    async fn bulk_delete_posts(
        &self,
        ctx: &Context<'_>,
        ids: Vec<String>,
    ) -> Result<BulkMutationResult> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;

        for id in &ids {
            spawn_embedding_delete(ctx, db, id.clone());
        }

        let affected_count = post_service::bulk_delete_posts(db, &ids).await?;
        Ok(BulkMutationResult { affected_count })
    }

    /// Create a new category (requires authentication).
    async fn create_category(
        &self,
        ctx: &Context<'_>,
        input: CreateCategoryInput,
    ) -> Result<Category> {
        require_auth(ctx)?;
        validate_title(&input.name)?;
        validate_slug(&input.slug)?;
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::create_category(db, input).await?)
    }

    /// Delete a category by ID (requires authentication).
    /// Update a category (requires authentication).
    async fn update_category(
        &self,
        ctx: &Context<'_>,
        id: String,
        name: String,
        slug: String,
        description: Option<String>,
    ) -> Result<Category> {
        require_auth(ctx)?;
        validate_title(&name)?;
        validate_slug(&slug)?;
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::update_category(db, &id, &name, &slug, description.as_deref()).await?)
    }

    /// Delete a category by ID (requires authentication).
    async fn delete_category(&self, ctx: &Context<'_>, id: String) -> Result<bool> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::delete_category(db, &id).await?)
    }

    /// Create a new tag (requires authentication).
    async fn create_tag(&self, ctx: &Context<'_>, input: CreateTagInput) -> Result<Tag> {
        require_auth(ctx)?;
        validate_title(&input.name)?;
        validate_slug(&input.slug)?;
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::create_tag(db, input).await?)
    }

    /// Delete a tag by ID (requires authentication).
    /// Update a tag (requires authentication).
    async fn update_tag(
        &self,
        ctx: &Context<'_>,
        id: String,
        name: String,
        slug: String,
    ) -> Result<Tag> {
        require_auth(ctx)?;
        validate_title(&name)?;
        validate_slug(&slug)?;
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::update_tag(db, &id, &name, &slug).await?)
    }

    /// Delete a tag by ID (requires authentication).
    async fn delete_tag(&self, ctx: &Context<'_>, id: String) -> Result<bool> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::delete_tag(db, &id).await?)
    }
}

#[derive(Default)]
pub struct SettingsMutation;

#[Object]
impl SettingsMutation {
    /// Update site settings (requires authentication).
    #[allow(clippy::too_many_arguments)]
    async fn update_site_settings(
        &self,
        ctx: &Context<'_>,
        site_title: Option<String>,
        site_description: Option<String>,
        social_github: Option<String>,
        social_instagram: Option<String>,
        social_linkedin: Option<String>,
        social_email: Option<String>,
        social_x: Option<String>,
        social_telegram: Option<String>,
        social_mastodon: Option<String>,
        social_bluesky: Option<String>,
    ) -> Result<SiteSettings> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;

        if let Some(ref title) = site_title {
            db.execute(
                "INSERT INTO site_settings (key, value) VALUES ('site_title', ?1) ON CONFLICT(key) DO UPDATE SET value = ?1",
                vec![crate::db::DbValue::Text(title.clone())],
            ).await?;
        }
        if let Some(ref desc) = site_description {
            db.execute(
                "INSERT INTO site_settings (key, value) VALUES ('site_description', ?1) ON CONFLICT(key) DO UPDATE SET value = ?1",
                vec![crate::db::DbValue::Text(desc.clone())],
            ).await?;
        }

        upsert_site_setting(db, "social_github", normalize_setting(&social_github)).await?;
        upsert_site_setting(db, "social_instagram", normalize_setting(&social_instagram)).await?;
        upsert_site_setting(db, "social_linkedin", normalize_setting(&social_linkedin)).await?;
        upsert_site_setting(db, "social_email", normalize_setting(&social_email)).await?;
        upsert_site_setting(db, "social_x", normalize_setting(&social_x)).await?;
        upsert_site_setting(db, "social_telegram", normalize_setting(&social_telegram)).await?;
        upsert_site_setting(db, "social_mastodon", normalize_setting(&social_mastodon)).await?;
        upsert_site_setting(db, "social_bluesky", normalize_setting(&social_bluesky)).await?;

        // Return updated settings
        let rows = db
            .query("SELECT key, value FROM site_settings", vec![])
            .await?;
        Ok(load_site_settings(&rows))
    }
}
