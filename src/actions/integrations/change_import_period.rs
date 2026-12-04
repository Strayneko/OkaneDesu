use crate::actions::integrations::save_import_period;
use crate::http::handlers::integrations::ImportPeriodInput;
use crate::jobs::SyncGmail;
use crate::models::{Integration, IntegrationStatus, SyncKind};

/// Saves the period and imports its window right away; mail already stored is skipped.
pub async fn change_import_period(mut integration: Integration, input: ImportPeriodInput) -> laravel::Result<()> {
    save_import_period(&mut integration, input).await?;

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
