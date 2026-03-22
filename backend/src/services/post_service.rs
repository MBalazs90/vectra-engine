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

#[derive(Debug, Clone)]
pub struct PostRevisionSnapshotInput {
    pub title: String,
    pub slug: String,
    pub content_markdown: String,
    pub excerpt: String,
    pub category_id: Option<String>,
    pub tag_ids: Vec<String>,
    pub seo_checklist: Option<SeoChecklistInput>,
}

fn row_to_post_revision(row: &Row) -> PostRevision {
    let seo_checklist = row
        .get_string("seo_checklist_json")
        .and_then(|json| serde_json::from_str::<SeoChecklist>(&json).ok());
    let tag_ids = row
        .get_string("tag_ids_json")
        .and_then(|json| serde_json::from_str::<Vec<String>>(&json).ok())
        .unwrap_or_default();

    PostRevision {
        id: row.get_string("id").unwrap_or_default(),
        post_id: row.get_string("post_id").unwrap_or_default(),
        title: row.get_string("title").unwrap_or_default(),
        slug: row.get_string("slug").unwrap_or_default(),
        content_markdown: row.get_string("content_markdown").unwrap_or_default(),
        excerpt: row.get_string("excerpt").unwrap_or_default(),
        category_id: row.get_string("category_id"),
        tag_ids,
        seo_checklist,
        source_status: PostStatus::from_str(row.get_str("source_status").unwrap_or("draft")),
        kind: PostRevisionKind::from_str(row.get_str("revision_kind").unwrap_or("manual")),
        created_at: row.get_string("created_at").unwrap_or_default(),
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

#[derive(Debug, Clone, Default)]
pub struct ListPostsOptions {
    pub status: Option<PostStatus>,
    pub category_slug: Option<String>,
    pub tag_slug: Option<String>,
    pub search: Option<String>,
    pub sort_field: Option<PostSortField>,
    pub sort_direction: Option<SortDirection>,
    pub limit: i64,
    pub offset: i64,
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

fn current_category_id(post: &Post) -> Option<String> {
    post.category.as_ref().map(|category| category.id.clone())
}

fn current_tag_ids(post: &Post) -> Vec<String> {
    let mut ids: Vec<String> = post.tags.iter().map(|tag| tag.id.clone()).collect();
    ids.sort();
    ids
}

fn seo_checklist_to_json(checklist: Option<&SeoChecklist>) -> anyhow::Result<Option<String>> {
    checklist
        .map(serde_json::to_string)
        .transpose()
        .map_err(Into::into)
}

async fn get_post_revision_by_id(
    db: &DynDb,
    revision_id: &str,
) -> anyhow::Result<Option<PostRevision>> {
    let rows = db
        .query(
            "SELECT * FROM post_revisions WHERE id = ?1",
            vec![DbValue::Text(revision_id.to_string())],
        )
        .await?;
    Ok(rows.first().map(row_to_post_revision))
}

fn revision_to_update_input(revision: &PostRevision) -> UpdatePostInput {
    UpdatePostInput {
        title: Some(revision.title.clone()),
        slug: Some(revision.slug.clone()),
        content_markdown: Some(revision.content_markdown.clone()),
        excerpt: Some(revision.excerpt.clone()),
        category_id: revision.category_id.clone(),
        tag_ids: Some(revision.tag_ids.clone()),
        seo_checklist: revision
            .seo_checklist
            .as_ref()
            .map(|checklist| SeoChecklistInput {
                intent_covered: checklist.intent_covered,
                original_insight: checklist.original_insight,
                firsthand_experience: checklist.firsthand_experience,
                evidence_and_sources: checklist.evidence_and_sources,
                clear_title_and_description: checklist.clear_title_and_description,
                internal_links_added: checklist.internal_links_added,
                notes: checklist.notes.clone(),
            }),
    }
}

async fn persist_post_revision(
    db: &DynDb,
    post_id: &str,
    snapshot: &PostRevisionSnapshotInput,
    source_status: PostStatus,
    kind: PostRevisionKind,
) -> anyhow::Result<PostRevision> {
    let seo_checklist_json = match &snapshot.seo_checklist {
        Some(checklist) => Some(serde_json::to_string(checklist)?),
        None => None,
    };
    let tag_ids_json = serde_json::to_string(&snapshot.tag_ids)?;

    let revision_id = if kind == PostRevisionKind::Autosave {
        let existing = db
            .query(
                "SELECT id
                 FROM post_revisions
                 WHERE post_id = ?1 AND revision_kind = 'autosave'
                 ORDER BY created_at DESC
                 LIMIT 1",
                vec![DbValue::Text(post_id.to_string())],
            )
            .await?;

        if let Some(row) = existing.first() {
            let id = row.get_string("id").unwrap_or_default();
            db.execute(
                "UPDATE post_revisions
                 SET title = ?1,
                     slug = ?2,
                     content_markdown = ?3,
                     excerpt = ?4,
                     category_id = ?5,
                     tag_ids_json = ?6,
                     seo_checklist_json = ?7,
                     source_status = ?8,
                     created_at = datetime('now')
                 WHERE id = ?9",
                vec![
                    DbValue::Text(snapshot.title.clone()),
                    DbValue::Text(snapshot.slug.clone()),
                    DbValue::Text(snapshot.content_markdown.clone()),
                    DbValue::Text(snapshot.excerpt.clone()),
                    snapshot
                        .category_id
                        .clone()
                        .map(DbValue::Text)
                        .unwrap_or(DbValue::Null),
                    DbValue::Text(tag_ids_json),
                    seo_checklist_json
                        .clone()
                        .map(DbValue::Text)
                        .unwrap_or(DbValue::Null),
                    DbValue::Text(source_status.as_str().to_string()),
                    DbValue::Text(id.clone()),
                ],
            )
            .await?;
            id
        } else {
            let id = uuid::Uuid::new_v4().to_string();
            db.execute(
                "INSERT INTO post_revisions (
                    id, post_id, title, slug, content_markdown, excerpt,
                    category_id, tag_ids_json, seo_checklist_json, source_status, revision_kind
                 ) VALUES (
                    ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11
                 )",
                vec![
                    DbValue::Text(id.clone()),
                    DbValue::Text(post_id.to_string()),
                    DbValue::Text(snapshot.title.clone()),
                    DbValue::Text(snapshot.slug.clone()),
                    DbValue::Text(snapshot.content_markdown.clone()),
                    DbValue::Text(snapshot.excerpt.clone()),
                    snapshot
                        .category_id
                        .clone()
                        .map(DbValue::Text)
                        .unwrap_or(DbValue::Null),
                    DbValue::Text(tag_ids_json),
                    seo_checklist_json
                        .clone()
                        .map(DbValue::Text)
                        .unwrap_or(DbValue::Null),
                    DbValue::Text(source_status.as_str().to_string()),
                    DbValue::Text(kind.as_str().to_string()),
                ],
            )
            .await?;
            id
        }
    } else {
        let id = uuid::Uuid::new_v4().to_string();
        db.execute(
            "INSERT INTO post_revisions (
                id, post_id, title, slug, content_markdown, excerpt,
                category_id, tag_ids_json, seo_checklist_json, source_status, revision_kind
             ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11
             )",
            vec![
                DbValue::Text(id.clone()),
                DbValue::Text(post_id.to_string()),
                DbValue::Text(snapshot.title.clone()),
                DbValue::Text(snapshot.slug.clone()),
                DbValue::Text(snapshot.content_markdown.clone()),
                DbValue::Text(snapshot.excerpt.clone()),
                snapshot
                    .category_id
                    .clone()
                    .map(DbValue::Text)
                    .unwrap_or(DbValue::Null),
                DbValue::Text(tag_ids_json),
                seo_checklist_json
                    .clone()
                    .map(DbValue::Text)
                    .unwrap_or(DbValue::Null),
                DbValue::Text(source_status.as_str().to_string()),
                DbValue::Text(kind.as_str().to_string()),
            ],
        )
        .await?;
        id
    };

    get_post_revision_by_id(db, &revision_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Revision not found after save"))
}

pub async fn list_posts(db: &DynDb, options: ListPostsOptions) -> anyhow::Result<PostConnection> {
    let ListPostsOptions {
        status,
        category_slug,
        tag_slug,
        search,
        sort_field,
        sort_direction,
        limit,
        offset,
    } = options;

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
    if let Some(search) = search
        .as_ref()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
    {
        where_clauses.push(format!(
            "(p.title LIKE ?{param_idx} OR p.slug LIKE ?{param_idx} OR p.excerpt LIKE ?{param_idx})"
        ));
        params.push(DbValue::Text(format!("%{search}%")));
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

    let sort_column = match sort_field.unwrap_or(PostSortField::UpdatedAt) {
        PostSortField::CreatedAt => "p.created_at",
        PostSortField::UpdatedAt => "p.updated_at",
        PostSortField::PublishedAt => "COALESCE(p.published_at, '')",
        PostSortField::Title => "LOWER(p.title)",
        PostSortField::Status => "p.status",
    };
    let sort_dir = match sort_direction.unwrap_or(SortDirection::Desc) {
        SortDirection::Asc => "ASC",
        SortDirection::Desc => "DESC",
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
         ORDER BY {sort_column} {sort_dir}, p.updated_at DESC LIMIT ?{param_idx} OFFSET ?{}",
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

pub async fn duplicate_post(db: &DynDb, id: &str) -> anyhow::Result<Post> {
    let existing = get_post_by_id(db, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Post not found"))?;

    let duplicate_title = format!("{} (Copy)", existing.title);
    let duplicate_slug = suggest_available_post_slug(db, &existing.slug, None).await?;
    let duplicate_id = uuid::Uuid::new_v4().to_string();
    let seo_checklist = existing
        .seo_checklist
        .as_ref()
        .map(serde_json::to_string)
        .transpose()?;
    let author_id = existing
        .author
        .as_ref()
        .map(|author| author.id.clone())
        .ok_or_else(|| anyhow::anyhow!("Post author missing"))?;

    db.execute(
        "INSERT INTO posts (
            id, title, slug, content_markdown, content_html, excerpt, status,
            author_id, category_id, seo_checklist_json, created_at, updated_at
         ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, 'draft',
            ?7, ?8, ?9, datetime('now'), datetime('now')
         )",
        vec![
            DbValue::Text(duplicate_id.clone()),
            DbValue::Text(duplicate_title),
            DbValue::Text(duplicate_slug),
            DbValue::Text(existing.content_markdown.clone()),
            DbValue::Text(existing.content_html.clone()),
            DbValue::Text(existing.excerpt.clone()),
            DbValue::Text(author_id),
            existing
                .category
                .as_ref()
                .map(|category| DbValue::Text(category.id.clone()))
                .unwrap_or(DbValue::Null),
            seo_checklist.map(DbValue::Text).unwrap_or(DbValue::Null),
        ],
    )
    .await?;

    for tag in existing.tags {
        db.execute(
            "INSERT INTO post_tags (post_id, tag_id) VALUES (?1, ?2)",
            vec![
                DbValue::Text(duplicate_id.clone()),
                DbValue::Text(tag.id.clone()),
            ],
        )
        .await?;
    }

    get_post_by_id(db, &duplicate_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Failed to fetch duplicated post"))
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

pub async fn list_post_revisions(
    db: &DynDb,
    post_id: &str,
    limit: i64,
) -> anyhow::Result<Vec<PostRevision>> {
    let rows = db
        .query(
            "SELECT *
             FROM post_revisions
             WHERE post_id = ?1
             ORDER BY created_at DESC
             LIMIT ?2",
            vec![
                DbValue::Text(post_id.to_string()),
                DbValue::Integer(limit.max(1)),
            ],
        )
        .await?;
    Ok(rows.iter().map(row_to_post_revision).collect())
}

pub async fn save_post_revision(
    db: &DynDb,
    id: &str,
    input: UpdatePostInput,
    kind: PostRevisionKind,
) -> anyhow::Result<PostRevision> {
    let existing = get_post_by_id(db, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Post not found"))?;
    let existing_title = existing.title.clone();
    let existing_slug = existing.slug.clone();
    let existing_content_markdown = existing.content_markdown.clone();
    let existing_excerpt = existing.excerpt.clone();
    let existing_category_id = current_category_id(&existing);
    let existing_tag_ids = current_tag_ids(&existing);
    let existing_seo_checklist =
        existing
            .seo_checklist
            .as_ref()
            .map(|checklist| SeoChecklistInput {
                intent_covered: checklist.intent_covered,
                original_insight: checklist.original_insight,
                firsthand_experience: checklist.firsthand_experience,
                evidence_and_sources: checklist.evidence_and_sources,
                clear_title_and_description: checklist.clear_title_and_description,
                internal_links_added: checklist.internal_links_added,
                notes: checklist.notes.clone(),
            });

    let snapshot = PostRevisionSnapshotInput {
        title: input.title.unwrap_or(existing_title),
        slug: input.slug.unwrap_or(existing_slug),
        content_markdown: input.content_markdown.unwrap_or(existing_content_markdown),
        excerpt: input.excerpt.unwrap_or(existing_excerpt),
        category_id: input.category_id.or(existing_category_id),
        tag_ids: input.tag_ids.unwrap_or(existing_tag_ids),
        seo_checklist: match input.seo_checklist {
            Some(checklist) => Some(checklist),
            None => existing_seo_checklist,
        },
    };

    persist_post_revision(db, id, &snapshot, existing.status, kind).await
}

pub async fn restore_post_revision(
    db: &DynDb,
    post_id: &str,
    revision_id: &str,
) -> anyhow::Result<Post> {
    let revision = get_post_revision_by_id(db, revision_id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Revision not found"))?;

    if revision.post_id != post_id {
        return Err(anyhow::anyhow!("Revision does not belong to this post"));
    }

    update_post(db, post_id, revision_to_update_input(&revision)).await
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
    let existing_title = existing.title.clone();
    let existing_slug = existing.slug.clone();
    let existing_content_markdown = existing.content_markdown.clone();
    let existing_excerpt = existing.excerpt.clone();
    let existing_category_id = current_category_id(&existing);
    let existing_tag_ids = current_tag_ids(&existing);
    let existing_seo_checklist = seo_checklist_to_json(existing.seo_checklist.as_ref())?;

    let title = input.title.unwrap_or(existing_title.clone());
    let slug = input.slug.unwrap_or(existing_slug.clone());
    let content_md = input
        .content_markdown
        .unwrap_or(existing_content_markdown.clone());
    let html = render_html(&content_md);
    let excerpt = input.excerpt.unwrap_or(existing_excerpt.clone());
    let category_id = input.category_id.or(existing_category_id.clone());
    let mut tag_ids = input.tag_ids.unwrap_or_else(|| existing_tag_ids.clone());
    tag_ids.sort();
    let seo_checklist = match input.seo_checklist {
        Some(checklist) => Some(serde_json::to_string(&checklist)?),
        None => existing_seo_checklist.clone(),
    };
    let has_changes = title != existing.title
        || slug != existing.slug
        || content_md != existing.content_markdown
        || excerpt != existing.excerpt
        || category_id != existing_category_id
        || tag_ids != existing_tag_ids
        || seo_checklist != existing_seo_checklist;

    if existing.status == PostStatus::Published && has_changes {
        persist_post_revision(
            db,
            id,
            &PostRevisionSnapshotInput {
                title: existing.title.clone(),
                slug: existing.slug.clone(),
                content_markdown: existing.content_markdown.clone(),
                excerpt: existing.excerpt.clone(),
                category_id: current_category_id(&existing),
                tag_ids: current_tag_ids(&existing),
                seo_checklist: existing
                    .seo_checklist
                    .as_ref()
                    .map(|checklist| SeoChecklistInput {
                        intent_covered: checklist.intent_covered,
                        original_insight: checklist.original_insight,
                        firsthand_experience: checklist.firsthand_experience,
                        evidence_and_sources: checklist.evidence_and_sources,
                        clear_title_and_description: checklist.clear_title_and_description,
                        internal_links_added: checklist.internal_links_added,
                        notes: checklist.notes.clone(),
                    }),
            },
            existing.status,
            PostRevisionKind::Manual,
        )
        .await?;
    }

    db.execute(
        "UPDATE posts SET title = ?1, slug = ?2, content_markdown = ?3, content_html = ?4,
         excerpt = ?5, category_id = ?6, seo_checklist_json = ?7, updated_at = datetime('now') WHERE id = ?8",
        vec![
            DbValue::Text(title),
            DbValue::Text(slug),
            DbValue::Text(content_md),
            DbValue::Text(html),
            DbValue::Text(excerpt),
            category_id.clone().map(DbValue::Text).unwrap_or(DbValue::Null),
            seo_checklist.map_or(DbValue::Null, DbValue::Text),
            DbValue::Text(id.to_string()),
        ],
    )
    .await?;

    // Update tags if provided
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

pub async fn bulk_delete_posts(db: &DynDb, ids: &[String]) -> anyhow::Result<i64> {
    let mut affected = 0;
    for id in ids {
        if delete_post(db, id).await? {
            affected += 1;
        }
    }
    Ok(affected)
}

pub async fn schedule_post(db: &DynDb, id: &str, publish_at: &str) -> anyhow::Result<Post> {
    db.execute(
        "UPDATE posts
         SET status = 'scheduled', published_at = ?1, updated_at = datetime('now')
         WHERE id = ?2",
        vec![
            DbValue::Text(publish_at.to_string()),
            DbValue::Text(id.to_string()),
        ],
    )
    .await?;

    get_post_by_id(db, id)
        .await?
        .ok_or_else(|| anyhow::anyhow!("Post not found"))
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

pub async fn bulk_publish_posts(db: &DynDb, ids: &[String]) -> anyhow::Result<i64> {
    let mut affected = 0;
    for id in ids {
        publish_post(db, id).await?;
        affected += 1;
    }
    Ok(affected)
}

pub async fn publish_due_scheduled_posts(db: &DynDb) -> anyhow::Result<Vec<Post>> {
    let rows = db
        .query(
            "SELECT id
             FROM posts
             WHERE status = 'scheduled'
               AND published_at IS NOT NULL
               AND published_at <= datetime('now')
             ORDER BY published_at ASC",
            vec![],
        )
        .await?;

    let mut published = Vec::new();
    for row in rows {
        let Some(id) = row.get_string("id") else {
            continue;
        };

        db.execute(
            "UPDATE posts
             SET status = 'published', updated_at = datetime('now')
             WHERE id = ?1 AND status = 'scheduled'",
            vec![DbValue::Text(id.clone())],
        )
        .await?;

        if let Some(post) = get_post_by_id(db, &id).await? {
            published.push(post);
        }
    }

    Ok(published)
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

pub async fn bulk_unpublish_posts(db: &DynDb, ids: &[String]) -> anyhow::Result<i64> {
    let mut affected = 0;
    for id in ids {
        unpublish_post(db, id).await?;
        affected += 1;
    }
    Ok(affected)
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
