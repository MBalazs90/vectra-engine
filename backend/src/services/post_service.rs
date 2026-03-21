use std::path::Path;

use crate::db::{DbValue, DynDb, Row};
use crate::graphql::types::*;
use crate::services::markdown;

fn upload_dir() -> &'static Path {
    Path::new("uploads")
}

fn cdn_base() -> Option<String> {
    std::env::var("CDN_URL")
        .ok()
        .map(|u| u.trim_end_matches('/').to_string())
}

fn render_html(md: &str) -> String {
    markdown::markdown_to_html_with_upload_dir(md, Some(upload_dir()), cdn_base().as_deref())
}

fn row_to_post(row: &Row) -> Post {
    let seo_checklist = row
        .get_string("seo_checklist_json")
        .and_then(|json| serde_json::from_str::<SeoChecklist>(&json).ok());

    Post {
        id: row.get_string("id").unwrap_or_default(),
        title: row.get_string("title").unwrap_or_default(),
        slug: row.get_string("slug").unwrap_or_default(),
        content_markdown: row.get_string("content_markdown").unwrap_or_default(),
        content_html: row.get_string("content_html").unwrap_or_default(),
        excerpt: row.get_string("excerpt").unwrap_or_default(),
        status: PostStatus::from_str(row.get_str("status").unwrap_or("draft")),
        author: None,
        category: None,
        tags: vec![],
        published_at: row.get_string("published_at"),
        created_at: row.get_string("created_at").unwrap_or_default(),
        updated_at: row.get_string("updated_at").unwrap_or_default(),
        seo_title: row.get_string("seo_title"),
        meta_description: row.get_string("meta_description"),
        json_ld: row.get_string("json_ld"),
        og_image_alt: row.get_string("og_image_alt"),
        seo_checklist,
    }
}

fn serialize_seo_checklist(checklist: Option<SeoChecklistInput>) -> anyhow::Result<DbValue> {
    match checklist {
        Some(checklist) => Ok(DbValue::Text(serde_json::to_string(&checklist)?)),
        None => Ok(DbValue::Null),
    }
}

fn row_to_user(row: &Row) -> User {
    User {
        id: row.get_string("id").unwrap_or_default(),
        username: row.get_string("username").unwrap_or_default(),
        display_name: row.get_string("display_name").unwrap_or_default(),
        role: row.get_string("role").unwrap_or_default(),
        created_at: row.get_string("created_at").unwrap_or_default(),
    }
}

fn row_to_category(row: &Row) -> Category {
    Category {
        id: row.get_string("id").unwrap_or_default(),
        name: row.get_string("name").unwrap_or_default(),
        slug: row.get_string("slug").unwrap_or_default(),
        description: row.get_string("description"),
    }
}

fn row_to_tag(row: &Row) -> Tag {
    Tag {
        id: row.get_string("id").unwrap_or_default(),
        name: row.get_string("name").unwrap_or_default(),
        slug: row.get_string("slug").unwrap_or_default(),
    }
}

/// Hydrate a post with its author, category, and tags.
async fn hydrate_post(db: &DynDb, mut post: Post) -> anyhow::Result<Post> {
    // Author
    let author_rows = db
        .query(
            "SELECT u.id, u.username, u.display_name, u.role, u.created_at
             FROM users u JOIN posts p ON p.author_id = u.id WHERE p.id = ?1",
            vec![DbValue::Text(post.id.clone())],
        )
        .await?;
    if let Some(row) = author_rows.first() {
        post.author = Some(row_to_user(row));
    }

    // Category
    if let Some(cat_id_row) = db
        .query(
            "SELECT c.id, c.name, c.slug, c.description
             FROM categories c JOIN posts p ON p.category_id = c.id WHERE p.id = ?1",
            vec![DbValue::Text(post.id.clone())],
        )
        .await?
        .first()
    {
        post.category = Some(row_to_category(cat_id_row));
    }

    // Tags
    let tag_rows = db
        .query(
            "SELECT t.id, t.name, t.slug
             FROM tags t JOIN post_tags pt ON pt.tag_id = t.id WHERE pt.post_id = ?1",
            vec![DbValue::Text(post.id.clone())],
        )
        .await?;
    post.tags = tag_rows.iter().map(row_to_tag).collect();

    Ok(post)
}

