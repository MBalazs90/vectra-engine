pub mod d1_http;
pub mod local_sqlite;
pub mod migrations;

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub use local_sqlite::LocalSqliteClient;

/// Row abstraction — a vector of (column_name, value) pairs.
#[derive(Debug, Clone)]
pub struct Row {
    pub columns: Vec<(String, DbValue)>,
}

impl Row {
    pub fn get(&self, col: &str) -> Option<&DbValue> {
        self.columns.iter().find(|(k, _)| k == col).map(|(_, v)| v)
    }

    pub fn get_str(&self, col: &str) -> Option<&str> {
        match self.get(col)? {
            DbValue::Text(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn get_i64(&self, col: &str) -> Option<i64> {
        match self.get(col)? {
            DbValue::Integer(n) => Some(*n),
            _ => None,
        }
    }

    pub fn get_string(&self, col: &str) -> Option<String> {
        self.get_str(col).map(String::from)
    }
}

#[derive(Debug, Clone)]
pub enum DbValue {
    Null,
    Integer(i64),
    Real(f64),
    Text(String),
    Blob(Vec<u8>),
}

impl DbValue {
    #[allow(dead_code)]
    pub fn as_str(&self) -> Option<&str> {
        match self {
            DbValue::Text(s) => Some(s),
            _ => None,
        }
    }
}

/// Trait abstracting DB access so we can swap LocalSqlite / D1Http.
pub trait DbClient: Send + Sync {
    fn execute(
        &self,
        sql: &str,
        params: Vec<DbValue>,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<u64>> + Send + '_>>;

    fn query(
        &self,
        sql: &str,
        params: Vec<DbValue>,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<Vec<Row>>> + Send + '_>>;
}

pub type DynDb = Arc<dyn DbClient>;
