use laravel::prelude::*;

use crate::models::SyncRun;

pub async fn prune_old_sync_runs() -> laravel::Result<()> {
    let cutoff = laravel::now().minus(30.days()).timestamp();
    SyncRun::query().filter(SyncRun::started_at.lt(cutoff)).delete().await?;

    Ok(())
}