pub async fn list_posts(
    db: &DynDb,
    status: Option<PostStatus>,
    category_slug: Option<String>,
    tag_slug: Option<String>,
    limit: i64,
    offset: i64,
) -> anyhow::Result<PostConnection> {
    let mut where_clauses = vec!["1=1".to_string()];
    let mut params: Vec<DbValue> = vec![];
    let mut param_idx = 1;

    if let Some(s) = &status {
        where_clauses.push(format!("p.status = ?{param_idx}"));
        params.push(DbValue::Text(s.as_str().to_string()));
        param_idx += 1;
    }
    if let Some(cs) = &category_slug {
        where_clauses.push(format!("c.slug = ?{param_idx}"));
        params.push(DbValue::Text(cs.clone()));
        param_idx += 1;
    }
    if let Some(ts) = &tag_slug {
        where_clauses.push(format!("t.slug = ?{param_idx}"));
        params.push(DbValue::Text(ts.clone()));
        param_idx += 1;
    }

    let where_sql = where_clauses.join(" AND ");

    let join_sql = if category_slug.is_some() {
        "LEFT JOIN categories c ON p.category_id = c.id"
    } else {
        ""
    };
    let tag_join = if tag_slug.is_some() {
        "JOIN post_tags pt ON pt.post_id = p.id JOIN tags t ON t.id = pt.tag_id"
    } else {
        ""
    };

    // Count
    let count_sql = format!(
        "SELECT COUNT(DISTINCT p.id) as cnt FROM posts p {join_sql} {tag_join} WHERE {where_sql}"
    );
    let count_rows = db.query(&count_sql, params.clone()).await?;
    let total_count = count_rows
        .first()
        .and_then(|r| r.get_i64("cnt"))
        .unwrap_or(0);

    // Fetch
    params.push(DbValue::Integer(limit));
    params.push(DbValue::Integer(offset));
    let query_sql = format!(
        "SELECT DISTINCT p.* FROM posts p {join_sql} {tag_join} WHERE {where_sql}
         ORDER BY p.created_at DESC LIMIT ?{param_idx} OFFSET ?{}",
        param_idx + 1
    );

    let rows = db.query(&query_sql, params).await?;
    let mut posts = Vec::new();
    for row in &rows {
        let post = row_to_post(row);
        posts.push(hydrate_post(db, post).await?);
    }

    let has_next_page = (offset + limit) < total_count;
    Ok(PostConnection {
        nodes: posts,
        total_count,
        has_next_page,
    })
}

pub async fn get_post_by_slug(db: &DynDb, slug: &str) -> anyhow::Result<Option<Post>> {
    let rows = db
        .query(
            "SELECT * FROM posts WHERE slug = ?1",
            vec![DbValue::Text(slug.to_string())],
        )
        .await?;
    match rows.first() {
        Some(row) => Ok(Some(hydrate_post(db, row_to_post(row)).await?)),
        None => Ok(None),
    }
}

pub async fn get_post_by_id(db: &DynDb, id: &str) -> anyhow::Result<Option<Post>> {
    let rows = db
        .query(
            "SELECT * FROM posts WHERE id = ?1",
            vec![DbValue::Text(id.to_string())],
        )
        .await?;
    match rows.first() {
        Some(row) => Ok(Some(hydrate_post(db, row_to_post(row)).await?)),
        None => Ok(None),
    }
}

pub async fn post_slug_taken(
    db: &DynDb,
    slug: &str,
    exclude_post_id: Option<&str>,
) -> anyhow::Result<bool> {
    let rows = if let Some(exclude_post_id) = exclude_post_id {
        db.query(
            "SELECT id FROM posts WHERE slug = ?1 AND id != ?2 LIMIT 1",
            vec![
                DbValue::Text(slug.to_string()),
                DbValue::Text(exclude_post_id.to_string()),
            ],
        )
        .await?
    } else {
        db.query(
            "SELECT id FROM posts WHERE slug = ?1 LIMIT 1",
            vec![DbValue::Text(slug.to_string())],
        )
        .await?
    };

    Ok(!rows.is_empty())
}

pub async fn suggest_available_post_slug(
    db: &DynDb,
    base_slug: &str,
    exclude_post_id: Option<&str>,
) -> anyhow::Result<String> {
    if !post_slug_taken(db, base_slug, exclude_post_id).await? {
        return Ok(base_slug.to_string());
    }

    let mut suffix = 2;
    loop {
        let candidate = format!("{base_slug}-{suffix}");
        if !post_slug_taken(db, &candidate, exclude_post_id).await? {
            return Ok(candidate);
        }
        suffix += 1;
    }
}

