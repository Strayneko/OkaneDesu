use std::collections::BTreeMap;

use laravel::db::{self, col};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions::transactions::{ReportPeriod, TIMEZONE};
use crate::models::{TransactionStatus, User};

#[derive(Debug, PartialEq, Serialize)]
pub struct DailyExpense {
    pub date: Date,
    pub currency: String,
    pub total: Decimal,
}

/// Transfers only move money between accounts and reversed rows never happened, so neither counts.
pub async fn sum_expenses_by_day(user: &User, period: &ReportPeriod) -> laravel::Result<Vec<DailyExpense>> {
    let rows = db::table("transactions")
        .filter(col("user_id").eq(user.id))
        .filter(col("status").ne(TransactionStatus::Reversed))
        .filter(col("type").eq("expense"))
        .filter(col("occurred_at").ge(period.from) & col("occurred_at").lt(period.until))
        .select(("occurred_at", "currency", db::raw!("amount + fee").alias("total")))
        .get::<(Timestamp, String, Decimal)>()
        .await?;

    let mut days: BTreeMap<(Date, String), Decimal> = BTreeMap::new();
    for (occurred_at, currency, total) in rows {
        let date = occurred_at.in_tz(TIMEZONE)?.date();
        *days.entry((date, currency)).or_default() += total;
    }

    Ok(days
        .into_iter()
        .map(|((date, currency), total)| DailyExpense { date, currency, total })
        .collect())
}
