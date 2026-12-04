mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(actions::integrations::queue_gmail_syncs)
        .name("queue-gmail-syncs")
        // The scheduler runs in UTC; 17:00 UTC is 00:00 WIB.
        .daily_at("17:00")
        .without_overlapping();
    schedule
        .call(actions::ingestion::purge_expired_email_bodies)
        .name("purge-expired-email-bodies")
        .daily();
    schedule
        .call(actions::ingestion::prune_old_sync_runs)
        .name("prune-old-sync-runs")
        .daily();
}
