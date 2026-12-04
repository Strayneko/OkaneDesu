use laravel::model::update;

use crate::jobs::ProcessEmail;
use crate::models::{EmailMessage, EmailStatus};

/// Sends an email that was not recorded back through the parser. Recorded ones are left alone.
pub async fn reprocess_email(mut email: EmailMessage) -> laravel::Result<()> {
    if !matches!(
        email.status,
        EmailStatus::NeedsReview | EmailStatus::Failed | EmailStatus::Ignored
    ) {
        return Ok(());
    }

    update!(email {
        status: EmailStatus::Pending,
        error: None::<String>,
    })
    .await?;

    ProcessEmail {
        email_message_id: email.id,
    }
    .dispatch()
    .await?;

    Ok(())
}
