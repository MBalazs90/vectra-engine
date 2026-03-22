mod auth;
mod config;
mod db;
mod graphql;
mod pinecone;
mod services;

use std::path::PathBuf;
use std::sync::Arc;

use async_graphql::http::GraphiQLSource;
use async_graphql_axum::{GraphQLRequest, GraphQLResponse};
use axum::{
    Router,
    extract::State,
    response::{Html, IntoResponse, Json},
    routing::{get, post},
};
use axum_extra::extract::Multipart;
use time::Duration;
use tokio::time::Duration as TokioDuration;
use tower_http::cors::CorsLayer;
use tower_http::services::ServeDir;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::trace::TraceLayer;
use tower_sessions::{Expiry, MemoryStore, Session, SessionManagerLayer};

use auth::session::{AuthUser, SESSION_USER_KEY};
use auth::webauthn::build_webauthn;
use config::Config;
use db::LocalSqliteClient;
use graphql::schema::{BlogSchema, build_schema};
use graphql::types::PostStatus;
use pinecone::client::PineconeClient;
use services::embedding::EmbeddingService;

const UPLOAD_DIR: &str = "uploads";

async fn graphiql() -> impl IntoResponse {
    let is_prod = !std::env::var("RP_ORIGIN")
        .unwrap_or_default()
        .contains("localhost");
    if is_prod {
        return Html("Not Found".to_string());
    }
    Html(GraphiQLSource::build().endpoint("/graphql").finish())
}

async fn graphql_handler(
    State(schema): State<BlogSchema>,
    session: Session,
    headers: axum::http::HeaderMap,
    req: GraphQLRequest,
) -> axum::response::Response {
    // Gate: if GRAPHQL_SECRET is set, require either a valid API key or an authenticated session
    let secret = std::env::var("GRAPHQL_SECRET").ok();
    if let Some(ref expected) = secret {
        let api_key = headers
            .get("x-api-key")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        let has_session = session
            .get::<String>(SESSION_USER_KEY)
            .await
            .ok()
            .flatten()
            .is_some();

        if api_key != expected.as_str() && !has_session {
            return (axum::http::StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
        }
    }

    let mut gql_request = req.into_inner();

    gql_request = gql_request.data(session.clone());

    if let Ok(Some(user_json)) = session.get::<String>(SESSION_USER_KEY).await
        && let Ok(auth_user) = serde_json::from_str::<AuthUser>(&user_json)
    {
        gql_request = gql_request.data(auth_user);
    }

    let response: GraphQLResponse = schema.execute(gql_request).await.into();
    response.into_response()
}

/// POST /api/track — cookieless pageview tracking.
/// Accepts JSON:
/// { "path": "/posts/slug", "readTime": 0 }
/// or
/// { "path": "/posts/slug", "metricName": "LCP", "metricValue": 1800, "rating": "good" }
async fn track_pageview(
    State(db): State<db::DynDb>,
    headers: axum::http::HeaderMap,
    Json(body): Json<serde_json::Value>,
) -> impl IntoResponse {
    let path = body["path"].as_str().unwrap_or("/");
    let read_time = body["readTime"].as_i64().unwrap_or(0);
    let metric_name = body["metricName"].as_str();
    let metric_value = body["metricValue"].as_f64();
    let rating = body["rating"].as_str().unwrap_or("needs-improvement");

    // Extract IP — check X-Forwarded-For (behind proxy/CF), then peer addr
    let ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.split(',').next())
        .unwrap_or("unknown")
        .trim()
        .to_string();

    let ua = headers
        .get(http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();

    let country = services::analytics::country_from_headers(
        headers.get("accept-language").and_then(|v| v.to_str().ok()),
        headers.get("cf-ipcountry").and_then(|v| v.to_str().ok()),
    );

    let hash = services::analytics::visitor_hash(&ip, &ua);

    if let (Some(metric_name), Some(metric_value)) = (metric_name, metric_value) {
        if let Err(err) = services::analytics::record_web_vital(
            &db,
            path,
            &hash,
            metric_name,
            metric_value,
            rating,
        )
        .await
        {
            tracing::error!(
                path,
                metric_name,
                metric_value,
                rating,
                error = %err,
                "Failed to record web vital"
            );
            return axum::http::StatusCode::INTERNAL_SERVER_ERROR;
        }
    } else if read_time > 0 {
        // Update read time for existing view
        if let Err(err) = services::analytics::update_read_time(&db, path, &hash, read_time).await {
            tracing::error!(path, read_time, error = %err, "Failed to update analytics read time");
            return axum::http::StatusCode::INTERNAL_SERVER_ERROR;
        }
    } else {
        // New pageview
        if let Err(err) = services::analytics::record_view(&db, path, &hash, &country).await {
            tracing::error!(path, country, error = %err, "Failed to record page view");
            return axum::http::StatusCode::INTERNAL_SERVER_ERROR;
        }
    }

    axum::http::StatusCode::NO_CONTENT
}

/// GET /api/analytics — returns dashboard data (requires auth).
async fn get_analytics(
    session: Session,
    State(db): State<db::DynDb>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> impl IntoResponse {
    // Require auth
    let authenticated = if let Ok(Some(user_json)) = session.get::<String>(SESSION_USER_KEY).await {
        serde_json::from_str::<AuthUser>(&user_json).is_ok()
    } else {
        false
    };
    if !authenticated {
        return (
            axum::http::StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "Authentication required"})),
        );
    }

    let days: i64 = params
        .get("days")
        .and_then(|d| d.parse().ok())
        .unwrap_or(30);
    let days = days.clamp(1, 365);

    let daily = services::analytics::daily_stats(&db, days)
        .await
        .unwrap_or_default();
    let countries = services::analytics::country_stats(&db, days)
        .await
        .unwrap_or_default();
    let pages = services::analytics::top_pages(&db, days)
        .await
        .unwrap_or_default();
    let web_vitals = services::analytics::web_vitals_stats(&db, days)
        .await
        .unwrap_or_default();
    let summary = services::analytics::traffic_summary(&db, days)
        .await
        .unwrap_or(services::analytics::TrafficSummary {
            total_views: 0,
            unique_visitors: 0,
            avg_read_time: 0.0,
        });
    let health =
        services::analytics::health(&db)
            .await
            .unwrap_or(services::analytics::AnalyticsHealth {
                page_views_table_exists: false,
                web_vitals_table_exists: false,
                total_page_views: 0,
                total_web_vitals: 0,
                last_page_view_at: None,
                last_web_vital_at: None,
                status: "error".to_string(),
                message: "Unable to inspect analytics health.".to_string(),
            });

    (
        axum::http::StatusCode::OK,
        Json(serde_json::json!({
            "summary": {
                "totalViews": summary.total_views,
                "uniqueVisitors": summary.unique_visitors,
                "avgReadTime": (summary.avg_read_time * 10.0).round() / 10.0,
            },
            "daily": daily,
            "countries": countries,
            "topPages": pages,
            "webVitals": web_vitals,
            "health": health,
        })),
    )
}

