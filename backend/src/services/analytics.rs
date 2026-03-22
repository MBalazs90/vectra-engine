use sha2::{Digest, Sha256};

use crate::db::{DbValue, DynDb};

/// Generate a daily visitor hash from IP + User-Agent + date.
/// This creates a unique-per-day identifier without storing PII.
pub fn visitor_hash(ip: &str, user_agent: &str) -> String {
    let today = chrono::Utc::now().format("%Y-%m-%d").to_string();
    let mut hasher = Sha256::new();
    hasher.update(ip.as_bytes());
    hasher.update(b"|");
    hasher.update(user_agent.as_bytes());
    hasher.update(b"|");
    hasher.update(today.as_bytes());
    hex::encode(hasher.finalize())[..16].to_string()
}

/// Crude country lookup from Accept-Language header.
/// For real geolocation, use a GeoIP database or Cloudflare headers.
pub fn country_from_headers(accept_language: Option<&str>, cf_country: Option<&str>) -> String {
    // Prefer Cloudflare's CF-IPCountry header if behind CF
    if let Some(country) = cf_country
        && !country.is_empty()
        && country != "XX"
    {
        return country.to_uppercase();
    }
    // Fallback: extract primary language region
    if let Some(lang) = accept_language {
        // e.g. "en-US,en;q=0.9" → "US"
        if let Some(primary) = lang.split(',').next()
            && let Some(region) = primary.split('-').nth(1)
        {
            let r = region.split(';').next().unwrap_or("").trim().to_uppercase();
            if r.len() == 2 {
                return r;
            }
        }
    }
    "XX".to_string()
}

/// Record a page view.
pub async fn record_view(
    db: &DynDb,
    page_path: &str,
    hash: &str,
    country: &str,
) -> anyhow::Result<()> {
    db.execute(
        "INSERT INTO page_views (page_path, visitor_hash, country) VALUES (?1, ?2, ?3)",
        vec![
            DbValue::Text(page_path.to_string()),
            DbValue::Text(hash.to_string()),
            DbValue::Text(country.to_string()),
        ],
    )
    .await?;
    Ok(())
}

/// Update read time for the most recent view matching this hash + path.
pub async fn update_read_time(
    db: &DynDb,
    page_path: &str,
    hash: &str,
    seconds: i64,
) -> anyhow::Result<()> {
    db.execute(
        "UPDATE page_views SET read_time_seconds = ?1
         WHERE id = (SELECT id FROM page_views WHERE page_path = ?2 AND visitor_hash = ?3 ORDER BY created_at DESC LIMIT 1)",
        vec![
            DbValue::Integer(seconds.min(3600)), // cap at 1 hour
            DbValue::Text(page_path.to_string()),
            DbValue::Text(hash.to_string()),
        ],
    )
    .await?;
    Ok(())
}

/// Record a field Web Vitals sample.
pub async fn record_web_vital(
    db: &DynDb,
    page_path: &str,
    hash: &str,
    metric_name: &str,
    metric_value: f64,
    rating: &str,
) -> anyhow::Result<()> {
    db.execute(
        "INSERT INTO web_vitals (page_path, visitor_hash, metric_name, metric_value, rating)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        vec![
            DbValue::Text(page_path.to_string()),
            DbValue::Text(hash.to_string()),
            DbValue::Text(metric_name.to_string()),
            DbValue::Real(metric_value),
            DbValue::Text(rating.to_string()),
        ],
    )
    .await?;
    Ok(())
}

#[derive(Debug, serde::Serialize)]
pub struct DailyStat {
    pub date: String,
    pub views: i64,
    pub unique_visitors: i64,
    pub avg_read_time: f64,
}

#[derive(Debug, serde::Serialize)]
pub struct CountryStat {
    pub country: String,
    pub views: i64,
}

#[derive(Debug, serde::Serialize)]
pub struct PageStat {
    pub page_path: String,
    pub views: i64,
    pub avg_read_time: f64,
}

#[derive(Debug, serde::Serialize)]
pub struct WebVitalStat {
    pub metric_name: String,
    pub sample_count: i64,
    pub avg_value: f64,
    pub good_count: i64,
    pub needs_improvement_count: i64,
    pub poor_count: i64,
}

#[derive(Debug, serde::Serialize)]
pub struct TrafficSummary {
    pub total_views: i64,
    pub unique_visitors: i64,
    pub avg_read_time: f64,
}

