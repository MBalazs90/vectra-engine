use std::sync::Arc;

use async_graphql::{Context, Object, Result, SimpleObject};

use crate::auth::middleware::require_auth;
use crate::auth::session::AuthUser;
use crate::db::DynDb;
use crate::graphql::types::*;
use crate::services::{embedding::EmbeddingService, post_service};

pub struct QueryRoot;

#[derive(SimpleObject)]
pub struct SearchResultItem {
    pub post: Post,
    pub score: f32,
}

#[Object]
impl QueryRoot {
    /// List posts with optional filtering and pagination.
    async fn posts(
        &self,
        ctx: &Context<'_>,
        status: Option<PostStatus>,
        category_slug: Option<String>,
        tag_slug: Option<String>,
        #[graphql(default = 20)] limit: i32,
        #[graphql(default = 0)] offset: i32,
    ) -> Result<PostConnection> {
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::list_posts(
            db,
            status,
            category_slug,
            tag_slug,
            limit as i64,
            offset as i64,
        )
        .await?)
    }

    /// Get a single post by slug.
    async fn post(&self, ctx: &Context<'_>, slug: String) -> Result<Option<Post>> {
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::get_post_by_slug(db, &slug).await?)
    }

    /// Get a single post by ID (for admin editing).
    /// Get a single post by ID (requires authentication — admin only).
    async fn post_by_id(&self, ctx: &Context<'_>, id: String) -> Result<Option<Post>> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::get_post_by_id(db, &id).await?)
    }

    /// List all categories.
    async fn categories(&self, ctx: &Context<'_>) -> Result<Vec<Category>> {
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::list_categories(db).await?)
    }

    /// List all tags.
    async fn tags(&self, ctx: &Context<'_>) -> Result<Vec<Tag>> {
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::list_tags(db).await?)
    }

    /// Semantic search for posts via Pinecone.
    /// Falls back to basic title/excerpt matching if Pinecone is not configured.
    async fn search(
        &self,
        ctx: &Context<'_>,
        query: String,
        #[graphql(default = 10)] limit: i32,
    ) -> Result<Vec<SearchResultItem>> {
        let db = ctx.data::<DynDb>()?;

        // Try Pinecone semantic search first
        if let Some(embedding_svc) = ctx.data_opt::<Arc<EmbeddingService>>() {
            match embedding_svc.search(&query, limit as usize).await {
                Ok(results) => {
                    let mut items = Vec::new();
                    for r in results {
                        if let Some(post) = post_service::get_post_by_id(db, &r.post_id).await?
                            && post.status == PostStatus::Published
                        {
                            items.push(SearchResultItem {
                                post,
                                score: r.score,
                            });
                        }
                    }
                    return Ok(items);
                }
                Err(e) => {
                    tracing::warn!("Pinecone search failed, falling back to basic: {e}");
                }
            }
        }

        // Fallback: basic LIKE search
        let pattern = format!("%{query}%");
        let rows = db
            .query(
                "SELECT * FROM posts WHERE status = 'published' AND (title LIKE ?1 OR excerpt LIKE ?1 OR content_markdown LIKE ?1) ORDER BY created_at DESC LIMIT ?2",
                vec![
                    crate::db::DbValue::Text(pattern),
                    crate::db::DbValue::Integer(limit as i64),
                ],
            )
            .await?;

        let mut items = Vec::new();
        for row in &rows {
            if let Some(post) =
                post_service::get_post_by_id(db, row.get_str("id").unwrap_or_default()).await?
            {
                items.push(SearchResultItem { post, score: 1.0 });
            }
        }

        Ok(items)
    }

    /// Get site settings.
    async fn site_settings(&self, ctx: &Context<'_>) -> Result<SiteSettings> {
        let db = ctx.data::<DynDb>()?;
        let rows = db
            .query("SELECT key, value FROM site_settings", vec![])
            .await?;
        let mut title = "AstroPaper".to_string();
        let mut description = "A minimal, responsive and SEO-friendly blog.".to_string();
        for row in &rows {
            match row.get_str("key") {
                Some("site_title") => {
                    title = row.get_string("value").unwrap_or(title);
                }
                Some("site_description") => {
                    description = row.get_string("value").unwrap_or(description);
                }
                _ => {}
            }
        }
        Ok(SiteSettings {
            site_title: title,
            site_description: description,
        })
    }

    /// Get the currently authenticated user, or null.
    async fn me(&self, ctx: &Context<'_>) -> Option<User> {
        ctx.data_opt::<AuthUser>().map(|u| User {
            id: u.user_id.clone(),
            username: u.username.clone(),
            display_name: u.username.clone(),
            role: u.role.clone(),
            created_at: String::new(),
        })
    }
}
