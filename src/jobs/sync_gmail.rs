use laravel::queue::{Queueable, job};

use crate::actions;
use crate::models::{Integration, SyncKind};

#[derive(Queueable)]
pub struct SyncGmail {
    pub integration_id: u64,
    pub kind: SyncKind,
    #[serde(default)]
    pub scheduled: bool,
}

#[job(tries = 5, backoff = [30.seconds(), 2.minutes(), 8.minutes(), 30.minutes()], timeout = 10.minutes())]
impl SyncGmail {
    async fn handle(self) -> laravel::Result<()> {
        // A disconnected integration leaves nothing to sync.
        let Some(integration) = Integration::find(self.integration_id).await? else {
            return Ok(());
        };

        actions::integrations::sync_gmail(integration, self.kind, self.scheduled).await
    }
}
