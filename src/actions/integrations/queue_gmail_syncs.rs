use crate::config::services::Demo;
use crate::jobs::SyncGmail;
use crate::models::{Integration, IntegrationStatus, SyncKind, User};

/// Revoked or failing-auth integrations are skipped until the user reconnects, and the demo inbox is never synced.
pub async fn queue_gmail_syncs() -> laravel::Result<()> {
    let demo_ids: Vec<u64> = match Demo::email() {
        Some(email) => User::query().filter(User::email.eq(email)).pluck(User::id).await?,
        None => Vec::new(),
    };
    let integrations = Integration::query()
        .filter(Integration::status.eq(IntegrationStatus::Active))
        .filter(Integration::user_id.is_not_in(&demo_ids))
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
