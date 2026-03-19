use std::sync::Arc;

use url::Url;
use webauthn_rs::prelude::*;

pub type WebauthnInstance = Arc<Webauthn>;

pub fn build_webauthn(rp_id: &str, rp_origin: &str) -> anyhow::Result<WebauthnInstance> {
    let rp_origin =
        Url::parse(rp_origin).map_err(|e| anyhow::anyhow!("Invalid RP_ORIGIN: {e}"))?;

    let builder = WebauthnBuilder::new(rp_id, &rp_origin)
        .map_err(|e| anyhow::anyhow!("WebauthnBuilder error: {e}"))?;

    let webauthn = builder
        .build()
        .map_err(|e| anyhow::anyhow!("Webauthn build error: {e}"))?;

    Ok(Arc::new(webauthn))
}
