use crate::actions::ingestion::settle_email;
use crate::models::{EmailMessage, EmailStatus};

/// Called once every attempt has failed, so the email shows up in the review queue.
pub async fn fail_email_processing(mut email: EmailMessage, error: &laravel::Error) -> laravel::Result<()> {
    if email.status != EmailStatus::Pending {
        return Ok(());
    }

    settle_email(&mut email, EmailStatus::Failed, Some(error.to_string()), None).await
}
