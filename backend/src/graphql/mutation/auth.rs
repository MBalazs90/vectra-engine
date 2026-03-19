use async_graphql::{Context, Object, Result, SimpleObject};
use tower_sessions::Session;
use webauthn_rs::prelude::*;

use crate::auth::session::{
    AuthUser, SESSION_AUTH_STATE_KEY, SESSION_REG_STATE_KEY, SESSION_USER_KEY,
};
use crate::auth::totp as totp_auth;
use crate::auth::webauthn::WebauthnInstance;
use crate::db::{DbValue, DynDb};

#[derive(SimpleObject)]
pub struct AuthResponse {
    pub success: bool,
    pub user_id: Option<String>,
    pub username: Option<String>,
}

#[derive(SimpleObject)]
pub struct TotpSetupResponse {
    /// Base32-encoded TOTP secret (for manual entry).
    pub secret: String,
    /// QR code as a data:image/png;base64,... URI.
    pub qr_data_uri: String,
    /// otpauth:// provisioning URI.
    pub provisioning_uri: String,
}

#[derive(Default)]
pub struct AuthMutation;

#[Object]
impl AuthMutation {
    /// Begin passkey registration. Only existing users (created by an admin)
    /// can register a passkey. Public self-registration is disabled.
    async fn begin_registration(
        &self,
        ctx: &Context<'_>,
        username: String,
        display_name: String,
    ) -> Result<serde_json::Value> {
        let webauthn = ctx.data::<WebauthnInstance>()?;
        let db = ctx.data::<DynDb>()?;
        let session = ctx.data::<Session>()?;

        // Validate inputs
        if username.len() < 3 || username.len() > 50 {
            return Err("Username must be 3-50 characters".into());
        }
        if !username
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
        {
            return Err(
                "Username must contain only letters, numbers, underscores, and hyphens".into(),
            );
        }
        if display_name.trim().is_empty() || display_name.len() > 100 {
            return Err("Display name must be 1-100 characters".into());
        }

        // User must already exist (pre-created by admin). Public registration is disabled.
        let existing = db
            .query(
                "SELECT id, role FROM users WHERE username = ?1",
                vec![DbValue::Text(username.clone())],
            )
            .await?;

        let user_row = existing
            .first()
            .ok_or("User not found. Contact an administrator to create your account.")?;
        let user_id_str = user_row.get_string("id").ok_or("Internal error")?;
        let user_id: uuid::Uuid = user_id_str.parse().map_err(|_| "Internal error")?;

        // Check if they already have a passkey registered
        let cred_count = db
            .query(
                "SELECT COUNT(*) as cnt FROM webauthn_credentials WHERE user_id = ?1",
                vec![DbValue::Text(user_id_str.clone())],
            )
            .await?;
        let has_passkey = cred_count
            .first()
            .and_then(|r| r.get_i64("cnt"))
            .unwrap_or(0)
            > 0;
        if has_passkey {
            return Err(
                "A passkey is already registered for this account. Use login instead.".into(),
            );
        }

        let (ccr, reg_state) = webauthn
            .start_passkey_registration(user_id, &username, &display_name, None)
            .map_err(|e| {
                tracing::error!("WebAuthn error: {e}");
                "Authentication error"
            })?;

        session
            .insert(
                SESSION_REG_STATE_KEY,
                serde_json::to_string(&(
                    user_id_str.clone(),
                    username.clone(),
                    display_name.clone(),
                    reg_state,
                ))?,
            )
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?;

        Ok(serde_json::to_value(ccr)?)
    }

    /// Complete passkey registration — takes the browser's credential response.
    async fn complete_registration(
        &self,
        ctx: &Context<'_>,
        credential: serde_json::Value,
    ) -> Result<AuthResponse> {
        let webauthn = ctx.data::<WebauthnInstance>()?;
        let db = ctx.data::<DynDb>()?;
        let session = ctx.data::<Session>()?;

        // Retrieve registration state
        let state_json: String = session
            .get(SESSION_REG_STATE_KEY)
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?
            .ok_or("No registration in progress")?;

        let (user_id_str, username, _display_name, reg_state): (
            String,
            String,
            String,
            PasskeyRegistration,
        ) = serde_json::from_str(&state_json)?;

        let reg_credential: RegisterPublicKeyCredential = serde_json::from_value(credential)?;

        let passkey = webauthn
            .finish_passkey_registration(&reg_credential, &reg_state)
            .map_err(|e| {
                tracing::error!("Registration verification failed: {e}");
                "Registration failed"
            })?;

        // Look up user's role (user already exists — created by admin)
        let user_rows = db
            .query(
                "SELECT role FROM users WHERE id = ?1",
                vec![DbValue::Text(user_id_str.clone())],
            )
            .await?;
        let role = user_rows
            .first()
            .and_then(|r| r.get_string("role"))
            .unwrap_or_else(|| "author".into());

        // Store passkey credential
        let cred_id = uuid::Uuid::new_v4().to_string();
        let cred_json = serde_json::to_string(&passkey)?;
        db.execute(
            "INSERT INTO webauthn_credentials (id, user_id, credential_json) VALUES (?1, ?2, ?3)",
            vec![
                DbValue::Text(cred_id),
                DbValue::Text(user_id_str.clone()),
                DbValue::Text(cred_json),
            ],
        )
        .await?;

        // Regenerate session ID to prevent fixation, then set user
        session.cycle_id().await.map_err(|e| {
            tracing::error!("Session error: {e}");
            "Internal error"
        })?;

        let auth_user = AuthUser {
            user_id: user_id_str.clone(),
            username: username.clone(),
            role,
        };
        session
            .insert(SESSION_USER_KEY, serde_json::to_string(&auth_user)?)
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?;

        // Clean up reg state
        session
            .remove::<String>(SESSION_REG_STATE_KEY)
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?;

        Ok(AuthResponse {
            success: true,
            user_id: Some(user_id_str),
            username: Some(username),
        })
    }

