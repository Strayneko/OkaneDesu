use laravel::model::update;
use laravel::prelude::*;

use crate::actions::ingestion::ParsedTransaction;
use crate::actions::transactions::{AuditChange, record_transaction_audit};
use crate::models::{EmailMessage, FinancialAccount, Transaction, TransactionSource, User};

/// Attaches the email's reference to a matching hand-entered transaction, so the email doesn't count it twice.
/// Returns whether one was found.
pub async fn link_manual_transaction(
    user: &User,
    email: &EmailMessage,
    parsed: &ParsedTransaction,
    account: &FinancialAccount,
) -> laravel::Result<bool> {
    // Hand-entered times are rough, so a day either side counts as the same transaction.
    let window = (parsed.occurred_at - 24.hours(), parsed.occurred_at + 24.hours());
    let found = Transaction::query()
        .filter(Transaction::financial_account_id.eq(account.id))
        .filter(Transaction::source.eq(TransactionSource::Manual))
        .filter(Transaction::bank_reference.is_null())
        .filter(Transaction::kind.eq(parsed.kind))
        .filter(Transaction::amount.eq(parsed.amount.clone()))
        .filter(Transaction::occurred_at.between(window.0, window.1))
        .order_by(Transaction::occurred_at)
        .first()
        .await?;
    let Some(mut transaction) = found else {
        return Ok(false);
    };

    let before = transaction.clone();
    update!(transaction {
        bank_reference: &parsed.reference,
        email_message_id: email.id,
    })
    .await?;
    record_transaction_audit(
        user,
        AuditChange::Updated {
            before: &before,
            after: &transaction,
        },
    )
    .await?;

    Ok(true)
}
