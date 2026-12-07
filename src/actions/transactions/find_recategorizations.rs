use std::collections::HashMap;

use crate::actions::transactions::{RuleOutcome, RuleSubject, RuleToMatch, pick_matching_rule};
use crate::models::{CategorySource, EmailMessage, Transaction, User};

/// The transactions `rules` would move to another category or type, each with what the rule does. Hand-picked
/// categories are left alone, and so is a transaction no rule matches.
pub async fn find_recategorizations(
    user: &User,
    rules: &[RuleToMatch<'_>],
) -> laravel::Result<Vec<(Transaction, RuleOutcome)>> {
    if rules.is_empty() {
        return Ok(Vec::new());
    }

    let transactions = Transaction::query()
        .filter(Transaction::user_id.eq(user.id))
        .filter(Transaction::category_source.is_distinct_from(Some(CategorySource::Manual)))
        .get()
        .await?;
    let senders = senders_of(&transactions).await?;

    Ok(transactions
        .into_iter()
        .filter_map(|transaction| {
            let subject = RuleSubject {
                kind: transaction.kind,
                counterparty: transaction.counterparty.as_deref(),
                description: &transaction.description,
                sender: transaction
                    .email_message_id
                    .and_then(|id| senders.get(&id))
                    .map(String::as_str),
            };
            let outcome = pick_matching_rule(rules, &subject)?;
            let unchanged = transaction.category_id == Some(outcome.category_id)
                && transaction.category_source == Some(CategorySource::Rule)
                && outcome.set_type.is_none_or(|kind| kind == transaction.kind);
            (!unchanged).then_some((transaction, outcome))
        })
        .collect())
}

async fn senders_of(transactions: &[Transaction]) -> laravel::Result<HashMap<u64, String>> {
    let ids: Vec<u64> = transactions
        .iter()
        .filter_map(|transaction| transaction.email_message_id)
        .collect();
    let emails = EmailMessage::query().filter(EmailMessage::id.is_in(&ids)).get().await?;

    Ok(emails.into_iter().map(|email| (email.id, email.sender)).collect())
}