/// POST /api/images — multipart image upload.
/// Accepts a single file field named "file".
/// Returns JSON with the image URLs (original, WebP, AVIF).
async fn upload_image(session: Session, mut multipart: Multipart) -> impl IntoResponse {
    // Require authentication
    let authenticated = if let Ok(Some(user_json)) = session.get::<String>(SESSION_USER_KEY).await {
        serde_json::from_str::<AuthUser>(&user_json).is_ok()
    } else {
        false
    };
    if !authenticated {
        return (
            axum::http::StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "Authentication required"})),
        );
    }

    // Read the uploaded file
    let field = match multipart.next_field().await {
        Ok(Some(f)) => f,
        _ => {
            return (
                axum::http::StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "No file provided"})),
            );
        }
    };

    let filename = field.file_name().unwrap_or("image.jpg").to_string();

    // Validate file extension
    let ext = std::path::Path::new(&filename)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    const ALLOWED_EXTS: &[&str] = &["jpg", "jpeg", "png", "gif", "webp", "avif"];
    if !ALLOWED_EXTS.contains(&ext.as_str()) {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            Json(
                serde_json::json!({"error": "File type not allowed. Use: jpg, png, gif, webp, avif"}),
            ),
        );
    }

    let data = match field.bytes().await {
        Ok(d) => d,
        Err(_) => {
            return (
                axum::http::StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "Failed to read file"})),
            );
        }
    };

    // Enforce 10MB limit
    const MAX_FILE_SIZE: usize = 10 * 1024 * 1024;
    if data.len() > MAX_FILE_SIZE {
        return (
            axum::http::StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "File too large. Maximum 10MB"})),
        );
    }

    // Process the image
    let upload_path = PathBuf::from(UPLOAD_DIR);
    match services::images::process_image(&data, &filename, &upload_path) {
        Ok(result) => {
            let cdn_base = std::env::var("CDN_URL")
                .ok()
                .map(|u| u.trim_end_matches('/').to_string());
            let prefix = cdn_base.as_deref().unwrap_or("");

            let mut response = serde_json::json!({
                "original": format!("{prefix}/uploads/{}", result.original_filename()),
                "webp": format!("{prefix}/uploads/{}", result.webp_filename()),
                "markdown": format!("![image](/uploads/{})", result.original_filename()),
                "pipeline": {
                    "exifStripped": true,
                    "originalSize": result.original_size,
                    "webpSize": result.webp_size,
                    "avifSize": result.avif_size,
                    "savings": {
                        "webp": if result.original_size > 0 && result.webp_size > 0 {
                            format!("{}%", 100 - (result.webp_size * 100 / result.original_size))
                        } else { "n/a".into() },
                        "avif": if result.original_size > 0 && result.avif_size > 0 {
                            format!("{}%", 100 - (result.avif_size * 100 / result.original_size))
                        } else { "n/a".into() },
                    }
                }
            });

            if result.avif_size > 0 {
                response["avif"] =
                    serde_json::json!(format!("{prefix}/uploads/{}", result.avif_filename()));
            }

            (axum::http::StatusCode::OK, Json(response))
        }
        Err(e) => {
            tracing::error!("Image processing failed: {e}");
            (
                axum::http::StatusCode::INTERNAL_SERVER_ERROR,
                Json(
                    serde_json::json!({"error": "Image processing failed. Please try a different file."}),
                ),
            )
        }
    }
}

