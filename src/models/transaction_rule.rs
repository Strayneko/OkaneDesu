use laravel::auth::{Access, policy};
use laravel::db::{self, Json};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::financial_account::owner_only;
use crate::models::{Category, TransactionType, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RuleField {
    Counterparty,
    Description,
    Sender,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum RuleOperator {
    Contains,
    Equals,
    StartsWith,
}

#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize, db::Json)]
pub struct RuleCondition {
    #[validate(required, label = "field")]
    pub field: RuleField,
    #[validate(required, label = "match")]
    pub operator: RuleOperator,
    #[validate(required, max_length(255), label = "text")]
    pub value: String,
}

/// Every condition in a group must match (AND); a rule matches when any of its groups does (OR).
#[laravel::input]
#[derive(Clone, Debug, PartialEq, Serialize, db::Json)]
pub struct ConditionGroup {
    #[validate(required, min_items(1), max_items(10), label = "conditions")]
    pub conditions: Vec<RuleCondition>,
}

#[model]
pub struct TransactionRule {
    pub id: u64,
    pub user_id: u64,
    pub category_id: u64,
    #[default]
    pub priority: i32,
    pub condition_groups: Json<Vec<ConditionGroup>>,
    pub transaction_type: Option<TransactionType>,
    pub set_type: Option<TransactionType>,
    #[default]
    pub active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
}

pub struct TransactionRulePolicy;

#[policy]
impl TransactionRulePolicy {
    pub fn manage(user: &User, rule: &TransactionRule) -> Access {
        owner_only(user, rule.user_id)
    }
}

#[factory(TransactionRule)]
pub struct TransactionRuleFactory;

impl TransactionRuleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<TransactionRule> {
        create!(TransactionRule {
            user: User::factory(),
            category: Category::factory(),
            condition_groups: (Json(vec![ConditionGroup {
                conditions: vec![RuleCondition {
                    field: RuleField::Counterparty,
                    operator: RuleOperator::Contains,
                    value: fake.word(),
                }],
            }])),
        })
    }
}
