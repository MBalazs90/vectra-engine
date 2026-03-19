use async_graphql::Context;

use super::session::AuthUser;

/// Extract the current authenticated user from GraphQL context.
/// Returns an error if not authenticated.
pub fn require_auth<'a>(ctx: &'a Context<'a>) -> async_graphql::Result<&'a AuthUser> {
    ctx.data_opt::<AuthUser>()
        .ok_or_else(|| async_graphql::Error::new("Authentication required"))
}

/// Extract the current authenticated user, requiring admin role.
#[allow(dead_code)]
pub fn require_admin<'a>(ctx: &'a Context<'a>) -> async_graphql::Result<&'a AuthUser> {
    let user = require_auth(ctx)?;
    if user.role != "admin" {
        return Err(async_graphql::Error::new("Admin access required"));
    }
    Ok(user)
}
