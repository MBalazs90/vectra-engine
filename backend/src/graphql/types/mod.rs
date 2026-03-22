use async_graphql::{Enum, InputObject, SimpleObject};

#[derive(Debug, Clone, SimpleObject, serde::Serialize, serde::Deserialize)]
pub struct SeoChecklist {
    pub intent_covered: bool,
    pub original_insight: bool,
    pub firsthand_experience: bool,
    pub evidence_and_sources: bool,
    pub clear_title_and_description: bool,
    pub internal_links_added: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, InputObject, serde::Serialize, serde::Deserialize)]
pub struct SeoChecklistInput {
    pub intent_covered: bool,
    pub original_insight: bool,
    pub firsthand_experience: bool,
    pub evidence_and_sources: bool,
    pub clear_title_and_description: bool,
    pub internal_links_added: bool,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct Post {
    pub id: String,
    pub title: String,
    pub slug: String,
    pub content_markdown: String,
    pub content_html: String,
    pub excerpt: String,
    pub status: PostStatus,
    pub author: Option<User>,
    pub category: Option<Category>,
    pub tags: Vec<Tag>,
    pub published_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    /// AI-generated SEO title (populated on publish).
    pub seo_title: Option<String>,
    /// AI-generated meta description.
    pub meta_description: Option<String>,
    /// AI-generated JSON-LD structured data.
    pub json_ld: Option<String>,
    /// AI-generated OG image alt text.
    pub og_image_alt: Option<String>,
    /// Editorial SEO quality checklist maintained in admin.
    pub seo_checklist: Option<SeoChecklist>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum PostStatus {
    Draft,
    Scheduled,
    Published,
}

impl PostStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PostStatus::Draft => "draft",
            PostStatus::Scheduled => "scheduled",
            PostStatus::Published => "published",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "scheduled" => PostStatus::Scheduled,
            "published" => PostStatus::Published,
            _ => PostStatus::Draft,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum PostSortField {
    CreatedAt,
    UpdatedAt,
    PublishedAt,
    Title,
    Status,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum SortDirection {
    Asc,
    Desc,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct User {
    pub id: String,
    pub username: String,
    pub display_name: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct TagSuggestion {
    pub name: String,
    pub slug: String,
    pub reason: Option<String>,
    pub existing: bool,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct AdminDashboardCounts {
    pub total_posts: i64,
    pub published_posts: i64,
    pub scheduled_posts: i64,
    pub draft_posts: i64,
    pub categories: i64,
    pub tags: i64,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct AdminTrafficSnapshot {
    pub total_views: i64,
    pub unique_visitors: i64,
    pub avg_read_time: f64,
    pub top_page_path: Option<String>,
    pub top_page_views: i64,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct AdminSiteHealth {
    pub semantic_search_enabled: bool,
    pub ai_metadata_enabled: bool,
    pub indexed_posts: i64,
    pub backend_version: String,
    pub deployment_version: String,
    pub environment: String,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct AdminDashboard {
    pub counts: AdminDashboardCounts,
    pub recent_drafts: Vec<Post>,
    pub recent_scheduled: Vec<Post>,
    pub recent_published: Vec<Post>,
    pub traffic: AdminTrafficSnapshot,
    pub health: AdminSiteHealth,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
pub enum PostRevisionKind {
    Autosave,
    Manual,
}

impl PostRevisionKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            PostRevisionKind::Autosave => "autosave",
            PostRevisionKind::Manual => "manual",
        }
    }

    pub fn from_str(value: &str) -> Self {
        match value {
            "autosave" => PostRevisionKind::Autosave,
            _ => PostRevisionKind::Manual,
        }
    }
}

#[derive(Debug, Clone, SimpleObject)]
pub struct PostRevision {
    pub id: String,
    pub post_id: String,
    pub title: String,
    pub slug: String,
    pub content_markdown: String,
    pub excerpt: String,
    pub category_id: Option<String>,
    pub tag_ids: Vec<String>,
    pub seo_checklist: Option<SeoChecklist>,
    pub source_status: PostStatus,
    pub kind: PostRevisionKind,
    pub created_at: String,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct PostConnection {
    pub nodes: Vec<Post>,
    pub total_count: i64,
    pub has_next_page: bool,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct BulkMutationResult {
    pub affected_count: i64,
}

#[derive(Debug, InputObject)]
pub struct CreatePostInput {
    pub title: String,
    pub slug: String,
    pub content_markdown: String,
    pub excerpt: Option<String>,
    pub category_id: Option<String>,
    pub tag_ids: Option<Vec<String>>,
    pub seo_checklist: Option<SeoChecklistInput>,
}

#[derive(Debug, InputObject)]
pub struct UpdatePostInput {
    pub title: Option<String>,
    pub slug: Option<String>,
    pub content_markdown: Option<String>,
    pub excerpt: Option<String>,
    pub category_id: Option<String>,
    pub tag_ids: Option<Vec<String>>,
    pub seo_checklist: Option<SeoChecklistInput>,
}

#[derive(Debug, InputObject)]
pub struct CreateCategoryInput {
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
}

#[derive(Debug, InputObject)]
pub struct CreateTagInput {
    pub name: String,
    pub slug: String,
}

#[derive(Debug, Clone, SimpleObject)]
pub struct SiteSettings {
    pub site_title: String,
    pub site_description: String,
    pub social_github: Option<String>,
    pub social_instagram: Option<String>,
    pub social_linkedin: Option<String>,
    pub social_email: Option<String>,
    pub social_x: Option<String>,
    pub social_telegram: Option<String>,
    pub social_mastodon: Option<String>,
    pub social_bluesky: Option<String>,
}
