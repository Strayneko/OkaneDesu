use crate::jobs::ProcessEmail;
use crate::models::{EmailMessage, EmailStatus};

/// Queues every pending email of the integration, including ones an earlier sync stored but never processed.
pub async fn queue_pending_emails(integration_id: u64) -> laravel::Result<()> {
    let ids: Vec<u64> = EmailMessage::query()
        .filter(EmailMessage::integration_id.eq(integration_id))
        .filter(EmailMessage::status.eq(EmailStatus::Pending))
        .pluck(EmailMessage::id)
        .await?;

    for email_message_id in ids {
        ProcessEmail { email_message_id }.dispatch().await?;
    }

    Ok(())
}
