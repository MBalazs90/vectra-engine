use std::sync::Arc;

use async_graphql::{Context, Object, Result, SimpleObject};

use crate::auth::middleware::require_auth;
use crate::auth::session::AuthUser;
use crate::db::DynDb;
use crate::graphql::types::*;
use crate::services::{
    ai_metadata::AiMetadataService, analytics, embedding::EmbeddingService, post_service,
};

pub struct QueryRoot;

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
            Some("site_title") => {
                title = row.get_string("value").unwrap_or(title);
            }
            Some("site_description") => {
                description = row.get_string("value").unwrap_or(description);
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

#[derive(SimpleObject)]
pub struct SearchResultItem {
    pub post: Post,
    pub score: f32,
}

#[Object]
impl QueryRoot {
    /// List posts with optional filtering and pagination.
    #[allow(clippy::too_many_arguments)]
    async fn posts(
        &self,
        ctx: &Context<'_>,
        status: Option<PostStatus>,
        category_slug: Option<String>,
        tag_slug: Option<String>,
        search: Option<String>,
        sort_field: Option<PostSortField>,
        sort_direction: Option<SortDirection>,
        #[graphql(default = 20)] limit: i32,
        #[graphql(default = 0)] offset: i32,
    ) -> Result<PostConnection> {
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::list_posts(
            db,
            post_service::ListPostsOptions {
                status,
                category_slug,
                tag_slug,
                search,
                sort_field,
                sort_direction,
                limit: limit as i64,
                offset: offset as i64,
            },
        )
        .await?)
    }

    /// Get a single post by slug.
    async fn post(&self, ctx: &Context<'_>, slug: String) -> Result<Option<Post>> {
        let db = ctx.data::<DynDb>()?;
        let post = post_service::get_post_by_slug(db, &slug).await?;
        Ok(post.and_then(|post| {
            if post.status == PostStatus::Published {
                Some(post)
            } else {
                None
            }
        }))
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

    /// Admin dashboard snapshot (requires authentication).
    async fn admin_dashboard(
        &self,
        ctx: &Context<'_>,
        #[graphql(default = 7)] traffic_days: i32,
    ) -> Result<AdminDashboard> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;

        let total_posts = post_service::list_posts(
            db,
            post_service::ListPostsOptions {
                limit: 1,
                offset: 0,
                ..Default::default()
            },
        )
        .await?;
        let published_posts = post_service::list_posts(
            db,
            post_service::ListPostsOptions {
                status: Some(PostStatus::Published),
                limit: 1,
                offset: 0,
                ..Default::default()
            },
        )
        .await?;
        let scheduled_posts = post_service::list_posts(
            db,
            post_service::ListPostsOptions {
                status: Some(PostStatus::Scheduled),
                limit: 1,
                offset: 0,
                ..Default::default()
            },
        )
        .await?;
        let draft_posts = post_service::list_posts(
            db,
            post_service::ListPostsOptions {
                status: Some(PostStatus::Draft),
                limit: 1,
                offset: 0,
                ..Default::default()
            },
        )
        .await?;
        let recent_drafts = post_service::list_posts(
            db,
            post_service::ListPostsOptions {
                status: Some(PostStatus::Draft),
                limit: 5,
                offset: 0,
                ..Default::default()
            },
        )
        .await?;
        let recent_published = post_service::list_posts(
            db,
            post_service::ListPostsOptions {
                status: Some(PostStatus::Published),
                limit: 5,
                offset: 0,
                ..Default::default()
            },
        )
        .await?;
        let recent_scheduled = post_service::list_posts(
            db,
            post_service::ListPostsOptions {
                status: Some(PostStatus::Scheduled),
                limit: 5,
                offset: 0,
                sort_field: Some(PostSortField::PublishedAt),
                sort_direction: Some(SortDirection::Asc),
                ..Default::default()
            },
        )
        .await?;
        let categories = post_service::list_categories(db).await?;
        let tags = post_service::list_tags(db).await?;

        let days = (traffic_days as i64).clamp(1, 365);
        let traffic_summary = analytics::traffic_summary(db, days).await?;
        let top_pages = analytics::top_pages(db, days).await?;
        let top_page = top_pages.first();

        let indexed_posts = db
            .query("SELECT COUNT(*) as cnt FROM embedding_sync", vec![])
            .await?
            .first()
            .and_then(|row| row.get_i64("cnt"))
            .unwrap_or(0);

        let backend_version = env!("CARGO_PKG_VERSION").to_string();
        let deployment_version = std::env::var("APP_VERSION")
            .or_else(|_| std::env::var("GIT_SHA"))
            .unwrap_or_else(|_| backend_version.clone());
        let environment = std::env::var("APP_ENV").unwrap_or_else(|_| "default".to_string());

        Ok(AdminDashboard {
            counts: AdminDashboardCounts {
                total_posts: total_posts.total_count,
                published_posts: published_posts.total_count,
                scheduled_posts: scheduled_posts.total_count,
                draft_posts: draft_posts.total_count,
                categories: categories.len() as i64,
                tags: tags.len() as i64,
            },
            recent_drafts: recent_drafts.nodes,
            recent_scheduled: recent_scheduled.nodes,
            recent_published: recent_published.nodes,
            traffic: AdminTrafficSnapshot {
                total_views: traffic_summary.total_views,
                unique_visitors: traffic_summary.unique_visitors,
                avg_read_time: traffic_summary.avg_read_time,
                top_page_path: top_page.map(|page| page.page_path.clone()),
                top_page_views: top_page.map(|page| page.views).unwrap_or(0),
            },
            health: AdminSiteHealth {
                semantic_search_enabled: ctx.data_opt::<Arc<EmbeddingService>>().is_some(),
                ai_metadata_enabled: ctx.data_opt::<Arc<AiMetadataService>>().is_some(),
                indexed_posts,
                backend_version,
                deployment_version,
                environment,
            },
        })
    }

    async fn post_revisions(
        &self,
        ctx: &Context<'_>,
        post_id: String,
        #[graphql(default = 10)] limit: i32,
    ) -> Result<Vec<PostRevision>> {
        require_auth(ctx)?;
        let db = ctx.data::<DynDb>()?;
        Ok(post_service::list_post_revisions(db, &post_id, limit as i64).await?)
    }

    /// Suggest SEO-friendly tags for an article draft (requires authentication).
    async fn suggest_tags(
        &self,
        ctx: &Context<'_>,
        title: String,
        excerpt: Option<String>,
        content_markdown: String,
    ) -> Result<Vec<TagSuggestion>> {
        require_auth(ctx)?;
        let ai = ctx
            .data_opt::<Arc<AiMetadataService>>()
            .ok_or("AI tag suggestions are not configured")?;
        let db = ctx.data::<DynDb>()?;
        let existing_tags = post_service::list_tags(db).await?;
        Ok(ai
            .suggest_tags(
                &title,
                excerpt.as_deref().unwrap_or(""),
                &content_markdown,
                &existing_tags,
            )
            .await?)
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
        Ok(load_site_settings(&rows))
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
