use laravel::db;
use laravel::model::update;

use crate::actions::exchange_rates::ensure_exchange_rate;
use crate::actions::ingestion::settle_email;
use crate::actions::transactions::{create_transaction, resolve_transfer_account};
use crate::http::handlers::transactions::TransactionInput;
use crate::models::{EmailMessage, EmailStatus, FinancialAccount, User};

/// Emails no longer waiting for review are left alone, so a second submit records nothing.
pub async fn record_email_by_hand(
    user: &User,
    mut email: EmailMessage,
    input: TransactionInput,
) -> laravel::Result<()> {
    if !matches!(email.status, EmailStatus::NeedsReview | EmailStatus::Failed) {
        return Ok(());
    }

    // Fetched before the database transaction, so a slow rates API can't hold it open.
    let account = FinancialAccount::find_or_fail(input.financial_account_id).await?;
    if let Some(to) = resolve_transfer_account(&input, &account).await? {
        ensure_exchange_rate(user, &account.currency, &to.currency, input.occurred_at.date()).await?;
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
