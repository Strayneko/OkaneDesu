use laravel::db::Json;
use laravel::model::update;

use crate::http::handlers::transaction_rules::RuleInput;
use crate::models::TransactionRule;

pub async fn update_transaction_rule(rule: &mut TransactionRule, input: RuleInput) -> laravel::Result<()> {
    update!(rule {
        category_id: input.category_id,
        priority: input.priority,
        condition_groups: Json(input.condition_groups),
        transaction_type: input.transaction_type,
        set_type: input.set_type,
        active: input.active,
    })
    .await
}
