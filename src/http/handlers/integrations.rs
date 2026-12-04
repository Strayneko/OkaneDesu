pub mod senders;
pub mod sync_runs;

use laravel::config::Section;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions;
use crate::banks::BANKS;
use crate::config::services::Gmail;
use crate::models::{ImportPeriod, Integration, IntegrationPolicy, IntegrationSender, SyncRun, User};

#[laravel::input]
#[validate(authenticated)]
pub struct DisconnectInput {
    #[serde(default)]
    pub delete_transactions: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportPeriodInput {
    #[validate(required)]
    pub import_period: ImportPeriod,
    #[validate(required_if(import_period, "range"), label = "start date")]
    pub import_from: Option<Date>,
    #[validate(required_if(import_period, "range"), after_or_equal(import_from), label = "end date")]
    pub import_until: Option<Date>,
}

pub async fn index(Authenticated(user): Authenticated<User>, gmail: Section<Gmail>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Gmail sync"));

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

    let senders = IntegrationSender::query()
        .filter(IntegrationSender::integration_id.is_in(&ids))
        .order_by(IntegrationSender::created_at)
        .get()
        .await?;

    let google_configured = gmail.client_id.is_some() && gmail.client_secret.is_some();

    Ok(inertia::render(
        "integrations/Index",
        props! { integrations, senders, runs, google_configured, banks => bank_choices() },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    integration: Integration,
    Valid(input): Valid<ImportPeriodInput>,
) -> laravel::Result<Redirect> {
    user.authorize(IntegrationPolicy::manage, &integration).await?;

    actions::integrations::change_import_period(integration, input).await?;

    Ok(redirect!(index).with("status", "Import period saved. Importing that period now."))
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

#[derive(serde::Serialize)]
pub struct BankChoice {
    key: &'static str,
    name: &'static str,
    suggested_sender: &'static str,
}

pub fn bank_choices() -> Vec<BankChoice> {
    BANKS
        .iter()
        .map(|bank| BankChoice {
            key: bank.key(),
            name: bank.name(),
            suggested_sender: bank.suggested_sender(),
        })
        .collect()
}
