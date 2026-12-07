use laravel::db;

use crate::actions::transaction_rules::create_transaction_rule;
use crate::actions::transactions::apply_rules_to_transactions;
use crate::http::handlers::transaction_rules::RuleInput;
use crate::models::User;

/// Returns how many existing transactions changed category or type.
pub async fn create_rule_and_apply(user: &User, input: RuleInput) -> laravel::Result<usize> {
    db::transaction(async |_| {
        create_transaction_rule(user, input).await?;
        apply_rules_to_transactions(user).await
    })
    .await
}