async fn health() -> &'static str {
    "ok"
}

fn spawn_scheduled_publish_worker(
    db: db::DynDb,
    embedding_svc: Option<Arc<EmbeddingService>>,
    ai_metadata_svc: Option<Arc<services::ai_metadata::AiMetadataService>>,
) {
    tokio::spawn(async move {
        loop {
            match services::post_service::publish_due_scheduled_posts(&db).await {
                Ok(posts) => {
                    for post in posts {
                        tracing::info!(post_id = %post.id, slug = %post.slug, "Published scheduled post");

                        if let Some(svc) = embedding_svc.as_ref()
                            && let Err(err) = svc
                                .sync_post(
                                    &db,
                                    &post.id,
                                    &post.title,
                                    &post.slug,
                                    &post.content_markdown,
                                    PostStatus::Published.as_str(),
                                )
                                .await
                        {
                            tracing::error!(post_id = %post.id, error = %err, "Failed to sync embeddings for scheduled post");
                        }

                        if let Some(svc) = ai_metadata_svc.as_ref() {
                            let author = post
                                .author
                                .as_ref()
                                .map(|a| a.display_name.clone())
                                .unwrap_or_else(|| "Author".to_string());
                            let site_url = std::env::var("RP_ORIGIN")
                                .unwrap_or_else(|_| "http://localhost:4321".into());

                            if let Err(err) = svc
                                .generate_and_save(
                                    &db,
                                    &post.id,
                                    &post.title,
                                    &post.excerpt,
                                    &post.content_markdown,
                                    &post.slug,
                                    &author,
                                    &site_url,
                                )
                                .await
                            {
                                tracing::error!(post_id = %post.id, error = %err, "Failed to generate AI metadata for scheduled post");
                            }
                        }
                    }
                }
                Err(err) => {
                    tracing::error!(error = %err, "Scheduled publish worker failed");
                }
            }

            tokio::time::sleep(TokioDuration::from_secs(15)).await;
        }
    });
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    // Load YAML config (default → environment-specific → env vars)
    // Init basic logging first so config loading can log
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "backend=info".parse().unwrap()),
        )
        .init();

    let config = Config::load()?;
    let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "default".into());
    tracing::info!("Starting blog engine backend [env={app_env}]...");

    // Ensure uploads directory exists
    std::fs::create_dir_all(UPLOAD_DIR)?;

    // Initialize database — D1 if configured, else local SQLite
    let db: db::DynDb = if let (Some(account_id), Some(database_id), Some(api_token)) = (
        config.d1_account_id(),
        config.d1_database_id(),
        config.d1_api_token(),
    ) {
        tracing::info!("Using Cloudflare D1 database.");
        Arc::new(db::d1_http::D1HttpClient::new(
            account_id,
            database_id,
            api_token,
        ))
    } else {
        tracing::info!("Using local SQLite database: {}", config.database.url);
        Arc::new(LocalSqliteClient::new(&config.database.url).await?)
    };

    // Run migrations
    db::migrations::run_migrations(db.as_ref()).await?;
    tracing::info!("Database migrations complete.");

    // Initialize WebAuthn
    let webauthn = build_webauthn(&config.auth.rp_id, &config.auth.rp_origin)?;
    tracing::info!("WebAuthn configured for RP: {}", config.auth.rp_id);

    // Optionally initialize Pinecone + embedding service
    let embedding_svc = match (
        config.pinecone_api_key(),
        config.pinecone_index_host(),
        config.openai_api_key(),
    ) {
        (Some(pine_key), Some(pine_host), Some(oai_key)) => {
            let pinecone = Arc::new(PineconeClient::new(pine_host, pine_key));
            let svc = Arc::new(EmbeddingService::new(oai_key, pinecone));
            tracing::info!("Pinecone semantic search enabled.");
            Some(svc)
        }
        _ => {
            tracing::info!("Pinecone not configured — search will use basic text matching.");
            None
        }
    };

    // Initialize CDN service (optional)
    if let Some(cdn) = config.cdn_url() {
        tracing::info!("CDN enabled: {cdn}");
    }

    // Initialize AI metadata service
    let ai_metadata_svc = config.openai_api_key().map(|key| {
        tracing::info!("AI metadata generation enabled.");
        Arc::new(services::ai_metadata::AiMetadataService::new(key))
    });

    spawn_scheduled_publish_worker(db.clone(), embedding_svc.clone(), ai_metadata_svc.clone());

    // Build GraphQL schema
    let is_production = config.is_production();
    let db_for_routes = db.clone();
    let schema = build_schema(db, webauthn, embedding_svc, ai_metadata_svc, is_production);

    // Session layer
    let session_store = MemoryStore::default();
    let session_layer = SessionManagerLayer::new(session_store)
        .with_name("blog_session")
        .with_secure(is_production)
        .with_http_only(true)
        .with_same_site(tower_sessions::cookie::SameSite::Lax)
        .with_path("/".to_string())
        .with_expiry(Expiry::OnInactivity(Duration::hours(24)));

    // CORS — only allow the configured origin, never wildcard with credentials
    let cors = {
        let origin = config
            .auth
            .rp_origin
            .parse::<http::HeaderValue>()
            .expect("Invalid RP_ORIGIN for CORS");
        CorsLayer::new()
            .allow_origin(origin)
            .allow_methods([http::Method::GET, http::Method::POST, http::Method::OPTIONS])
            .allow_headers([
                http::header::CONTENT_TYPE,
                http::header::AUTHORIZATION,
                http::header::COOKIE,
            ])
            .allow_credentials(true)
    };

    // Security headers
    let security_headers = tower::ServiceBuilder::new()
        .layer(SetResponseHeaderLayer::overriding(
            http::header::X_CONTENT_TYPE_OPTIONS,
            http::HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            http::header::X_FRAME_OPTIONS,
            http::HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            http::HeaderName::from_static("x-xss-protection"),
            http::HeaderValue::from_static("1; mode=block"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            http::HeaderName::from_static("referrer-policy"),
            http::HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            http::HeaderName::from_static("permissions-policy"),
            http::HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
        ));

    let db_for_analytics = db_for_routes.clone();

    // Routes that need sessions (auth, GraphQL, API)
    let session_routes = Router::new()
        .route("/graphql", get(graphiql).post(graphql_handler))
        .route("/graphiql", get(graphiql))
        .route("/api/images", post(upload_image))
        .layer(session_layer.clone())
        .with_state(schema);

    // Analytics routes — session-wrapped (auth check) with DynDb state
    let analytics_session_routes = Router::new()
        .route("/api/analytics", get(get_analytics))
        .layer(session_layer)
        .with_state(db_for_analytics);

    // Tracking — no sessions, no cookies, just DB
    let analytics_routes = Router::new()
        .route("/api/track", post(track_pageview))
        .with_state(db_for_routes);

    // Static routes — NO session middleware
    let static_routes = Router::new().route("/health", get(health)).nest_service(
        "/uploads",
        tower::ServiceBuilder::new()
            .layer(SetResponseHeaderLayer::overriding(
                http::header::CACHE_CONTROL,
                http::HeaderValue::from_static("public, max-age=31536000, immutable"),
            ))
            .service(ServeDir::new(UPLOAD_DIR)),
    );

    let app = Router::new()
        .merge(session_routes)
        .merge(analytics_session_routes)
        .merge(analytics_routes)
        .merge(static_routes)
        .layer(cors)
        .layer(security_headers)
        .layer(TraceLayer::new_for_http());

    let addr = config.listen_addr();
    tracing::info!("Listening on http://{addr}");
    tracing::info!("GraphiQL playground at http://{addr}/graphiql");

    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