pub async fn create_post(
    db: &DynDb,
    input: CreatePostInput,
    author_id: &str,
) -> anyhow::Result<Post> {
    let id = uuid::Uuid::new_v4().to_string();
    let html = render_html(&input.content_markdown);
    let excerpt = input.excerpt.unwrap_or_default();
    let seo_checklist = serialize_seo_checklist(input.seo_checklist)?;

    db.execute(
        "INSERT INTO posts (id, title, slug, content_markdown, content_html, excerpt, author_id, category_id, seo_checklist_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        vec![
            DbValue::Text(id.clone()),
            DbValue::Text(input.title),
            DbValue::Text(input.slug),
            DbValue::Text(input.content_markdown),
            DbValue::Text(html),
            DbValue::Text(excerpt),
            DbValue::Text(author_id.to_string()),
            input.category_id.map_or(DbValue::Null, DbValue::Text),
            seo_checklist,
        ],
    )
    .await?;

    // Insert tags
    if let Some(tag_ids) = input.tag_ids {
        for tag_id in tag_ids {
            db.execute(
                "INSERT INTO post_tags (post_id, tag_id) VALUES (?1, ?2)",
                vec![DbValue::Text(id.clone()), DbValue::Text(tag_id)],
            )
            .await?;
        }
    }

    get_post_by_id(db, &id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Failed to fetch created post"))
}

