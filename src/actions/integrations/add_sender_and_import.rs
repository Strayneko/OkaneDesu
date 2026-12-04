use crate::actions::integrations::add_integration_sender;
use crate::http::handlers::integrations::senders::SenderInput;
use crate::jobs::SyncGmail;
use crate::models::{Integration, IntegrationStatus, SyncKind};

/// Adds the sender and imports the chosen period right away, since the history cursor only sees new mail.
pub async fn add_sender_and_import(integration: &Integration, input: SenderInput) -> laravel::Result<()> {
    add_integration_sender(integration, input).await?;

    if integration.status == IntegrationStatus::Active {
        SyncGmail {
            integration_id: integration.id,
            kind: SyncKind::Initial,
            scheduled: false,
        }
        .dispatch()
        .await?;
    }
    Ok(())
}
