use laravel::db::{self, col};
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::financial_accounts::calculate_account_balances;
use crate::actions::transactions::{
    PeriodKind, TIMEZONE, list_report_periods, resolve_custom_period, resolve_report_period, sum_expenses_by_day,
};
use crate::models::{Category, Integration, Transaction, TransactionStatus, User};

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

    let balances = calculate_account_balances(&user).await?;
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

/// The user's transactions that count towards totals: reversed ones are cancelled out.
fn counted(user: &User) -> db::Builder {
    db::table("transactions")
        .filter(col("user_id").eq(user.id))
        .filter(col("status").ne(TransactionStatus::Reversed))
}
