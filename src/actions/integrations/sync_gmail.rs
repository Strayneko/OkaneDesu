use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::ingestion::queue_pending_emails;
use crate::actions::integrations::{import_gmail_history, import_gmail_messages};
use crate::models::{Integration, IntegrationSender, IntegrationStatus, SyncKind, SyncRun, SyncStatus};

const NO_SENDER: &str = "No bank sender is set for this mailbox, so there is nothing to import.";
const INTERRUPTED: &str = "Interrupted before it finished (timeout or worker restart).";

/// Runs one sync and records it in `sync_runs`. Errors are returned after recording so the job can retry.
pub async fn sync_gmail(mut integration: Integration, kind: SyncKind, scheduled: bool) -> laravel::Result<()> {
    if integration.status != IntegrationStatus::Active {
        return Ok(());
    }

    // A job cut off by its 10-minute timeout or a crash never reaches `finish`, so close its row here.
    let stale_before = laravel::now().minus(10.minutes()).timestamp();
    update!(SyncRun::query()
        .filter(SyncRun::integration_id.eq(integration.id))
        .filter(SyncRun::status.eq(SyncStatus::Running))
        .filter(SyncRun::started_at.lt(stale_before)) {
        status: SyncStatus::Failed,
        error: INTERRUPTED,
        finished_at: laravel::now().timestamp(),
    })
    .await?;

    let mut run = create!(SyncRun {
        integration_id: integration.id,
        kind: kind,
        scheduled: scheduled,
        started_at: laravel::now().timestamp(),
    })
    .await?;

    let senders = IntegrationSender::query()
        .filter(IntegrationSender::integration_id.eq(integration.id))
        .get()
        .await?;
    if senders.is_empty() {
        finish(&mut run, &mut integration, Err(NO_SENDER.to_owned())).await?;
        return Ok(());
    }

    let result = match kind {
        SyncKind::Incremental => match import_gmail_history(&mut integration, &run, &senders).await {
            Ok(Some(stored)) => Ok(stored),
            Ok(None) => {
                update!(run { kind: SyncKind::Resync }).await?;
                import_gmail_messages(&mut integration, &run, SyncKind::Resync, &senders).await
            }
            Err(error) => Err(error),
        },
        SyncKind::Initial | SyncKind::Resync => import_gmail_messages(&mut integration, &run, kind, &senders).await,
    };

    match result {
        Ok(stored) => {
            finish(&mut run, &mut integration, Ok(stored)).await?;
            queue_pending_emails(integration.id).await
        }
        Err(error) => {
            finish(&mut run, &mut integration, Err(error.to_string())).await?;
            Err(error)
        }
    }
}

async fn finish(run: &mut SyncRun, integration: &mut Integration, outcome: Result<u64, String>) -> laravel::Result<()> {
    let now = laravel::now().timestamp();
    match outcome {
        Ok(stored) => {
            update!(run {
                status: SyncStatus::Succeeded,
                finished_at: now,
                messages_found: i32::try_from(stored).unwrap_or(i32::MAX),
            })
            .await?;
            update!(integration {
                last_synced_at: now,
                last_error: None::<String>,
            })
            .await
        }
        Err(error) => {
            update!(run {
                status: SyncStatus::Failed,
                finished_at: now,
                error: &error,
            })
            .await?;
            update!(integration { last_error: &error }).await
        }
    }
}
