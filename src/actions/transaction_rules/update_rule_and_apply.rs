use laravel::db;

use crate::actions::transaction_rules::update_transaction_rule;
use crate::actions::transactions::apply_rules_to_transactions;
use crate::http::handlers::transaction_rules::RuleInput;
use crate::models::{TransactionRule, User};

/// Returns how many existing transactions changed category or type.
pub async fn update_rule_and_apply(
    user: &User,
    rule: &mut TransactionRule,
    input: RuleInput,
) -> laravel::Result<usize> {
    db::transaction(async |_| {
        update_transaction_rule(rule, input).await?;
        apply_rules_to_transactions(user).await
    })
    .await
}
