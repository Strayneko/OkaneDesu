use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{SyncKind, SyncRun, SyncStatus, User};

use super::integrations::inbox;
use super::users::seeded_users;

#[seeder]
pub async fn sync_runs() -> laravel::Result<()> {
    super::integrations().await?;
    for user in seeded_users().await? {
        seed_sync_runs(user).await?;
    }

    Ok(())
}

async fn seed_sync_runs(user: User) -> laravel::Result<()> {
    let integration = inbox(&user).await?;
    let now = laravel::now();

    let initial = now.minus(90.days());
    create!(SyncRun {
        integration: &integration,
        kind: SyncKind::Initial,
        status: SyncStatus::Succeeded,
        started_at: initial.timestamp(),
        finished_at: initial.plus(2.minutes()).timestamp(),
        messages_found: 24,
        transactions_created: 20,
    })
    .await?;

    for days_ago in (1..=7).rev() {
        let started = now.minus(days_ago.days()).minus(2.hours());
        let failed = days_ago == 4;
        create!(SyncRun {
            integration: &integration,
            kind: SyncKind::Incremental,
            scheduled: true,
            status: if failed {
                SyncStatus::Failed
            } else {
                SyncStatus::Succeeded
            },
            started_at: started.timestamp(),
            finished_at: started.plus(20.seconds()).timestamp(),
            messages_found: if failed { 0 } else { days_ago % 3 + 1 },
            transactions_created: if failed { 0 } else { days_ago % 3 },
            error: failed.then_some("Gmail returned 503 Service Unavailable."),
        })
        .await?;
    }

    let resync = now.minus(3.hours());
    create!(SyncRun {
        integration: &integration,
        kind: SyncKind::Resync,
        status: SyncStatus::Succeeded,
        started_at: resync.timestamp(),
        finished_at: resync.plus(1.minutes()).timestamp(),
        messages_found: 3,
    })
    .await?;

    Ok(())
}
