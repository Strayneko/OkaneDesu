use laravel::auth::{Access, policy};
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

#[model]
pub struct TransactionRule {
    pub id: u64,
    pub user_id: u64,
    pub category_id: u64,
    #[default]
    pub priority: i32,
    pub field: RuleField,
    pub operator: RuleOperator,
    pub value: String,
    pub transaction_type: Option<TransactionType>,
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
            field: RuleField::Counterparty,
            operator: RuleOperator::Contains,
            value: fake.word(),
        })
    }
}