    /// Begin passkey login — returns a RequestChallengeResponse (JSON).
    async fn begin_login(&self, ctx: &Context<'_>, username: String) -> Result<serde_json::Value> {
        let webauthn = ctx.data::<WebauthnInstance>()?;
        let db = ctx.data::<DynDb>()?;
        let session = ctx.data::<Session>()?;

        // Look up user
        let user_rows = db
            .query(
                "SELECT id, role FROM users WHERE username = ?1",
                vec![DbValue::Text(username.clone())],
            )
            .await?;
        let user_row = user_rows.first().ok_or("Invalid credentials")?;
        let user_id = user_row.get_string("id").ok_or("Missing user id")?;
        let role = user_row
            .get_string("role")
            .unwrap_or_else(|| "author".into());

        // Fetch stored passkeys
        let cred_rows = db
            .query(
                "SELECT credential_json FROM webauthn_credentials WHERE user_id = ?1",
                vec![DbValue::Text(user_id.clone())],
            )
            .await?;

        if cred_rows.is_empty() {
            return Err("No passkeys registered for this user".into());
        }

        let passkeys: Vec<Passkey> = cred_rows
            .iter()
            .filter_map(|r| r.get_str("credential_json"))
            .filter_map(|s| serde_json::from_str(s).ok())
            .collect();

        if passkeys.is_empty() {
            return Err("Failed to parse stored credentials".into());
        }

        let (rcr, auth_state) = webauthn
            .start_passkey_authentication(&passkeys)
            .map_err(|e| {
                tracing::error!("WebAuthn error: {e}");
                "Authentication error"
            })?;

        // Store auth state
        session
            .insert(
                SESSION_AUTH_STATE_KEY,
                serde_json::to_string(&(user_id, username, role, auth_state))?,
            )
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?;

        Ok(serde_json::to_value(rcr)?)
    }

    /// Complete passkey login — verifies the browser's assertion.
    async fn complete_login(
        &self,
        ctx: &Context<'_>,
        credential: serde_json::Value,
    ) -> Result<AuthResponse> {
        let webauthn = ctx.data::<WebauthnInstance>()?;
        let session = ctx.data::<Session>()?;

        // Retrieve auth state
        let state_json: String = session
            .get(SESSION_AUTH_STATE_KEY)
            .await
            .map_err(|e| format!("Session error: {e}"))?
            .ok_or("No login in progress")?;

        let (user_id, username, role, auth_state): (String, String, String, PasskeyAuthentication) =
            serde_json::from_str(&state_json)?;

        let auth_credential: PublicKeyCredential = serde_json::from_value(credential)?;

        // Finish authentication
        let _auth_result = webauthn
            .finish_passkey_authentication(&auth_credential, &auth_state)
            .map_err(|e| {
                tracing::error!("Authentication verification failed: {e}");
                "Authentication failed"
            })?;

        // Regenerate session ID to prevent fixation, then set user
        session.cycle_id().await.map_err(|e| {
            tracing::error!("Session error: {e}");
            "Internal error"
        })?;

        let auth_user = AuthUser {
            user_id: user_id.clone(),
            username: username.clone(),
            role,
        };
        session
            .insert(SESSION_USER_KEY, serde_json::to_string(&auth_user)?)
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?;

        // Clean up
        session
            .remove::<String>(SESSION_AUTH_STATE_KEY)
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?;

        Ok(AuthResponse {
            success: true,
            user_id: Some(user_id),
            username: Some(username),
        })
    }

    // ── TOTP (Google Authenticator) ──

