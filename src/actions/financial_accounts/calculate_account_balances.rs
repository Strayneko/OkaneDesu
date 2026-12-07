use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{FinancialAccount, TransactionStatus, TransactionType, User};

#[derive(Serialize)]
pub struct AccountBalance {
    pub id: u64,
    pub name: String,
    pub currency: String,
    pub calculated: Decimal,
    pub confirmed: Option<Decimal>,
    pub confirmed_at: Option<Timestamp>,
}

/// Calculated balance = opening balance + every transaction's net amount, skipping reversed ones.
pub async fn calculate_account_balances(user: &User) -> laravel::Result<Vec<AccountBalance>> {
    let accounts = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .filter(FinancialAccount::archived_at.is_null())
        .order_by(FinancialAccount::name)
        .get()
        .await?;
    let mut nets: HashMap<u64, Decimal> = counted(user)
        .select((
            "financial_account_id",
            db::raw!("sum(case when type = 'income' then amount - fee else -(amount + fee) end)").alias("net"),
        ))
        .group_by(["financial_account_id"])
        .get::<(u64, Decimal)>()
        .await?
        .into_iter()
        .collect();
    let received = counted(user)
        .filter(col("type").eq(TransactionType::Transfer) & col("transfer_account_id").is_not_null())
        .select((
            "transfer_account_id",
            db::raw!("sum(coalesce(transfer_amount, amount))").alias("received"),
        ))
        .group_by(["transfer_account_id"])
        .get::<(u64, Decimal)>()
        .await?;
    for (account_id, amount) in received {
        *nets.entry(account_id).or_default() += amount;
    }

    Ok(accounts
        .into_iter()
        .map(|account| AccountBalance {
            calculated: account.opening_balance + nets.get(&account.id).cloned().unwrap_or_default(),
            id: account.id,
            name: account.name,
            currency: account.currency,
            confirmed: account.confirmed_balance,
            confirmed_at: account.confirmed_balance_at,
        })
        .collect())
}

fn counted(user: &User) -> db::Builder {
    db::table("transactions")
        .filter(col("user_id").eq(user.id))
        .filter(col("status").ne(TransactionStatus::Reversed))
}
