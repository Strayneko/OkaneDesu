use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest};

use crate::actions;
use crate::models::{Category, RuleField, RuleOperator, TransactionRule, TransactionRulePolicy, TransactionType, User};

#[laravel::input(fills = TransactionRule)]
pub struct RuleInput {
    #[validate(required)]
    pub category_id: u64,
    #[validate(required, min_value(0), max_value(10000))]
    pub priority: i32,
    #[validate(required)]
    pub field: RuleField,
    #[validate(required)]
    pub operator: RuleOperator,
    #[validate(required, max_length(255))]
    pub value: String,
    pub transaction_type: Option<TransactionType>,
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

    Ok(inertia::render("transaction_rules/Index", props! { rules, categories }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<RuleInput>,
) -> laravel::Result<Redirect> {
    actions::transaction_rules::create_transaction_rule(&user, input).await?;

    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut rule: TransactionRule,
    Valid(input): Valid<RuleInput>,
) -> laravel::Result<Redirect> {
    user.authorize(TransactionRulePolicy::manage, &rule).await?;

    actions::transaction_rules::update_transaction_rule(&mut rule, input).await?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, rule: TransactionRule) -> laravel::Result<Redirect> {
    user.authorize(TransactionRulePolicy::manage, &rule).await?;

    actions::transaction_rules::delete_transaction_rule(rule).await?;

    Ok(redirect!(index))
}
