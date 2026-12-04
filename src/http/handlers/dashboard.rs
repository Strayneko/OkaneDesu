use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::transactions::{
    PeriodKind, TIMEZONE, list_report_periods, resolve_custom_period, resolve_report_period, sum_expenses_by_day,
};
use crate::models::{Category, FinancialAccount, Integration, Transaction, TransactionStatus, TransactionType, User};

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
struct PeriodTotals {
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

/// Any day inside the week or month to show, or the inclusive `from`–`to` days of a custom range;
/// the current month when empty.
#[laravel::query]
#[derive(Serialize)]
pub struct DashboardQuery {
    period: Option<PeriodKind>,
    date: Option<Date>,
    from: Option<Date>,
    to: Option<Date>,
}

#[laravel::auth::page(home)]
pub async fn show(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<DashboardQuery>,
) -> laravel::Result<Page> {
    head::merge(Head::new().title("Overview"));

    let period = match query.period {
        Some(PeriodKind::Custom) => resolve_custom_period(query.from, query.to)?,
        kind => resolve_report_period(kind, query.date)?,
    };
    let periods = list_report_periods(&user, period.kind).await?;
    let (from, until) = (period.from, period.until);

    let balances = balances(&user).await?;
    let daily = sum_expenses_by_day(&user, &period).await?;
    let totals = counted(&user)
        .filter(col("occurred_at").ge(from) & col("occurred_at").lt(until))
        .select((
            "currency",
            db::raw!("coalesce(sum(case when type = 'income' then amount - fee else 0 end), 0)").alias("income"),
            db::raw!("coalesce(sum(case when type = 'expense' then amount + fee else 0 end), 0)").alias("expense"),
        ))
        .group_by(["currency"])
        .order_by("currency")
        .get::<PeriodTotals>()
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
        .filter(Transaction::occurred_at.ge(from) & Transaction::occurred_at.lt(until))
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

    Ok(inertia::render(
        "Dashboard",
        props! { period, periods, today => laravel::now().in_tz(TIMEZONE)?.date(), daily, balances, totals, spending, recent, categories, integrations },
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
        .select(("transfer_account_id", db::raw!("sum(amount)").alias("received")))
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

/// The user's transactions that count towards totals: reversed ones are cancelled out.
fn counted(user: &User) -> db::Builder {
    db::table("transactions")
        .filter(col("user_id").eq(user.id))
        .filter(col("status").ne(TransactionStatus::Reversed))
}
