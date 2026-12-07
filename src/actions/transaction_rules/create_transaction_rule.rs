use laravel::db::Json;
use laravel::model::create;

use crate::http::handlers::transaction_rules::RuleInput;
use crate::models::{TransactionRule, User};

pub async fn create_transaction_rule(user: &User, input: RuleInput) -> laravel::Result<TransactionRule> {
    create!(TransactionRule {
        user: user,
        category_id: input.category_id,
        priority: input.priority,
        condition_groups: (Json(input.condition_groups)),
        transaction_type: input.transaction_type,
        set_type: input.set_type,
        active: input.active,
    })
    .await
}
