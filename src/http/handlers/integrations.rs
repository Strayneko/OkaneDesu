pub mod sync_runs;

use laravel::config::Section;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::config::services::Gmail;
use crate::models::{Integration, IntegrationPolicy, SyncRun, User};

#[laravel::input]
#[validate(authenticated)]
pub struct DisconnectInput {
    #[serde(default)]
    pub delete_transactions: bool,
}

pub async fn index(Authenticated(user): Authenticated<User>, gmail: Section<Gmail>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Integrations"));

    let integrations = Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .order_by(Integration::created_at)
        .get()
        .await?;
    let ids: Vec<u64> = integrations.iter().map(|integration| integration.id).collect();
    let runs = SyncRun::query()
        .filter(SyncRun::integration_id.is_in(&ids))
        .order_by(SyncRun::started_at.desc())
        .limit(20)
        .get()
        .await?;

    let google_configured = gmail.client_id.is_some() && gmail.client_secret.is_some();
    let sender_configured = gmail
        .mybca_sender
        .as_deref()
        .is_some_and(|sender| !sender.trim().is_empty());

    Ok(inertia::render(
        "integrations/Index",
        props! { integrations, runs, google_configured, sender_configured },
    ))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    integration: Integration,
    Valid(input): Valid<DisconnectInput>,
) -> laravel::Result<Redirect> {
    user.authorize(IntegrationPolicy::manage, &integration).await?;

    actions::integrations::disconnect_gmail(&user, integration, input.delete_transactions).await?;

    Ok(redirect!(index).with("status", "Gmail disconnected."))
}