    /// Set up TOTP for a user. Requires the user to already be authenticated.
    /// Returns the secret, QR code, and provisioning URI.
    /// The TOTP is NOT activated until `confirmTotp` is called with a valid code.
    async fn setup_totp(&self, ctx: &Context<'_>) -> Result<TotpSetupResponse> {
        let auth_user = ctx
            .data_opt::<AuthUser>()
            .ok_or("Authentication required")?;
        let db = ctx.data::<DynDb>()?;
        let session = ctx.data::<Session>()?;

        // Generate secret
        let (totp, secret_b32) = totp_auth::generate_totp(&auth_user.username).map_err(|e| {
            tracing::error!("TOTP generation failed: {e}");
            "Failed to generate TOTP"
        })?;

        let provisioning_uri = totp.get_url();

        let qr_data_uri = totp_auth::generate_qr_data_uri(&secret_b32, &auth_user.username)
            .map_err(|e| {
                tracing::error!("QR generation failed: {e}");
                "Failed to generate QR code"
            })?;

        // Store pending secret in session (not in DB until confirmed)
        session
            .insert("totp_pending_secret", &secret_b32)
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?;

        Ok(TotpSetupResponse {
            secret: secret_b32,
            qr_data_uri,
            provisioning_uri,
        })
    }

    /// Confirm TOTP setup by verifying a code from the authenticator app.
    /// This saves the secret to the user's account, enabling TOTP login.
    async fn confirm_totp(&self, ctx: &Context<'_>, code: String) -> Result<bool> {
        let auth_user = ctx
            .data_opt::<AuthUser>()
            .ok_or("Authentication required")?;
        let db = ctx.data::<DynDb>()?;
        let session = ctx.data::<Session>()?;

        let secret_b32: String = session
            .get("totp_pending_secret")
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?
            .ok_or("No TOTP setup in progress. Call setupTotp first.")?;

        // Verify the code
        let valid =
            totp_auth::verify_totp(&secret_b32, &auth_user.username, &code).map_err(|e| {
                tracing::error!("TOTP verify error: {e}");
                "Verification failed"
            })?;

        if !valid {
            return Err("Invalid code. Please try again.".into());
        }

        // Save to DB
        db.execute(
            "UPDATE users SET totp_secret = ?1 WHERE id = ?2",
            vec![
                DbValue::Text(secret_b32),
                DbValue::Text(auth_user.user_id.clone()),
            ],
        )
        .await?;

        // Clean up session
        session
            .remove::<String>("totp_pending_secret")
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?;

        tracing::info!("TOTP enabled for user {}", auth_user.username);
        Ok(true)
    }

    /// Disable TOTP for the current user.
    async fn disable_totp(&self, ctx: &Context<'_>) -> Result<bool> {
        let auth_user = ctx
            .data_opt::<AuthUser>()
            .ok_or("Authentication required")?;
        let db = ctx.data::<DynDb>()?;

        db.execute(
            "UPDATE users SET totp_secret = NULL WHERE id = ?1",
            vec![DbValue::Text(auth_user.user_id.clone())],
        )
        .await?;

        tracing::info!("TOTP disabled for user {}", auth_user.username);
        Ok(true)
    }

    /// Login with username + TOTP code (alternative to passkey).
    async fn login_with_totp(
        &self,
        ctx: &Context<'_>,
        username: String,
        code: String,
    ) -> Result<AuthResponse> {
        let db = ctx.data::<DynDb>()?;
        let session = ctx.data::<Session>()?;

        // Validate
        if username.is_empty() || code.len() != 6 {
            return Err("Invalid credentials".into());
        }

        // Look up user
        let user_rows = db
            .query(
                "SELECT id, role, totp_secret FROM users WHERE username = ?1",
                vec![DbValue::Text(username.clone())],
            )
            .await?;
        let user_row = user_rows.first().ok_or("Invalid credentials")?;
        let user_id = user_row.get_string("id").ok_or("Internal error")?;
        let role = user_row
            .get_string("role")
            .unwrap_or_else(|| "author".into());
        let totp_secret = user_row
            .get_string("totp_secret")
            .ok_or("TOTP is not enabled for this account")?;

        // Verify code
        let valid = totp_auth::verify_totp(&totp_secret, &username, &code).map_err(|e| {
            tracing::error!("TOTP verify error: {e}");
            "Verification failed"
        })?;

        if !valid {
            return Err("Invalid code".into());
        }

        // Regenerate session + set user
        session.cycle_id().await.map_err(|e| {
            tracing::error!("Session error: {e}");
            "Internal error"
        })?;

        let auth_user = AuthUser {
            user_id: user_id.clone(),
            username: username.clone(),
            role,
        };
        session
            .insert(SESSION_USER_KEY, serde_json::to_string(&auth_user)?)
            .await
            .map_err(|e| {
                tracing::error!("Session error: {e}");
                "Internal error"
            })?;

        Ok(AuthResponse {
            success: true,
            user_id: Some(user_id),
            username: Some(username),
        })
    }

    /// Log out — destroys the session.
    async fn logout(&self, ctx: &Context<'_>) -> Result<bool> {
        let session = ctx.data::<Session>()?;
        session.flush().await.map_err(|e| {
            tracing::error!("Session error: {e}");
            "Internal error"
        })?;
        Ok(true)
    }

    /// Get the currently authenticated user.
    async fn me(&self, ctx: &Context<'_>) -> Result<Option<AuthResponse>> {
        let auth_user = ctx.data_opt::<AuthUser>();
        Ok(auth_user.map(|u| AuthResponse {
            success: true,
            user_id: Some(u.user_id.clone()),
            username: Some(u.username.clone()),
        }))
    }
}
