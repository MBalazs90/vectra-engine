use std::future::Future;
use std::pin::Pin;

use libsql::{Connection, Database};

use super::{DbClient, DbValue, Row};

pub struct LocalSqliteClient {
    db: Database,
}

impl LocalSqliteClient {
    pub async fn new(url: &str) -> anyhow::Result<Self> {
        let db = libsql::Builder::new_local(url.strip_prefix("file:").unwrap_or(url))
            .build()
            .await?;
        Ok(Self { db })
    }

    async fn conn(&self) -> anyhow::Result<Connection> {
        let conn = self.db.connect()?;
        conn.execute("PRAGMA foreign_keys = ON", ()).await?;
        Ok(conn)
    }
}

fn to_libsql_value(v: DbValue) -> libsql::Value {
    match v {
        DbValue::Null => libsql::Value::Null,
        DbValue::Integer(n) => libsql::Value::Integer(n),
        DbValue::Real(f) => libsql::Value::Real(f),
        DbValue::Text(s) => libsql::Value::Text(s),
        DbValue::Blob(b) => libsql::Value::Blob(b),
    }
}

fn to_params(params: Vec<DbValue>) -> Vec<libsql::Value> {
    params.into_iter().map(to_libsql_value).collect()
}

async fn extract_rows(rows: &mut libsql::Rows) -> anyhow::Result<Vec<Row>> {
    let mut result = Vec::new();
    let col_count = rows.column_count();
    let col_names: Vec<String> = (0..col_count)
        .map(|i| rows.column_name(i).unwrap_or("").to_string())
        .collect();

    while let Some(row) = rows.next().await? {
        let mut columns = Vec::with_capacity(col_count as usize);
        for (i, name) in col_names.iter().enumerate() {
            let val: libsql::Value = row.get_value(i as i32)?;
            let db_val = match val {
                libsql::Value::Null => DbValue::Null,
                libsql::Value::Integer(n) => DbValue::Integer(n),
                libsql::Value::Real(f) => DbValue::Real(f),
                libsql::Value::Text(s) => DbValue::Text(s),
                libsql::Value::Blob(b) => DbValue::Blob(b),
            };
            columns.push((name.clone(), db_val));
        }
        result.push(Row { columns });
    }
    Ok(result)
}

impl DbClient for LocalSqliteClient {
    fn execute(
        &self,
        sql: &str,
        params: Vec<DbValue>,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<u64>> + Send + '_>> {
        let sql = sql.to_string();
        Box::pin(async move {
            let conn = self.conn().await?;
            let result = conn.execute(&sql, to_params(params)).await?;
            Ok(result)
        })
    }

    fn query(
        &self,
        sql: &str,
        params: Vec<DbValue>,
    ) -> Pin<Box<dyn Future<Output = anyhow::Result<Vec<Row>>> + Send + '_>> {
        let sql = sql.to_string();
        Box::pin(async move {
            let conn = self.conn().await?;
            let mut rows = conn.query(&sql, to_params(params)).await?;
            extract_rows(&mut rows).await
        })
    }
}
