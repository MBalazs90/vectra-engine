use std::env;

use serde::Deserialize;

/// Application configuration loaded from YAML + env vars.
///
/// Load order (later overrides earlier):
/// 1. `config/default.yaml`
/// 2. `config/{APP_ENV}.yaml` (staging, production, etc.)
/// 3. Environment variables (flat: `SERVER__HOST`, `AUTH__RP_ID`, etc.)
/// 4. `.env` file (via dotenvy, loaded before this)
///
/// YAML values can reference env vars with `${VAR_NAME}` syntax.
#[derive(Debug, Clone, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub auth: AuthConfig,
    pub security: SecurityConfig,
    pub cdn: CdnConfig,
    pub d1: D1Config,
    pub pinecone: PineconeConfig,
    pub openai: OpenAiConfig,
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct AuthConfig {
    pub rp_id: String,
    pub rp_origin: String,
    pub session_secret: String,
    pub admin_username: String,
    pub admin_display_name: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SecurityConfig {
    #[serde(default)]
    pub graphql_secret: String,
    #[serde(default)]
    pub admin_secret: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CdnConfig {
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub cf_zone_id: String,
    #[serde(default)]
    pub cf_api_token: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct D1Config {
    #[serde(default)]
    pub account_id: String,
    #[serde(default)]
    pub database_id: String,
    #[serde(default)]
    pub api_token: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct PineconeConfig {
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub index_host: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct OpenAiConfig {
    #[serde(default)]
    pub api_key: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let app_env = env::var("APP_ENV").unwrap_or_else(|_| "default".into());
        tracing::info!("Loading config for environment: {app_env}");

        let config_dir = env::var("CONFIG_DIR").unwrap_or_else(|_| "../config".into());

        let builder = config::Config::builder()
            // 1. Default config
            .add_source(config::File::with_name(&format!("{config_dir}/default")).required(false))
            // 2. Environment-specific config
            .add_source(config::File::with_name(&format!("{config_dir}/{app_env}")).required(false))
            // 3. Environment variables (separator: __ maps to nested keys)
            //    e.g. SERVER__PORT=8080 → server.port = 8080
            .add_source(
                config::Environment::default()
                    .separator("__")
                    .try_parsing(true),
            );

        let raw = builder.build()?;

        // Deserialize, then expand ${VAR} references in string values
        let mut cfg: Config = raw.try_deserialize()?;
        cfg.expand_env_vars();

        Ok(cfg)
    }

    /// Replace `${VAR_NAME}` patterns with actual env var values.
    fn expand_env_vars(&mut self) {
        expand(&mut self.server.host);
        expand(&mut self.database.url);
        expand(&mut self.auth.rp_id);
        expand(&mut self.auth.rp_origin);
        expand(&mut self.auth.session_secret);
        expand(&mut self.auth.admin_username);
        expand(&mut self.auth.admin_display_name);
        expand(&mut self.security.graphql_secret);
        expand(&mut self.security.admin_secret);
        expand(&mut self.cdn.url);
        expand(&mut self.cdn.cf_zone_id);
        expand(&mut self.cdn.cf_api_token);
        expand(&mut self.d1.account_id);
        expand(&mut self.d1.database_id);
        expand(&mut self.d1.api_token);
        expand(&mut self.pinecone.api_key);
        expand(&mut self.pinecone.index_host);
        expand(&mut self.openai.api_key);
        expand(&mut self.logging.level);
    }

    pub fn listen_addr(&self) -> String {
        format!("{}:{}", self.server.host, self.server.port)
    }

    pub fn is_production(&self) -> bool {
        !self.auth.rp_origin.contains("localhost")
    }

    // Helper accessors for optional values (empty string → None)

    pub fn cdn_url(&self) -> Option<&str> {
        non_empty(&self.cdn.url)
    }

    #[allow(dead_code)]
    pub fn cf_zone_id(&self) -> Option<&str> {
        non_empty(&self.cdn.cf_zone_id)
    }

    #[allow(dead_code)]
    pub fn cf_api_token(&self) -> Option<&str> {
        non_empty(&self.cdn.cf_api_token)
    }

    pub fn d1_account_id(&self) -> Option<&str> {
        non_empty(&self.d1.account_id)
    }

    pub fn d1_database_id(&self) -> Option<&str> {
        non_empty(&self.d1.database_id)
    }

    pub fn d1_api_token(&self) -> Option<&str> {
        non_empty(&self.d1.api_token)
    }

    pub fn pinecone_api_key(&self) -> Option<&str> {
        non_empty(&self.pinecone.api_key)
    }

    pub fn pinecone_index_host(&self) -> Option<&str> {
        non_empty(&self.pinecone.index_host)
    }

    pub fn openai_api_key(&self) -> Option<&str> {
        non_empty(&self.openai.api_key)
    }

    #[allow(dead_code)]
    pub fn graphql_secret(&self) -> Option<&str> {
        non_empty(&self.security.graphql_secret)
    }
}

fn non_empty(s: &str) -> Option<&str> {
    if s.is_empty() { None } else { Some(s) }
}

/// Expand `${VAR_NAME}` patterns in a string with env var values.
fn expand(s: &mut String) {
    let mut result = s.clone();
    while let Some(start) = result.find("${") {
        if let Some(end) = result[start..].find('}') {
            let var_name = &result[start + 2..start + end];
            let value = env::var(var_name).unwrap_or_default();
            result = format!(
                "{}{}{}",
                &result[..start],
                value,
                &result[start + end + 1..]
            );
        } else {
            break;
        }
    }
    *s = result;
}