#[derive(Debug, serde::Serialize)]
pub struct AnalyticsHealth {
    pub page_views_table_exists: bool,
    pub web_vitals_table_exists: bool,
    pub total_page_views: i64,
    pub total_web_vitals: i64,
    pub last_page_view_at: Option<String>,
    pub last_web_vital_at: Option<String>,
    pub status: String,
    pub message: String,
}

/// Get daily stats for the last N days.
pub async fn daily_stats(db: &DynDb, days: i64) -> anyhow::Result<Vec<DailyStat>> {
    let rows = db
        .query(
            "SELECT
                date(created_at) as day,
                COUNT(*) as views,
                COUNT(DISTINCT visitor_hash) as uniques,
                ROUND(AVG(CASE WHEN read_time_seconds > 0 THEN read_time_seconds ELSE NULL END), 1) as avg_rt
             FROM page_views
             WHERE created_at >= datetime('now', ?1)
             GROUP BY day ORDER BY day",
            vec![DbValue::Text(format!("-{days} days"))],
        )
        .await?;

    Ok(rows
        .iter()
        .map(|r| DailyStat {
            date: r.get_string("day").unwrap_or_default(),
            views: r.get_i64("views").unwrap_or(0),
            unique_visitors: r.get_i64("uniques").unwrap_or(0),
            avg_read_time: match r.get("avg_rt") {
                Some(crate::db::DbValue::Real(f)) => *f,
                Some(crate::db::DbValue::Integer(n)) => *n as f64,
                _ => 0.0,
            },
        })
        .collect())
}

/// Get top countries.
pub async fn country_stats(db: &DynDb, days: i64) -> anyhow::Result<Vec<CountryStat>> {
    let rows = db
        .query(
            "SELECT country, COUNT(*) as views
             FROM page_views
             WHERE created_at >= datetime('now', ?1) AND country != 'XX'
             GROUP BY country ORDER BY views DESC LIMIT 20",
            vec![DbValue::Text(format!("-{days} days"))],
        )
        .await?;

    Ok(rows
        .iter()
        .map(|r| CountryStat {
            country: r.get_string("country").unwrap_or_default(),
            views: r.get_i64("views").unwrap_or(0),
        })
        .collect())
}

/// Get top pages.
pub async fn top_pages(db: &DynDb, days: i64) -> anyhow::Result<Vec<PageStat>> {
    let rows = db
        .query(
            "SELECT
                page_path,
                COUNT(*) as views,
                ROUND(AVG(CASE WHEN read_time_seconds > 0 THEN read_time_seconds ELSE NULL END), 1) as avg_rt
             FROM page_views
             WHERE created_at >= datetime('now', ?1)
             GROUP BY page_path ORDER BY views DESC LIMIT 20",
            vec![DbValue::Text(format!("-{days} days"))],
        )
        .await?;

    Ok(rows
        .iter()
        .map(|r| PageStat {
            page_path: r.get_string("page_path").unwrap_or_default(),
            views: r.get_i64("views").unwrap_or(0),
            avg_read_time: match r.get("avg_rt") {
                Some(crate::db::DbValue::Real(f)) => *f,
                Some(crate::db::DbValue::Integer(n)) => *n as f64,
                _ => 0.0,
            },
        })
        .collect())
}

/// Get summary traffic metrics for the last N days.
pub async fn traffic_summary(db: &DynDb, days: i64) -> anyhow::Result<TrafficSummary> {
    let rows = db
        .query(
            "SELECT
                COUNT(*) as total_views,
                COUNT(DISTINCT visitor_hash) as unique_visitors,
                ROUND(AVG(CASE WHEN read_time_seconds > 0 THEN read_time_seconds ELSE NULL END), 1) as avg_rt
             FROM page_views
             WHERE created_at >= datetime('now', ?1)",
            vec![DbValue::Text(format!("-{days} days"))],
        )
        .await?;

    let row = rows.first();
    Ok(TrafficSummary {
        total_views: row.and_then(|r| r.get_i64("total_views")).unwrap_or(0),
        unique_visitors: row.and_then(|r| r.get_i64("unique_visitors")).unwrap_or(0),
        avg_read_time: row
            .and_then(|r| match r.get("avg_rt") {
                Some(crate::db::DbValue::Real(f)) => Some(*f),
                Some(crate::db::DbValue::Integer(n)) => Some(*n as f64),
                _ => None,
            })
            .unwrap_or(0.0),
    })
}

