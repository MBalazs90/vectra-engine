use std::collections::HashMap;
use std::sync::Arc;

use reqwest::Client;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::db::{DbValue, DynDb};
use crate::pinecone::client::PineconeClient;

/// Service that generates embeddings and syncs to Pinecone.
pub struct EmbeddingService {
    http: Client,
    openai_api_key: String,
    pinecone: Arc<PineconeClient>,
}

#[derive(Debug, Deserialize)]
struct EmbeddingResponse {
    data: Vec<EmbeddingData>,
}

#[derive(Debug, Deserialize)]
struct EmbeddingData {
    embedding: Vec<f32>,
}

impl EmbeddingService {
    pub fn new(openai_api_key: &str, pinecone: Arc<PineconeClient>) -> Self {
        Self {
            http: Client::new(),
            openai_api_key: openai_api_key.to_string(),
            pinecone,
        }
    }

    /// Generate an embedding vector for the given text via OpenAI.
    pub async fn embed(&self, text: &str) -> anyhow::Result<Vec<f32>> {
        let body = serde_json::json!({
            "model": "text-embedding-3-small",
            "input": text,
        });

        let resp = self
            .http
            .post("https://api.openai.com/v1/embeddings")
            .header("Authorization", format!("Bearer {}", self.openai_api_key))
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let text = resp.text().await?;
            anyhow::bail!("OpenAI embedding failed: {text}");
        }

        let result: EmbeddingResponse = resp.json().await?;
        result
            .data
            .into_iter()
            .next()
            .map(|d| d.embedding)
            .ok_or_else(|| anyhow::anyhow!("No embedding returned"))
    }

    /// Sync a post's content to Pinecone if it has changed.
    pub async fn sync_post(
        &self,
        db: &DynDb,
        post_id: &str,
        title: &str,
        slug: &str,
        content: &str,
        status: &str,
    ) -> anyhow::Result<()> {
        let content_hash = hash_content(content);

        // Check if already synced with same hash
        let existing = db
            .query(
                "SELECT content_hash FROM embedding_sync WHERE post_id = ?1",
                vec![DbValue::Text(post_id.to_string())],
            )
            .await?;

        if let Some(row) = existing.first() {
            if row.get_str("content_hash") == Some(content_hash.as_str()) {
                return Ok(()); // No change
            }
        }

        // Generate embedding
        let embed_text = format!("{title}\n\n{content}");
        let vector = self.embed(&embed_text).await?;

        // Build metadata
        let mut metadata = HashMap::new();
        metadata.insert("title".into(), serde_json::Value::String(title.to_string()));
        metadata.insert("slug".into(), serde_json::Value::String(slug.to_string()));
        metadata.insert(
            "status".into(),
            serde_json::Value::String(status.to_string()),
        );
        metadata.insert(
            "post_id".into(),
            serde_json::Value::String(post_id.to_string()),
        );

        // Upsert to Pinecone (use post_id as vector ID)
        let pinecone_id = format!("post-{post_id}");
        self.pinecone
            .upsert(&pinecone_id, vector, metadata)
            .await?;

        // Update sync record
        db.execute(
            "INSERT INTO embedding_sync (post_id, pinecone_id, content_hash, synced_at)
             VALUES (?1, ?2, ?3, datetime('now'))
             ON CONFLICT(post_id) DO UPDATE SET pinecone_id = ?2, content_hash = ?3, synced_at = datetime('now')",
            vec![
                DbValue::Text(post_id.to_string()),
                DbValue::Text(pinecone_id),
                DbValue::Text(content_hash),
            ],
        )
        .await?;

        tracing::info!("Synced post {post_id} to Pinecone");
        Ok(())
    }

    /// Delete a post's vector from Pinecone.
    pub async fn delete_post(&self, db: &DynDb, post_id: &str) -> anyhow::Result<()> {
        let rows = db
            .query(
                "SELECT pinecone_id FROM embedding_sync WHERE post_id = ?1",
                vec![DbValue::Text(post_id.to_string())],
            )
            .await?;

        if let Some(row) = rows.first() {
            if let Some(pinecone_id) = row.get_string("pinecone_id") {
                self.pinecone.delete(vec![pinecone_id]).await?;
            }
        }

        db.execute(
            "DELETE FROM embedding_sync WHERE post_id = ?1",
            vec![DbValue::Text(post_id.to_string())],
        )
        .await?;

        Ok(())
    }

    /// Search for posts using semantic similarity.
    pub async fn search(&self, query: &str, top_k: usize) -> anyhow::Result<Vec<SearchResult>> {
        let vector = self.embed(query).await?;
        let response = self.pinecone.query(vector, top_k).await?;

        Ok(response
            .matches
            .into_iter()
            .map(|m| {
                let metadata = m.metadata.unwrap_or_default();
                SearchResult {
                    post_id: metadata
                        .get("post_id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    slug: metadata
                        .get("slug")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    title: metadata
                        .get("title")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    score: m.score,
                }
            })
            .collect())
    }
}

#[derive(Debug, Clone)]
pub struct SearchResult {
    pub post_id: String,
    pub slug: String,
    pub title: String,
    pub score: f32,
}

fn hash_content(content: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    hex::encode(hasher.finalize())
}
