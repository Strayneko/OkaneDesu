use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;

use crate::actions;
use crate::models::{Category, ConditionGroup, TransactionRule, TransactionRulePolicy, TransactionType, User};

#[laravel::input]
pub struct RuleInput {
    #[validate(required)]
    pub category_id: u64,
    #[validate(required, min_value(0), max_value(10000))]
    pub priority: i32,
    #[validate(required, min_items(1), max_items(10), label = "condition groups")]
    pub condition_groups: Vec<ConditionGroup>,
    pub transaction_type: Option<TransactionType>,
    pub set_type: Option<TransactionType>,
    #[serde(default)]
    pub active: bool,
}

impl ValidatesRequest for RuleInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user: User = request.user().await?.or_abort(401)?;

        Ok(rules.field(
            "category_id",
            [Rule::exists(Category::id).filter(Category::user_id.eq(user.id))],
        ))
    }
}

#[derive(Serialize)]
pub struct Suggestions {
    counterparty: Vec<String>,
    description: Vec<String>,
    sender: Vec<String>,
}

const SUGGESTION_LIMIT: u64 = 300;

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Rules"));

    let rules = TransactionRule::query()
        .filter(TransactionRule::user_id.eq(user.id))
        .order_by(TransactionRule::priority)
        .order_by(TransactionRule::id)
        .get()
        .await?;
    let categories = Category::query()
        .filter(Category::user_id.eq(user.id))
        .order_by(Category::name)
        .get()
        .await?;

    let suggestions = Suggestions {
        counterparty: used_values(user.id, "t.counterparty").await?,
        description: used_values(user.id, "t.description").await?,
        sender: used_values(user.id, "e.sender").await?,
    };

    Ok(inertia::render(
        "transaction_rules/Index",
        props! { rules, categories, suggestions },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RuleInput>,
) -> laravel::Result<Redirect> {
    let changed = actions::transaction_rules::create_rule_and_apply(&user, input).await?;

    Ok(redirect!(index).with("status", applied_status("Rule added.", changed)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut rule: TransactionRule,
    Valid(input): Valid<RuleInput>,
) -> laravel::Result<Redirect> {
    user.authorize(TransactionRulePolicy::manage, &rule).await?;

    let changed = actions::transaction_rules::update_rule_and_apply(&user, &mut rule, input).await?;

    Ok(redirect!(index).with("status", applied_status("Rule saved.", changed)))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, rule: TransactionRule) -> laravel::Result<Redirect> {
    user.authorize(TransactionRulePolicy::manage, &rule).await?;

    actions::transaction_rules::delete_transaction_rule(rule).await?;

    Ok(redirect!(index))
}

fn applied_status(saved: &str, changed: usize) -> String {
    match changed {
        0 => format!("{saved} No existing transactions changed."),
        1 => format!("{saved} 1 existing transaction was updated."),
        _ => format!("{saved} {changed} existing transactions were updated."),
    }
}

async fn used_values(user_id: u64, column: &str) -> laravel::Result<Vec<String>> {
    db::table("transactions as t")
        .left_join("email_messages as e", col("e.id").eq(col("t.email_message_id")))
        .filter(col("t.user_id").eq(user_id) & col(column).is_not_null() & col(column).ne(""))
        .group_by([col(column)])
        .order_by(col("*").count().desc())
        .order_by(col(column))
        .limit(SUGGESTION_LIMIT)
        .pluck(column)
        .await
}
