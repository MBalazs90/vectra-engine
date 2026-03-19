use reqwest::Client;

/// Cloudflare CDN integration for cache purging and URL rewriting.
#[derive(Clone)]
#[allow(dead_code)]
pub struct CdnService {
    /// CDN base URL, e.g. "https://cdn.example.com"
    pub base_url: String,
    /// Cloudflare zone ID (for cache purge)
    zone_id: Option<String>,
    /// Cloudflare API token (for cache purge)
    api_token: Option<String>,
    http: Client,
}

#[allow(dead_code)]
impl CdnService {
    pub fn new(base_url: String, zone_id: Option<String>, api_token: Option<String>) -> Self {
        Self {
            base_url,
            zone_id,
            api_token,
            http: Client::new(),
        }
    }

    /// Rewrite a local `/uploads/filename` path to a full CDN URL.
    pub fn rewrite_url(&self, local_path: &str) -> String {
        if local_path.starts_with("/uploads/") {
            format!("{}{}", self.base_url, local_path)
        } else {
            local_path.to_string()
        }
    }

    /// Purge specific URLs from Cloudflare's cache.
    pub async fn purge_urls(&self, urls: &[String]) -> anyhow::Result<()> {
        let (Some(zone_id), Some(api_token)) = (&self.zone_id, &self.api_token) else {
            tracing::debug!("CDN purge skipped: CF_ZONE_ID or CF_API_TOKEN not set");
            return Ok(());
        };

        if urls.is_empty() {
            return Ok(());
        }

        let resp = self
            .http
            .post(format!(
                "https://api.cloudflare.com/client/v4/zones/{zone_id}/purge_cache"
            ))
            .header("Authorization", format!("Bearer {api_token}"))
            .json(&serde_json::json!({ "files": urls }))
            .send()
            .await?;

        if !resp.status().is_success() {
            let body = resp.text().await?;
            tracing::error!("Cloudflare cache purge failed: {body}");
            anyhow::bail!("Cache purge failed");
        }

        tracing::info!("Purged {} URLs from Cloudflare cache", urls.len());
        Ok(())
    }

    /// Purge all cache variants for an uploaded image (original, webp, avif).
    pub async fn purge_image(&self, image_id: &str, original_ext: &str) {
        let urls = vec![
            self.rewrite_url(&format!("/uploads/{image_id}.{original_ext}")),
            self.rewrite_url(&format!("/uploads/{image_id}.webp")),
            self.rewrite_url(&format!("/uploads/{image_id}.avif")),
        ];

        if let Err(e) = self.purge_urls(&urls).await {
            tracing::error!("Failed to purge image {image_id}: {e}");
        }
    }
}
