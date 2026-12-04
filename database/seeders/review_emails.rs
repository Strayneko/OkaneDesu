use laravel::db::{self, seeder, values};
use laravel::prelude::*;

use crate::models::Integration;

const COUNT: usize = 14;

/// Their Gmail ids start with `dummy-`, so they're easy to find and delete, and Open in Gmail won't find them.
/// Running it again adds nothing new.
#[seeder(without_events)]
pub async fn review_emails() -> laravel::Result<()> {
    let integrations = Integration::query().get().await?;
    if integrations.is_empty() {
        return Err(laravel::Error::msg(
            "Connect a Gmail account first; review emails belong to an inbox.",
        ));
    }

    let samples = [
        (
            "needs_review",
            "Internet Transaction Journal",
            "Reference 2611DUMMY001 is already recorded with a different amount or date.",
            2,
        ),
        (
            "needs_review",
            "Internet Transaction Journal",
            "Gmail did not confirm a valid DKIM signature from the sender's domain.",
            26,
        ),
        (
            "needs_review",
            "Transfer Notification",
            "The email has no readable body.",
            50,
        ),
        (
            "failed",
            "QRIS Payment Notification",
            "Gmail returned 503 Service Unavailable while fetching the message.",
            74,
        ),
    ];

    let now = laravel::now();
    let mut rows = Vec::new();
    for integration in &integrations {
        // More than one page of the review queue, so Load more shows up.
        for index in 0..COUNT {
            let (status, subject, error, hours_ago) = samples[index % samples.len()];
            let hours_ago = hours_ago + (index / samples.len()) as i64 * 96;
            rows.push(values! {
                integration_id: integration.id,
                gmail_message_id: format!("dummy-review-{}", index + 1),
                sender: "bca@bca.co.id",
                bank: "bca",
                subject: subject,
                received_at: now.minus(hours_ago.hours()).timestamp(),
                status: status,
                error: error,
                created_at: now.timestamp(),
                updated_at: now.timestamp(),
            });
        }
    }

    // The unique (integration_id, gmail_message_id) index skips rows seeded before.
    db::table("email_messages").insert_or_ignore(rows).await?;
    Ok(())
}
