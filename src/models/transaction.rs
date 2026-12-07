use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::models::financial_account::owner_only;
use crate::models::{FinancialAccount, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TransactionType {
    Income,
    Expense,
    Transfer,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TransactionSource {
    Email,
    Manual,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TransactionStatus {
    Confirmed,
    Pending,
    Reversed,
    Refunded,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CategorySource {
    Rule,
    Manual,
}

#[model]
pub struct Transaction {
    pub id: Uuid,
    pub user_id: u64,
    pub financial_account_id: u64,
    pub transfer_account_id: Option<u64>,
    pub transfer_amount: Option<Decimal>,
    pub email_message_id: Option<u64>,
    pub category_id: Option<u64>,
    pub category_source: Option<CategorySource>,
    pub merchant_id: Option<u64>,
    #[column("type")]
    pub kind: TransactionType,
    pub amount: Decimal,
    #[default]
    pub fee: Decimal,
    #[default]
    pub currency: String,
    pub description: String,
    pub counterparty: Option<String>,
    pub occurred_at: Timestamp,
    pub bank_reference: Option<String>,
    pub source: TransactionSource,
    #[default]
    pub status: TransactionStatus,
    pub related_transaction_id: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub financial_account: BelongsTo<FinancialAccount>,
}

pub struct TransactionPolicy;

#[policy]
impl TransactionPolicy {
    pub fn manage(user: &User, transaction: &Transaction) -> Access {
        owner_only(user, transaction.user_id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum AuditAction {
    Created,
    Updated,
    Deleted,
}

#[model]
pub struct TransactionAudit {
    pub id: u64,
    pub transaction_id: Uuid,
    pub user_id: u64,
    pub action: AuditAction,
    pub changes: serde_json::Value,
    #[default]
    pub created_at: Timestamp,
}

#[factory(Transaction)]
pub struct TransactionFactory;

impl TransactionFactory {
    // Callers pass the same user to both `user` and `financial_account`; the defaults belong to different users.
    fn definition(fake: &mut Faker) -> impl IntoCreate<Transaction> {
        create!(Transaction {
            user: User::factory(),
            financial_account: FinancialAccount::factory(),
            kind: TransactionType::Expense,
            amount: fake.decimal(1000..=500_000, 2),
            description: fake.sentence(),
            occurred_at: fake.past(30.days()),
            source: TransactionSource::Manual,
        })
    }
}
