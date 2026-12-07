use laravel::model::create;

use crate::actions::ingestion::{find_or_create_bank_account, link_manual_transaction};
use crate::actions::transactions::{AuditChange, RuleSubject, match_rule, record_transaction_audit};
use crate::banks::{Bank, ParsedTransaction};
use crate::models::{CategorySource, EmailMessage, EmailStatus, Transaction, TransactionSource, User};

/// Run it inside a database transaction.
pub async fn record_parsed_transaction(
    user: &User,
    bank: &dyn Bank,
    email: &EmailMessage,
    parsed: &ParsedTransaction,
) -> laravel::Result<(EmailStatus, Option<String>)> {
    let account = find_or_create_bank_account(user, bank, &parsed.account_mask).await?;
    if account.currency != "IDR" {
        return Ok((
            EmailStatus::NeedsReview,
            Some(format!(
                "Account {} is in {}, but the email is in IDR.",
                account.name, account.currency
            )),
        ));
    }

    let existing = Transaction::query()
        .filter(Transaction::financial_account_id.eq(account.id))
        .filter(Transaction::bank_reference.eq(&parsed.reference))
        .first()
        .await?;
    if let Some(existing) = existing {
        // A second job for the same email (queued again by a sync) must not relabel it a duplicate.
        if existing.email_message_id == Some(email.id) {
            return Ok((EmailStatus::Processed, None));
        }
        // The original is never overwritten: a changed amount or date is a person's call.
        let same = existing.amount == parsed.amount
            && existing.fee == parsed.fee
            && existing.occurred_at == parsed.occurred_at;
        return Ok(if same {
            (EmailStatus::Duplicate, None)
        } else {
            (
                EmailStatus::NeedsReview,
                Some(format!(
                    "Reference {} is already recorded with a different amount or date.",
                    parsed.reference
                )),
            )
        });
    }

    if link_manual_transaction(user, email, parsed, &account).await? {
        return Ok((EmailStatus::Duplicate, None));
    }

    let subject = RuleSubject {
        kind: parsed.kind,
        counterparty: parsed.counterparty.as_deref(),
        description: &parsed.description,
        sender: Some(&email.sender),
    };
    let outcome = match_rule(user.id, &subject).await?;
    let category_id = outcome.map(|outcome| outcome.category_id);

    let transaction = create!(Transaction {
        user: user,
        financial_account: &account,
        email_message_id: email.id,
        category_id: category_id,
        category_source: category_id.map(|_| CategorySource::Rule),
        kind: outcome.and_then(|outcome| outcome.set_type).unwrap_or(parsed.kind),
        amount: parsed.amount.clone(),
        fee: parsed.fee.clone(),
        currency: &account.currency,
        description: &parsed.description,
        counterparty: parsed.counterparty.clone(),
        occurred_at: parsed.occurred_at,
        bank_reference: &parsed.reference,
        source: TransactionSource::Email,
    })
    .await?;
    record_transaction_audit(user, AuditChange::Created(&transaction)).await?;

    Ok((EmailStatus::Processed, None))
}
