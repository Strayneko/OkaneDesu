use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AccountKind {
    Bank,
    Cash,
    Ewallet,
}

#[model]
pub struct FinancialAccount {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub kind: AccountKind,
    pub bank: Option<String>,
    pub account_mask: Option<String>,
    #[default]
    pub currency: String,
    #[default]
    pub opening_balance: Decimal,
    pub confirmed_balance: Option<Decimal>,
    pub confirmed_balance_at: Option<Timestamp>,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct FinancialAccountPolicy;

#[policy]
impl FinancialAccountPolicy {
    pub fn manage(user: &User, account: &FinancialAccount) -> Access {
        owner_only(user, account.user_id)
    }
}

#[factory(FinancialAccount)]
pub struct FinancialAccountFactory;

impl FinancialAccountFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<FinancialAccount> {
        create!(FinancialAccount {
            user: User::factory(),
            name: fake.words(2),
            kind: AccountKind::Bank,
            bank: "bca",
            account_mask: format!("{:04}xxxx{:02}", fake.number(0..=9999), fake.number(0..=99)),
        })
    }
}

/// The shared ownership rule: other users' records answer 404, never revealing they exist.
pub(crate) fn owner_only(user: &User, owner_id: u64) -> Access {
    if user.id == owner_id {
        Access::allow()
    } else {
        Access::deny_as_not_found()
    }
}
