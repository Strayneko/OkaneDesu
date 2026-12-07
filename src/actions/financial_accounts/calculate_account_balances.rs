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
    /// How far the bank app's balance is above (positive) or below the calculated balance at the time it was entered.
    pub confirmed_difference: Option<Decimal>,
}

/// Calculated balance = opening balance + every transaction's net amount, skipping reversed ones.
pub async fn calculate_account_balances(user: &User) -> laravel::Result<Vec<AccountBalance>> {
    let accounts = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .filter(FinancialAccount::archived_at.is_null())
        .order_by(FinancialAccount::name)
        .get()
        .await?;
    let nets = net_changes(user, false).await?;
    let since_confirmed = net_changes(user, true).await?;

    Ok(accounts
        .into_iter()
        .map(|account| {
            let calculated = account.opening_balance + nets.get(&account.id).cloned().unwrap_or_default();
            // Transactions after the bank app balance was entered aren't in it, so compare without them.
            let then = calculated.clone() - since_confirmed.get(&account.id).cloned().unwrap_or_default();
            AccountBalance {
                confirmed_difference: account.confirmed_balance.clone().map(|confirmed| confirmed - then),
                calculated,
                id: account.id,
                name: account.name,
                currency: account.currency,
                confirmed: account.confirmed_balance,
                confirmed_at: account.confirmed_balance_at,
            }
        })
        .collect())
}

/// Each account's net change from its transactions: all of them, or only those after its bank app balance was entered.
async fn net_changes(user: &User, after_confirmed: bool) -> laravel::Result<HashMap<u64, Decimal>> {
    let mut nets: HashMap<u64, Decimal> = counted(user, "t.financial_account_id", after_confirmed)
        .select((
            "t.financial_account_id",
            db::raw!("sum(case when t.type = 'income' then t.amount - t.fee else -(t.amount + t.fee) end)")
                .alias("net"),
        ))
        .group_by(["t.financial_account_id"])
        .get::<(u64, Decimal)>()
        .await?
        .into_iter()
        .collect();
    let received = counted(user, "t.transfer_account_id", after_confirmed)
        .filter(col("t.type").eq(TransactionType::Transfer) & col("t.transfer_account_id").is_not_null())
        .select((
            "t.transfer_account_id",
            db::raw!("sum(coalesce(t.transfer_amount, t.amount))").alias("received"),
        ))
        .group_by(["t.transfer_account_id"])
        .get::<(u64, Decimal)>()
        .await?;
    for (account_id, amount) in received {
        *nets.entry(account_id).or_default() += amount;
    }

    Ok(nets)
}

fn counted(user: &User, account_column: &str, after_confirmed: bool) -> db::Builder {
    let query = db::table("transactions as t")
        .filter(col("t.user_id").eq(user.id))
        .filter(col("t.status").ne(TransactionStatus::Reversed));
    if !after_confirmed {
        return query;
    }
    query
        .join("financial_accounts as a", col("a.id").eq(col(account_column)))
        .filter(col("t.occurred_at").gt(col("a.confirmed_balance_at")))
}
