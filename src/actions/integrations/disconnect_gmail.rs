use laravel::db;

use crate::actions::auth::ensure_not_demo_account;
use crate::actions::transactions::delete_transaction;
use crate::gmail;
use crate::models::{EmailMessage, Integration, Transaction, User};

/// Revoking at Google is best effort: the user may already have removed access there.
pub async fn disconnect_gmail(user: &User, integration: Integration, delete_transactions: bool) -> laravel::Result<()> {
    ensure_not_demo_account(user)?;

    let token = integration
        .token
        .refresh
        .as_deref()
        .unwrap_or(&integration.token.access);
    if let Err(error) = gmail::revoke_token(token).await {
        tracing::warn!(integration = integration.id, %error, "revoking the Gmail token failed");
    }

    db::transaction(async |_| {
        if delete_transactions {
            let email_ids: Vec<u64> = EmailMessage::query()
                .filter(EmailMessage::integration_id.eq(integration.id))
                .pluck(EmailMessage::id)
                .await?;
            let transactions = Transaction::query()
                .filter(Transaction::user_id.eq(user.id))
                .filter(Transaction::email_message_id.is_in(&email_ids))
                .get()
                .await?;
            for transaction in transactions {
                delete_transaction(user, transaction).await?;
            }
        }

        integration.delete().await
    })
    .await
}
