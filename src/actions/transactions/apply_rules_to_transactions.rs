use laravel::model::update;

use crate::actions::transaction_rules::load_active_rules;
use crate::actions::transactions::{AuditChange, RuleToMatch, find_recategorizations, record_transaction_audit};
use crate::models::{CategorySource, TransactionType, User};

/// Re-runs the active rules over the user's transactions; see `find_recategorizations` for which ones change.
/// Returns how many changed. Run it inside a database transaction.
pub async fn apply_rules_to_transactions(user: &User) -> laravel::Result<usize> {
    let rules = load_active_rules(user.id).await?;
    let rules: Vec<RuleToMatch> = rules.iter().map(RuleToMatch::from).collect();
    let changes = find_recategorizations(user, &rules).await?;

    for (mut transaction, outcome) in changes.iter().cloned() {
        let before = transaction.clone();
        let kind = outcome.set_type.unwrap_or(transaction.kind);
        // Only a transfer has a destination; leaving it on another type would still list it under that account.
        let (transfer_account_id, transfer_amount) = match kind {
            TransactionType::Transfer => (transaction.transfer_account_id, transaction.transfer_amount.clone()),
            _ => (None, None),
        };
        update!(transaction {
            category_id: outcome.category_id,
            category_source: CategorySource::Rule,
            kind: kind,
            transfer_account_id: transfer_account_id,
            transfer_amount: transfer_amount,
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
    }

    Ok(changes.len())
}
