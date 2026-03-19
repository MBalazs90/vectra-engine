use serde::{Deserialize, Serialize};

/// The authenticated user extracted from a session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUser {
    pub user_id: String,
    pub username: String,
    pub role: String,
}

/// Session keys
pub const SESSION_USER_KEY: &str = "auth_user";
pub const SESSION_REG_STATE_KEY: &str = "reg_state";
pub const SESSION_AUTH_STATE_KEY: &str = "auth_state";
