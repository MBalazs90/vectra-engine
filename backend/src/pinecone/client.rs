use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Minimal Pinecone REST API client for upsert, query, and delete.
pub struct PineconeClient {
    http: Client,
    index_host: String,
    api_key: String,
}

#[derive(Debug, Serialize)]
struct UpsertRequest {
    vectors: Vec<UpsertVector>,
}

#[derive(Debug, Serialize)]
struct UpsertVector {
    id: String,
    values: Vec<f32>,
    metadata: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct QueryRequest {
    vector: Vec<f32>,
    #[serde(rename = "topK")]
    top_k: usize,
    #[serde(rename = "includeMetadata")]
    include_metadata: bool,
}

#[derive(Debug, Deserialize)]
pub struct QueryResponse {
    pub matches: Vec<QueryMatch>,
}

#[derive(Debug, Deserialize)]
pub struct QueryMatch {
    pub id: String,
    pub score: f32,
    pub metadata: Option<HashMap<String, serde_json::Value>>,
}

#[derive(Debug, Serialize)]
struct DeleteRequest {
    ids: Vec<String>,
}

impl PineconeClient {
    pub fn new(index_host: &str, api_key: &str) -> Self {
        Self {
            http: Client::new(),
            index_host: index_host.trim_end_matches('/').to_string(),
            api_key: api_key.to_string(),
        }
    }

    /// Upsert a single vector with metadata.
    pub async fn upsert(
        &self,
        id: &str,
        values: Vec<f32>,
        metadata: HashMap<String, serde_json::Value>,
    ) -> anyhow::Result<()> {
        let body = UpsertRequest {
            vectors: vec![UpsertVector {
                id: id.to_string(),
                values,
                metadata,
            }],
        };

        let resp = self
            .http
            .post(format!("{}/vectors/upsert", self.index_host))
            .header("Api-Key", &self.api_key)
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let text = resp.text().await?;
            anyhow::bail!("Pinecone upsert failed: {text}");
        }

        Ok(())
    }

    /// Query for the top-K nearest vectors.
    pub async fn query(
        &self,
        vector: Vec<f32>,
        top_k: usize,
    ) -> anyhow::Result<QueryResponse> {
        let body = QueryRequest {
            vector,
            top_k,
            include_metadata: true,
        };

        let resp = self
            .http
            .post(format!("{}/query", self.index_host))
            .header("Api-Key", &self.api_key)
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let text = resp.text().await?;
            anyhow::bail!("Pinecone query failed: {text}");
        }

        Ok(resp.json().await?)
    }

    /// Delete vectors by IDs.
    pub async fn delete(&self, ids: Vec<String>) -> anyhow::Result<()> {
        let body = DeleteRequest { ids };

        let resp = self
            .http
            .post(format!("{}/vectors/delete", self.index_host))
            .header("Api-Key", &self.api_key)
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let text = resp.text().await?;
            anyhow::bail!("Pinecone delete failed: {text}");
        }

        Ok(())
    }
}
