use laravel::model::create;

use crate::http::handlers::transaction_rules::RuleInput;
use crate::models::{TransactionRule, User};

pub async fn create_transaction_rule(user: &User, input: RuleInput) -> laravel::Result<TransactionRule> {
    create!(TransactionRule { user: user, ..input }).await
}
