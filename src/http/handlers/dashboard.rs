use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::Serialize;

use crate::actions::transactions::TIMEZONE;
use crate::models::{
    Category, EmailMessage, EmailStatus, FinancialAccount, Integration, Transaction, TransactionStatus, User,
};

#[derive(Serialize)]
struct AccountBalance {
    id: u64,
    name: String,
    currency: String,
    calculated: Decimal,
    confirmed: Option<Decimal>,
    confirmed_at: Option<Timestamp>,
}

#[derive(db::FromRow, Serialize)]
struct MonthTotals {
    currency: String,
    income: Decimal,
    expense: Decimal,
}

#[derive(db::FromRow, Serialize)]
struct CategorySpend {
    category_id: Option<u64>,
    currency: String,
    total: Decimal,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Dashboard"));

    let month_start = laravel::now().in_tz(TIMEZONE)?.first_of_month()?.start_of_day()?;
    let (from, until) = (month_start.timestamp(), month_start.plus(1.month()).timestamp());

    let balances = balances(&user).await?;
    let month = counted(&user)
        .filter(col("occurred_at").ge(from) & col("occurred_at").lt(until))
        .select((
            "currency",
            db::raw!("coalesce(sum(case when type = 'income' then amount - fee else 0 end), 0)").alias("income"),
            db::raw!("coalesce(sum(case when type = 'expense' then amount + fee else 0 end), 0)").alias("expense"),
        ))
        .group_by(["currency"])
        .order_by("currency")
        .get::<MonthTotals>()
        .await?;
    let spending = counted(&user)
        .filter(col("occurred_at").ge(from) & col("occurred_at").lt(until))
        .filter(col("type").eq("expense"))
        .select(("category_id", "currency", db::raw!("sum(amount + fee)").alias("total")))
        .group_by(["category_id", "currency"])
        .order_by(db::raw!("sum(amount + fee)").desc())
        .get::<CategorySpend>()
        .await?;

    let recent = Transaction::query()
        .filter(Transaction::user_id.eq(user.id))
        .order_by(Transaction::occurred_at.desc())
        .order_by(Transaction::id.desc())
        .limit(10)
        .get()
        .await?;
    let categories = Category::query()
        .filter(Category::user_id.eq(user.id))
        .order_by(Category::name)
        .get()
        .await?;

    let integrations = Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .order_by(Integration::created_at)
        .get()
        .await?;
    let integration_ids: Vec<u64> = integrations.iter().map(|integration| integration.id).collect();
    let review_count = EmailMessage::query()
        .filter(EmailMessage::integration_id.is_in(&integration_ids))
        .filter(EmailMessage::status.is_in([EmailStatus::NeedsReview, EmailStatus::Failed]))
        .count()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! { month_start => month_start.date(), balances, month, spending, recent, categories, integrations, review_count },
    ))
}

/// Calculated balance = opening balance + every transaction's net amount, skipping reversed ones (phase-0 §4)...
async fn balances(user: &User) -> laravel::Result<Vec<AccountBalance>> {
    let accounts = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .filter(FinancialAccount::archived_at.is_null())
        .order_by(FinancialAccount::name)
        .get()
        .await?;
    let nets: HashMap<u64, Decimal> = counted(user)
        .select((
            "financial_account_id",
            // A transfer has no destination account yet, so it only leaves its own account...
            db::raw!("sum(case when type = 'income' then amount - fee else -(amount + fee) end)").alias("net"),
        ))
        .group_by(["financial_account_id"])
        .get::<(u64, Decimal)>()
        .await?
        .into_iter()
        .collect();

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

/// The user's transactions that count towards totals: reversed ones are cancelled out.
fn counted(user: &User) -> db::Builder {
    db::table("transactions")
        .filter(col("user_id").eq(user.id))
        .filter(col("status").ne(TransactionStatus::Reversed))
}