pub async fn update_post(db: &DynDb, id: &str, input: UpdatePostInput) -> anyhow::Result<Post> {
    // Fetch existing post first
    let existing = get_post_by_id(db, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Post not found"))?;

    let title = input.title.unwrap_or(existing.title);
    let slug = input.slug.unwrap_or(existing.slug);
    let content_md = input.content_markdown.unwrap_or(existing.content_markdown);
    let html = render_html(&content_md);
    let excerpt = input.excerpt.unwrap_or(existing.excerpt);
    let seo_checklist = match input.seo_checklist {
        Some(checklist) => Some(serde_json::to_string(&checklist)?),
        None => existing
            .seo_checklist
            .as_ref()
            .map(serde_json::to_string)
            .transpose()?,
    };

    db.execute(
        "UPDATE posts SET title = ?1, slug = ?2, content_markdown = ?3, content_html = ?4,
         excerpt = ?5, category_id = ?6, seo_checklist_json = ?7, updated_at = datetime('now') WHERE id = ?8",
        vec![
            DbValue::Text(title),
            DbValue::Text(slug),
            DbValue::Text(content_md),
            DbValue::Text(html),
            DbValue::Text(excerpt),
            input.category_id.map_or(
                existing
                    .category
                    .map_or(DbValue::Null, |c| DbValue::Text(c.id)),
                DbValue::Text,
            ),
            seo_checklist.map_or(DbValue::Null, DbValue::Text),
            DbValue::Text(id.to_string()),
        ],
    )
    .await?;

    // Update tags if provided
    if let Some(tag_ids) = input.tag_ids {
        db.execute(
            "DELETE FROM post_tags WHERE post_id = ?1",
            vec![DbValue::Text(id.to_string())],
        )
        .await?;
        for tag_id in tag_ids {
            db.execute(
                "INSERT INTO post_tags (post_id, tag_id) VALUES (?1, ?2)",
                vec![DbValue::Text(id.to_string()), DbValue::Text(tag_id)],
            )
            .await?;
        }
    }

    get_post_by_id(db, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Post not found after update"))
}

pub async fn delete_post(db: &DynDb, id: &str) -> anyhow::Result<bool> {
    let affected = db
        .execute(
            "DELETE FROM posts WHERE id = ?1",
            vec![DbValue::Text(id.to_string())],
        )
        .await?;
    Ok(affected > 0)
}

pub async fn publish_post(db: &DynDb, id: &str) -> anyhow::Result<Post> {
    db.execute(
        "UPDATE posts SET status = 'published', published_at = datetime('now'), updated_at = datetime('now') WHERE id = ?1",
        vec![DbValue::Text(id.to_string())],
    )
    .await?;

    get_post_by_id(db, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Post not found"))
}

pub async fn unpublish_post(db: &DynDb, id: &str) -> anyhow::Result<Post> {
    db.execute(
        "UPDATE posts SET status = 'draft', published_at = NULL, updated_at = datetime('now') WHERE id = ?1",
        vec![DbValue::Text(id.to_string())],
    )
    .await?;

    get_post_by_id(db, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Post not found"))
}

// Category operations
pub async fn list_categories(db: &DynDb) -> anyhow::Result<Vec<Category>> {
    let rows = db
        .query("SELECT * FROM categories ORDER BY name", vec![])
        .await?;
    Ok(rows.iter().map(row_to_category).collect())
}

pub async fn create_category(db: &DynDb, input: CreateCategoryInput) -> anyhow::Result<Category> {
    let id = uuid::Uuid::new_v4().to_string();
    db.execute(
        "INSERT INTO categories (id, name, slug, description) VALUES (?1, ?2, ?3, ?4)",
        vec![
            DbValue::Text(id.clone()),
            DbValue::Text(input.name),
            DbValue::Text(input.slug),
            input.description.map_or(DbValue::Null, DbValue::Text),
        ],
    )
    .await?;

    let rows = db
        .query(
            "SELECT * FROM categories WHERE id = ?1",
            vec![DbValue::Text(id)],
        )
        .await?;
    rows.first()
        .map(row_to_category)
        .ok_or_else(|| anyhow::anyhow!("Failed to fetch created category"))
}

pub async fn update_category(
    db: &DynDb,
    id: &str,
    name: &str,
    slug: &str,
    description: Option<&str>,
) -> anyhow::Result<Category> {
    db.execute(
        "UPDATE categories SET name = ?1, slug = ?2, description = ?3 WHERE id = ?4",
        vec![
            DbValue::Text(name.to_string()),
            DbValue::Text(slug.to_string()),
            description.map_or(DbValue::Null, |d| DbValue::Text(d.to_string())),
            DbValue::Text(id.to_string()),
        ],
    )
    .await?;
    let rows = db
        .query(
            "SELECT * FROM categories WHERE id = ?1",
            vec![DbValue::Text(id.to_string())],
        )
        .await?;
    rows.first()
        .map(row_to_category)
        .ok_or_else(|| anyhow::anyhow!("Category not found"))
}

pub async fn delete_category(db: &DynDb, id: &str) -> anyhow::Result<bool> {
    let affected = db
        .execute(
            "DELETE FROM categories WHERE id = ?1",
            vec![DbValue::Text(id.to_string())],
        )
        .await?;
    Ok(affected > 0)
}

// Tag operations
pub async fn list_tags(db: &DynDb) -> anyhow::Result<Vec<Tag>> {
    let rows = db.query("SELECT * FROM tags ORDER BY name", vec![]).await?;
    Ok(rows.iter().map(row_to_tag).collect())
}

pub async fn create_tag(db: &DynDb, input: CreateTagInput) -> anyhow::Result<Tag> {
    let id = uuid::Uuid::new_v4().to_string();
    db.execute(
        "INSERT INTO tags (id, name, slug) VALUES (?1, ?2, ?3)",
        vec![
            DbValue::Text(id.clone()),
            DbValue::Text(input.name),
            DbValue::Text(input.slug),
        ],
    )
    .await?;

    let rows = db
        .query("SELECT * FROM tags WHERE id = ?1", vec![DbValue::Text(id)])
        .await?;
    rows.first()
        .map(row_to_tag)
        .ok_or_else(|| anyhow::anyhow!("Failed to fetch created tag"))
}

pub async fn update_tag(db: &DynDb, id: &str, name: &str, slug: &str) -> anyhow::Result<Tag> {
    db.execute(
        "UPDATE tags SET name = ?1, slug = ?2 WHERE id = ?3",
        vec![
            DbValue::Text(name.to_string()),
            DbValue::Text(slug.to_string()),
            DbValue::Text(id.to_string()),
        ],
    )
    .await?;
    let rows = db
        .query(
            "SELECT * FROM tags WHERE id = ?1",
            vec![DbValue::Text(id.to_string())],
        )
        .await?;
    rows.first()
        .map(row_to_tag)
        .ok_or_else(|| anyhow::anyhow!("Tag not found"))
}

pub async fn delete_tag(db: &DynDb, id: &str) -> anyhow::Result<bool> {
    let affected = db
        .execute(
            "DELETE FROM tags WHERE id = ?1",
            vec![DbValue::Text(id.to_string())],
        )
        .await?;
    Ok(affected > 0)
}
