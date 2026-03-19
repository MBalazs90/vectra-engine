use std::future::Future;
use std::pin::Pin;

use base64::Engine;
use reqwest::Client;
use serde::Deserialize;

use super::{DbClient, DbValue, Row};

/// Cloudflare D1 HTTP API client.
/// Uses the REST API to execute SQL against a D1 database.
pub struct D1HttpClient {
    http: Client,
    account_id: String,
    database_id: String,
    api_token: String,
}

#[derive(Debug, Deserialize)]
struct D1Response {
    result: Vec<D1Result>,
    success: bool,
    errors: Vec<D1Error>,
}

#[derive(Debug, Deserialize)]
struct D1Result {
    results: Option<Vec<serde_json::Map<String, serde_json::Value>>>,
    meta: Option<D1Meta>,
}

#[derive(Debug, Deserialize)]
struct D1Meta {
    changes: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct D1Error {
    message: String,
}

impl D1HttpClient {
    pub fn new(account_id: &str, database_id: &str, api_token: &str) -> Self {
        Self {
            http: Client::new(),
            account_id: account_id.to_string(),
            database_id: database_id.to_string(),
            api_token: api_token.to_string(),
        }
    }

    fn api_url(&self) -> String {
        format!(
            "https://api.cloudflare.com/client/v4/accounts/{}/d1/database/{}/query",
            self.account_id, self.database_id
        )
    }

    async fn execute_sql(
        &self,
        sql: &str,
        params: Vec<DbValue>,
    ) -> anyhow::Result<D1Response> {
        let params_json: Vec<serde_json::Value> = params
            .into_iter()
            .map(|v| match v {
                DbValue::Null => serde_json::Value::Null,
                DbValue::Integer(n) => serde_json::json!(n),
                DbValue::Real(f) => serde_json::json!(f),
                DbValue::Text(s) => serde_json::json!(s),
                DbValue::Blob(b) => {
                    serde_json::json!(base64::engine::general_purpose::STANDARD.encode(&b))
                }
            })
            .collect();

        let body = serde_json::json!({
            "sql": sql,
            "params": params_json,
        });

        let resp = self
            .http
            .post(self.api_url())
            .header("Authorization", format!("Bearer {}", self.api_token))
            .json(&body)
            .send()
            .await?;

        if !resp.status().is_success() {
            let text = resp.text().await?;
            anyhow::bail!("D1 API error: {text}");
        }

        let d1_resp: D1Response = resp.json().await?;

        if !d1_resp.success {
            let msgs: Vec<String> = d1_resp.errors.iter().map(|e| e.message.clone()).collect();
            anyhow::bail!("D1 query failed: {}", msgs.join(", "));
        }

        Ok(d1_resp)
    }
}

fn json_to_dbvalue(v: &serde_json::Value) -> DbValue {
    match v {
        serde_json::Value::Null => DbValue::Null,
        serde_json::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                DbValue::Integer(i)
            } else if let Some(f) = n.as_f64() {
                DbValue::Real(f)
            } else {
                DbValue::Text(n.to_string())
            }
        }
        serde_json::Value::String(s) => DbValue::Text(s.clone()),
        serde_json::Value::Bool(b) => DbValue::Integer(if *b { 1 } else { 0 }),
        other => DbValue::Text(other.to_string()),
    }
}

impl DbClient for D1HttpClient {
    fn execute(
        &self,
        sql: &str,
        params: Vec<DbValue>,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<u64>> + Send + '_>> {
        let sql = sql.to_string();
        Box::pin(async move {
            let resp = self.execute_sql(&sql, params).await?;
            let changes = resp
                .result
                .first()
                .and_then(|r| r.meta.as_ref())
                .and_then(|m| m.changes)
                .unwrap_or(0);
            Ok(changes)
        })
    }

    fn query(
        &self,
        sql: &str,
        params: Vec<DbValue>,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<Vec<Row>>> + Send + '_>> {
        let sql = sql.to_string();
        Box::pin(async move {
            let resp = self.execute_sql(&sql, params).await?;

            let rows_data = resp
                .result
                .first()
                .and_then(|r| r.results.as_ref())
                .cloned()
                .unwrap_or_default();

            let rows = rows_data
                .into_iter()
                .map(|obj| {
                    let columns = obj
                        .into_iter()
                        .map(|(k, v)| (k, json_to_dbvalue(&v)))
                        .collect();
                    Row { columns }
                })
                .collect();

            Ok(rows)
        })
    }
}
