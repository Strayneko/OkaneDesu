mod inspire;

use laravel::schedule::{self, Schedule};

use crate::actions;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(actions::integrations::queue_gmail_syncs)
        .name("queue-gmail-syncs")
        .every_fifteen_minutes()
        .without_overlapping();
}
