use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::http::handlers::integrations;
use crate::jobs::SyncGmail;
use crate::models::{EmailMessage, Integration, IntegrationPolicy, SyncKind, SyncRun, User};

pub async fn show(
    Authenticated(user): Authenticated<User>,
    integration: Integration,
    run: SyncRun,
) -> laravel::Result<Page> {
    user.authorize(IntegrationPolicy::manage, &integration).await?;
    if run.integration_id != integration.id {
        laravel::abort!(404);
    }
    head::merge(Head::new().title("Sync details"));

    let emails = EmailMessage::query()
        .filter(EmailMessage::sync_run_id.eq(run.id))
        .order_by(EmailMessage::received_at.desc())
        .order_by(EmailMessage::id.desc())
        .get()
        .await?;

    Ok(inertia::render(
        "integrations/SyncRun",
        props! { integration, run, emails },
    ))
}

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
