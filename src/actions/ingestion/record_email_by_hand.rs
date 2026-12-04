use laravel::db;
use laravel::model::update;

use crate::actions::ingestion::settle_email;
use crate::actions::transactions::create_transaction;
use crate::http::handlers::transactions::TransactionInput;
use crate::models::{EmailMessage, EmailStatus, User};

/// Emails no longer waiting for review are left alone, so a second submit records nothing.
pub async fn record_email_by_hand(
    user: &User,
    mut email: EmailMessage,
    input: TransactionInput,
) -> laravel::Result<()> {
    if !matches!(email.status, EmailStatus::NeedsReview | EmailStatus::Failed) {
        return Ok(());
    }

    db::transaction(async |_| {
        let mut transaction = create_transaction(user, input).await?;
        update!(transaction {
            email_message_id: email.id
        })
        .await?;
        settle_email(&mut email, EmailStatus::Processed, None, None).await
    })
    .await
}
