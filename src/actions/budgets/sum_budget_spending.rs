use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::numeric::Decimal;
use laravel::time::civil::Time;

use crate::actions::transactions::to_wib_timestamp;
use crate::models::{Budget, TransactionStatus, TransactionType};

/// What each category spent across the budget's whole days in WIB, fees included, like the overview counts it.
pub async fn sum_budget_spending(budget: &Budget) -> laravel::Result<HashMap<u64, Decimal>> {
    let from = to_wib_timestamp(budget.period_start.to_datetime(Time::midnight()))?;
    let until = to_wib_timestamp(budget.period_end.tomorrow()?.to_datetime(Time::midnight()))?;

    // shortcut: limits have no currency, so every currency adds up together; split by currency if foreign accounts get common...
    let rows = db::table("transactions")
        .filter(col("user_id").eq(budget.user_id))
        .filter(col("status").ne(TransactionStatus::Reversed))
        .filter(col("type").eq(TransactionType::Expense))
        .filter(col("category_id").is_not_null())
        .filter(col("occurred_at").ge(from) & col("occurred_at").lt(until))
        .select(("category_id", db::raw!("sum(amount + fee)").alias("spent")))
        .group_by(["category_id"])
        .get::<(u64, Decimal)>()
        .await?;

    Ok(rows.into_iter().collect())
}
