use super::{DbClient, DbValue};

const MIGRATIONS: &[&str] = &[
    // Migration 1: Core schema
    "
    CREATE TABLE IF NOT EXISTS users (
        id TEXT PRIMARY KEY,
        username TEXT UNIQUE NOT NULL,
        display_name TEXT NOT NULL,
        role TEXT NOT NULL DEFAULT 'author',
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE TABLE IF NOT EXISTS webauthn_credentials (
        id TEXT PRIMARY KEY,
        user_id TEXT NOT NULL REFERENCES users(id) ON DELETE CASCADE,
        credential_json TEXT NOT NULL,
        name TEXT NOT NULL DEFAULT 'default',
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE TABLE IF NOT EXISTS categories (
        id TEXT PRIMARY KEY,
        name TEXT UNIQUE NOT NULL,
        slug TEXT UNIQUE NOT NULL,
        description TEXT
    );

    CREATE TABLE IF NOT EXISTS tags (
        id TEXT PRIMARY KEY,
        name TEXT UNIQUE NOT NULL,
        slug TEXT UNIQUE NOT NULL
    );

    CREATE TABLE IF NOT EXISTS posts (
        id TEXT PRIMARY KEY,
        title TEXT NOT NULL,
        slug TEXT UNIQUE NOT NULL,
        content_markdown TEXT NOT NULL DEFAULT '',
        content_html TEXT NOT NULL DEFAULT '',
        excerpt TEXT NOT NULL DEFAULT '',
        status TEXT NOT NULL DEFAULT 'draft',
        author_id TEXT NOT NULL REFERENCES users(id),
        category_id TEXT REFERENCES categories(id) ON DELETE SET NULL,
        published_at TEXT,
        created_at TEXT NOT NULL DEFAULT (datetime('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE TABLE IF NOT EXISTS post_tags (
        post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
        tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
        PRIMARY KEY (post_id, tag_id)
    );

    CREATE TABLE IF NOT EXISTS sessions (
        id TEXT PRIMARY KEY,
        data TEXT NOT NULL DEFAULT '{}',
        expires_at TEXT NOT NULL
    );

    CREATE TABLE IF NOT EXISTS embedding_sync (
        post_id TEXT PRIMARY KEY REFERENCES posts(id) ON DELETE CASCADE,
        pinecone_id TEXT NOT NULL,
        content_hash TEXT NOT NULL,
        synced_at TEXT NOT NULL DEFAULT (datetime('now'))
    );
    ",
    // Migration 2: TOTP support
    "
    ALTER TABLE users ADD COLUMN totp_secret TEXT;
    ",
    // Migration 3: Cookieless analytics
    "
    CREATE TABLE IF NOT EXISTS page_views (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        page_path TEXT NOT NULL,
        visitor_hash TEXT NOT NULL,
        country TEXT NOT NULL DEFAULT '',
        read_time_seconds INTEGER NOT NULL DEFAULT 0,
        created_at TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE INDEX IF NOT EXISTS idx_page_views_created ON page_views(created_at);
    CREATE INDEX IF NOT EXISTS idx_page_views_path ON page_views(page_path);
    CREATE INDEX IF NOT EXISTS idx_page_views_hash ON page_views(visitor_hash, created_at);
    ",
    // Migration 4: AI-generated SEO metadata
    "
    ALTER TABLE posts ADD COLUMN seo_title TEXT;
    ALTER TABLE posts ADD COLUMN meta_description TEXT;
    ALTER TABLE posts ADD COLUMN json_ld TEXT;
    ALTER TABLE posts ADD COLUMN og_image_alt TEXT;
    ",
    // Migration 5: Site settings (key-value store)
    "
    CREATE TABLE IF NOT EXISTS site_settings (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );

    INSERT OR IGNORE INTO site_settings (key, value) VALUES ('site_title', 'AstroPaper');
    INSERT OR IGNORE INTO site_settings (key, value) VALUES ('site_description', 'A minimal, responsive and SEO-friendly blog.');
    ",
    // Migration 6: Editorial SEO checklist
    "
    ALTER TABLE posts ADD COLUMN seo_checklist_json TEXT;
    ",
    // Migration 7: Field Web Vitals
    "
    CREATE TABLE IF NOT EXISTS web_vitals (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        page_path TEXT NOT NULL,
        visitor_hash TEXT NOT NULL,
        metric_name TEXT NOT NULL,
        metric_value REAL NOT NULL,
        rating TEXT NOT NULL DEFAULT 'needs-improvement',
        created_at TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE INDEX IF NOT EXISTS idx_web_vitals_created ON web_vitals(created_at);
    CREATE INDEX IF NOT EXISTS idx_web_vitals_page_metric ON web_vitals(page_path, metric_name);
    CREATE INDEX IF NOT EXISTS idx_web_vitals_hash_created ON web_vitals(visitor_hash, created_at);
    ",
    // Migration 8: Post revisions and autosave snapshots
    "
    CREATE TABLE IF NOT EXISTS post_revisions (
        id TEXT PRIMARY KEY,
        post_id TEXT NOT NULL REFERENCES posts(id) ON DELETE CASCADE,
        title TEXT NOT NULL,
        slug TEXT NOT NULL,
        content_markdown TEXT NOT NULL DEFAULT '',
        excerpt TEXT NOT NULL DEFAULT '',
        category_id TEXT REFERENCES categories(id) ON DELETE SET NULL,
        tag_ids_json TEXT NOT NULL DEFAULT '[]',
        seo_checklist_json TEXT,
        source_status TEXT NOT NULL DEFAULT 'draft',
        revision_kind TEXT NOT NULL DEFAULT 'manual',
        created_at TEXT NOT NULL DEFAULT (datetime('now'))
    );

    CREATE INDEX IF NOT EXISTS idx_post_revisions_post_created ON post_revisions(post_id, created_at DESC);
    CREATE INDEX IF NOT EXISTS idx_post_revisions_post_kind ON post_revisions(post_id, revision_kind, created_at DESC);
    ",
];

pub async fn run_migrations(db: &dyn DbClient) -> anyhow::Result<()> {
    // Create migrations tracking table
    db.execute(
        "CREATE TABLE IF NOT EXISTS _migrations (id INTEGER PRIMARY KEY, applied_at TEXT NOT NULL DEFAULT (datetime('now')))",
        vec![],
    )
    .await?;

    let rows = db
        .query("SELECT id FROM _migrations ORDER BY id", vec![])
        .await?;
    let applied: Vec<i64> = rows.iter().filter_map(|r| r.get_i64("id")).collect();

    for (i, sql) in MIGRATIONS.iter().enumerate() {
        let migration_id = (i + 1) as i64;
        if applied.contains(&migration_id) {
            continue;
        }

        tracing::info!("Running migration {migration_id}...");

        // Split on semicolons to execute individual statements
        for stmt in sql.split(';') {
            let stmt = stmt.trim();
            if stmt.is_empty() {
                continue;
            }
            db.execute(stmt, vec![]).await?;
        }

        db.execute(
            "INSERT INTO _migrations (id) VALUES (?1)",
            vec![super::DbValue::Integer(migration_id)],
        )
        .await?;

        tracing::info!("Migration {migration_id} applied.");
    }

    // Seed a default admin user if none exists.
    // Username is configurable via ADMIN_USERNAME env var (defaults to "admin").
    let users = db.query("SELECT id FROM users LIMIT 1", vec![]).await?;
    if users.is_empty() {
        let admin_username = std::env::var("ADMIN_USERNAME").unwrap_or_else(|_| "admin".into());
        let admin_display =
            std::env::var("ADMIN_DISPLAY_NAME").unwrap_or_else(|_| "Administrator".into());
        let admin_id = uuid::Uuid::new_v4().to_string();

        tracing::info!("Seeding admin user: {admin_username}");
        tracing::info!(
            "To complete setup, register a passkey at /auth/register with this username."
        );

        db.execute(
            "INSERT INTO users (id, username, display_name, role) VALUES (?1, ?2, ?3, 'admin')",
            vec![
                DbValue::Text(admin_id),
                DbValue::Text(admin_username),
                DbValue::Text(admin_display),
            ],
        )
        .await?;
    }

    Ok(())
}
