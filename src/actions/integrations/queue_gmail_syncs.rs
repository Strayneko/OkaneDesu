use crate::jobs::SyncGmail;
use crate::models::{Integration, IntegrationStatus, SyncKind};

/// Revoked or failing-auth integrations are skipped until the user reconnects.
pub async fn queue_gmail_syncs() -> laravel::Result<()> {
    let integrations = Integration::query()
        .filter(Integration::status.eq(IntegrationStatus::Active))
        .get()
        .await?;

    for integration in integrations {
        SyncGmail {
            integration_id: integration.id,
            kind: SyncKind::Incremental,
            scheduled: true,
        }
        .dispatch()
        .await?;
    }

    Ok(())
}
