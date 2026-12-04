use laravel::model::update;

use crate::actions::transaction_rules::load_active_rules;
use crate::actions::transactions::{AuditChange, RuleToMatch, find_recategorizations, record_transaction_audit};
use crate::models::{CategorySource, User};

/// Re-runs the active rules over the user's transactions; see `find_recategorizations` for which ones change.
/// Returns how many changed. Run it inside a database transaction.
pub async fn apply_rules_to_transactions(user: &User) -> laravel::Result<usize> {
    let rules = load_active_rules(user.id).await?;
    let rules: Vec<RuleToMatch> = rules.iter().map(RuleToMatch::from).collect();
    let changes = find_recategorizations(user, &rules).await?;

    for (mut transaction, category_id) in changes.iter().cloned() {
        let before = transaction.clone();
        update!(transaction {
            category_id: category_id,
            category_source: CategorySource::Rule,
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
