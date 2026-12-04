use crate::actions::ingestion::reprocess_email;
use crate::models::{EmailMessage, EmailStatus, Integration, User};

/// Sends the user's emails waiting for review back to the parser: the chosen ones, or all of them for `None`.
pub async fn reprocess_review_emails(user: &User, ids: Option<&[u64]>) -> laravel::Result<usize> {
    if ids.is_some_and(<[u64]>::is_empty) {
        return Ok(0);
    }
    let integration_ids: Vec<u64> = Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .get()
        .await?
        .iter()
        .map(|integration| integration.id)
        .collect();

    let emails = EmailMessage::query()
        .filter(EmailMessage::integration_id.is_in(&integration_ids))
        .filter(EmailMessage::status.is_in([EmailStatus::NeedsReview, EmailStatus::Failed]))
        .filter(ids.map(|ids| EmailMessage::id.is_in(ids)))
        .get()
        .await?;

    let count = emails.len();
    for email in emails {
        reprocess_email(email).await?;
    }
    Ok(count)
}
