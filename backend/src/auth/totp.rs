use totp_rs::{Algorithm, Secret, TOTP};

const ISSUER: &str = "AstroPaper";

/// Generate a new TOTP instance for a user, returning (totp, base32_secret).
pub fn generate_totp(username: &str) -> anyhow::Result<(TOTP, String)> {
    let secret = Secret::generate_secret();
    let secret_bytes = secret.to_bytes()?;
    let secret_b32 = Secret::Raw(secret_bytes.clone()).to_encoded().to_string();

    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret_bytes,
        Some(ISSUER.to_string()),
        username.to_string(),
    )?;

    Ok((totp, secret_b32))
}

/// Build a TOTP instance from a stored base32 secret.
pub fn totp_from_secret(secret_b32: &str, username: &str) -> anyhow::Result<TOTP> {
    let secret = Secret::Encoded(secret_b32.to_string());
    let totp = TOTP::new(
        Algorithm::SHA1,
        6,
        1,
        30,
        secret.to_bytes()?,
        Some(ISSUER.to_string()),
        username.to_string(),
    )?;
    Ok(totp)
}

/// Verify a 6-digit TOTP code against a stored secret.
pub fn verify_totp(secret_b32: &str, username: &str, code: &str) -> anyhow::Result<bool> {
    let totp = totp_from_secret(secret_b32, username)?;
    Ok(totp.check_current(code)?)
}

/// Generate a QR code as a data URI (PNG base64).
pub fn generate_qr_data_uri(secret_b32: &str, username: &str) -> anyhow::Result<String> {
    let totp = totp_from_secret(secret_b32, username)?;
    let qr_png = totp.get_qr_png().map_err(|e| anyhow::anyhow!("{e}"))?;
    Ok(format!(
        "data:image/png;base64,{}",
        base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &qr_png)
    ))
}