/// Get aggregated field Web Vitals for the last N days.
pub async fn web_vitals_stats(db: &DynDb, days: i64) -> anyhow::Result<Vec<WebVitalStat>> {
    let rows = db
        .query(
            "SELECT
                metric_name,
                COUNT(*) as samples,
                ROUND(AVG(metric_value), 2) as avg_value,
                SUM(CASE WHEN rating = 'good' THEN 1 ELSE 0 END) as good_count,
                SUM(CASE WHEN rating = 'needs-improvement' THEN 1 ELSE 0 END) as ni_count,
                SUM(CASE WHEN rating = 'poor' THEN 1 ELSE 0 END) as poor_count
             FROM web_vitals
             WHERE created_at >= datetime('now', ?1)
             GROUP BY metric_name
             ORDER BY metric_name",
            vec![DbValue::Text(format!("-{days} days"))],
        )
        .await?;

    Ok(rows
        .iter()
        .map(|r| WebVitalStat {
            metric_name: r.get_string("metric_name").unwrap_or_default(),
            sample_count: r.get_i64("samples").unwrap_or(0),
            avg_value: match r.get("avg_value") {
                Some(crate::db::DbValue::Real(f)) => *f,
                Some(crate::db::DbValue::Integer(n)) => *n as f64,
                _ => 0.0,
            },
            good_count: r.get_i64("good_count").unwrap_or(0),
            needs_improvement_count: r.get_i64("ni_count").unwrap_or(0),
            poor_count: r.get_i64("poor_count").unwrap_or(0),
        })
        .collect())
}

pub async fn health(db: &DynDb) -> anyhow::Result<AnalyticsHealth> {
    let table_rows = db
        .query(
            "SELECT name FROM sqlite_master
             WHERE type = 'table' AND name IN ('page_views', 'web_vitals')",
            vec![],
        )
        .await?;

    let page_views_table_exists = table_rows
        .iter()
        .any(|row| row.get_str("name") == Some("page_views"));
    let web_vitals_table_exists = table_rows
        .iter()
        .any(|row| row.get_str("name") == Some("web_vitals"));

    if !page_views_table_exists || !web_vitals_table_exists {
        return Ok(AnalyticsHealth {
            page_views_table_exists,
            web_vitals_table_exists,
            total_page_views: 0,
            total_web_vitals: 0,
            last_page_view_at: None,
            last_web_vital_at: None,
            status: "misconfigured".to_string(),
            message: "Analytics tables are missing. Production migrations likely have not run."
                .to_string(),
        });
    }

    let page_view_row = db
        .query(
            "SELECT COUNT(*) as total_views, MAX(created_at) as last_seen FROM page_views",
            vec![],
        )
        .await?;
    let web_vital_row = db
        .query(
            "SELECT COUNT(*) as total_vitals, MAX(created_at) as last_seen FROM web_vitals",
            vec![],
        )
        .await?;

    let total_page_views = page_view_row
        .first()
        .and_then(|row| row.get_i64("total_views"))
        .unwrap_or(0);
    let last_page_view_at = page_view_row
        .first()
        .and_then(|row| row.get_string("last_seen"));

    let total_web_vitals = web_vital_row
        .first()
        .and_then(|row| row.get_i64("total_vitals"))
        .unwrap_or(0);
    let last_web_vital_at = web_vital_row
        .first()
        .and_then(|row| row.get_string("last_seen"));

    let (status, message) = if total_page_views == 0 {
        (
            "empty".to_string(),
            "Tracking is configured, but no page views have been recorded yet.".to_string(),
        )
    } else if total_web_vitals == 0 {
        (
            "partial".to_string(),
            "Page views are recording, but no field Web Vitals samples have arrived yet."
                .to_string(),
        )
    } else {
        (
            "healthy".to_string(),
            "Analytics ingestion is working and data is being recorded.".to_string(),
        )
    };

    Ok(AnalyticsHealth {
        page_views_table_exists,
        web_vitals_table_exists,
        total_page_views,
        total_web_vitals,
        last_page_view_at,
        last_web_vital_at,
        status,
        message,
    })
}
