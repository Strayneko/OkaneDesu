use laravel::model::update;
use laravel::time::Timestamp;

use crate::models::{EmailMessage, EmailStatus};

/// Takes an email off the review queue without recording it, and drops its stored body.
pub async fn dismiss_email(mut email: EmailMessage) -> laravel::Result<()> {
    if !matches!(email.status, EmailStatus::NeedsReview | EmailStatus::Failed) {
        return Ok(());
    }

    update!(email {
        status: EmailStatus::Ignored,
        body: None::<String>,
        body_purge_at: None::<Timestamp>,
    })
    .await
}
