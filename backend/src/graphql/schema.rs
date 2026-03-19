use std::sync::Arc;

use async_graphql::{EmptySubscription, Schema};

use super::mutation::MutationRoot;
use super::query::QueryRoot;
use crate::auth::webauthn::WebauthnInstance;
use crate::db::DynDb;
use crate::services::ai_metadata::AiMetadataService;
use crate::services::embedding::EmbeddingService;

pub type BlogSchema = Schema<QueryRoot, MutationRoot, EmptySubscription>;

pub fn build_schema(
    db: DynDb,
    webauthn: WebauthnInstance,
    embedding_svc: Option<Arc<EmbeddingService>>,
    ai_metadata_svc: Option<Arc<AiMetadataService>>,
    disable_introspection: bool,
) -> BlogSchema {
    let mut builder = Schema::build(QueryRoot, MutationRoot::default(), EmptySubscription)
        .data(db)
        .data(webauthn);

    if disable_introspection {
        builder = builder.disable_introspection();
    }

    if let Some(svc) = embedding_svc {
        builder = builder.data(svc);
    }

    if let Some(svc) = ai_metadata_svc {
        builder = builder.data(svc);
    }

    builder.finish()
}
