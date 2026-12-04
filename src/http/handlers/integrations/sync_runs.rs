use laravel::prelude::*;

use crate::http::handlers::integrations;
use crate::jobs::SyncGmail;
use crate::models::{Integration, IntegrationPolicy, SyncKind, User};

pub async fn store(Authenticated(user): Authenticated<User>, integration: Integration) -> laravel::Result<Redirect> {
    user.authorize(IntegrationPolicy::manage, &integration).await?;

    SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Incremental,
        scheduled: false,
    }
    .dispatch()
    .await?;

    Ok(redirect!(integrations::index).with("status", "Sync started."))
}
