use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions;
use crate::http::handlers::transaction_rules::RuleInput;
use crate::models::{TransactionRule, TransactionRulePolicy, User};

#[laravel::query]
pub struct PreviewQuery {
    /// The rule being edited; leave it out for a new rule.
    rule: Option<u64>,
}

/// How many existing transactions saving the rule would recategorize, without saving anything.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<PreviewQuery>,
    Valid(input): Valid<RuleInput>,
) -> laravel::Result<Json<Value>> {
    let editing = match query.rule {
        Some(id) => {
            let rule = TransactionRule::find(id).await?.or_abort(404)?;
            user.authorize(TransactionRulePolicy::manage, &rule).await?;
            Some(rule)
        }
        None => None,
    };

    let count = actions::transaction_rules::preview_rule_changes(&user, editing.as_ref(), &input).await?;

    Ok(Json(json!({ "count": count })))
}
