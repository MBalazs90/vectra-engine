use reqwest::Client;
use serde::Deserialize;

use crate::db::{DbValue, DynDb};

/// AI service that generates SEO metadata on publish.
pub struct AiMetadataService {
    http: Client,
    openai_api_key: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
struct ChatMessage {
    content: String,
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct SeoMetadata {
    pub seo_title: String,
    pub meta_description: String,
    pub og_image_alt: String,
    pub json_ld: String,
}

impl AiMetadataService {
    pub fn new(openai_api_key: &str) -> Self {
        Self {
            http: Client::new(),
            openai_api_key: openai_api_key.to_string(),
        }
    }

    /// Generate SEO metadata for a post using OpenAI.
    pub async fn generate_metadata(
        &self,
        title: &str,
        excerpt: &str,
        content: &str,
        slug: &str,
        author: &str,
        site_url: &str,
    ) -> anyhow::Result<SeoMetadata> {
        // Truncate content to ~3000 chars to stay within token limits
        let content_preview = if content.len() > 3000 {
            &content[..3000]
        } else {
            content
        };

        let prompt = format!(
            r#"You are an SEO expert. Given this blog post, generate optimized metadata. Return ONLY valid JSON with these exact fields, no markdown, no explanation:

{{
  "seo_title": "SEO-optimized title, max 60 chars",
  "meta_description": "Compelling meta description, max 155 chars",
  "og_image_alt": "Descriptive alt text for social sharing image, max 100 chars",
  "json_ld": "<full JSON-LD BlogPosting structured data as a JSON string>"
}}

For json_ld, generate a complete schema.org BlogPosting with:
- @context, @type, headline, description, author (Person with name), datePublished, url, mainEntityOfPage

Post details:
- Title: {title}
- Excerpt: {excerpt}
- Author: {author}
- URL: {site_url}/posts/{slug}
- Content preview: {content_preview}"#
        );

        let body = serde_json::json!({
            "model": "gpt-4o-mini",
            "messages": [
                { "role": "system", "content": "You are an SEO metadata generator. Return only valid JSON." },
                { "role": "user", "content": prompt }
            ],
            "temperature": 0.3,
            "max_tokens": 800,
        });

        let resp = self
            .http
            .post("https://api.openai.com/v1/chat/completions")
            .header("Authorization", format!("Bearer {}", self.openai_api_key))
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let text = resp.text().await?;
            anyhow::bail!("OpenAI API error: {text}");
        }

        let result: ChatResponse = resp.json().await?;
        let raw = result
            .choices
            .first()
            .map(|c| c.message.content.clone())
            .unwrap_or_default();

        // Strip markdown code fences if present
        let json_str = raw
            .trim()
            .strip_prefix("```json")
            .or_else(|| raw.trim().strip_prefix("```"))
            .unwrap_or(raw.trim())
            .strip_suffix("```")
            .unwrap_or(raw.trim())
            .trim();

        let metadata: SeoMetadata = serde_json::from_str(json_str)
            .map_err(|e| anyhow::anyhow!("Failed to parse AI response: {e}\nRaw: {json_str}"))?;

        Ok(metadata)
    }

    /// Generate and save SEO metadata for a post.
    #[allow(clippy::too_many_arguments)]
    pub async fn generate_and_save(
        &self,
        db: &DynDb,
        post_id: &str,
        title: &str,
        excerpt: &str,
        content: &str,
        slug: &str,
        author: &str,
        site_url: &str,
    ) -> anyhow::Result<()> {
        let metadata = self
            .generate_metadata(title, excerpt, content, slug, author, site_url)
            .await?;

        db.execute(
            "UPDATE posts SET seo_title = ?1, meta_description = ?2, json_ld = ?3, og_image_alt = ?4, updated_at = datetime('now') WHERE id = ?5",
            vec![
                DbValue::Text(metadata.seo_title),
                DbValue::Text(metadata.meta_description),
                DbValue::Text(metadata.json_ld),
                DbValue::Text(metadata.og_image_alt),
                DbValue::Text(post_id.to_string()),
            ],
        )
        .await?;

        tracing::info!("AI metadata generated for post {post_id}");
        Ok(())
    }
}
