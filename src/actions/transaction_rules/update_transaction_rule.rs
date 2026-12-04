use laravel::model::update;

use crate::http::handlers::transaction_rules::RuleInput;
use crate::models::TransactionRule;

pub async fn update_transaction_rule(rule: &mut TransactionRule, input: RuleInput) -> laravel::Result<()> {
    update!(rule { ..input }).await
}
