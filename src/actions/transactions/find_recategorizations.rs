use std::collections::HashMap;

use crate::actions::transactions::{RuleSubject, RuleToMatch, pick_rule_category};
use crate::models::{CategorySource, EmailMessage, Transaction, User};

/// The transactions `rules` would move to another category, each with that category. Hand-picked categories are
/// left alone, and so is a transaction no rule matches.
pub async fn find_recategorizations(
    user: &User,
    rules: &[RuleToMatch<'_>],
) -> laravel::Result<Vec<(Transaction, u64)>> {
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
            let category_id = pick_rule_category(rules, &subject)?;
            let unchanged = transaction.category_id == Some(category_id)
                && transaction.category_source == Some(CategorySource::Rule);
            (!unchanged).then_some((transaction, category_id))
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
