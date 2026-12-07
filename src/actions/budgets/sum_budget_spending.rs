use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};
use serde::Serialize;

use crate::actions::exchange_rates::find_exchange_rate;
use crate::actions::transactions::{TIMEZONE, to_wib_timestamp};
use crate::models::{Budget, TransactionStatus, TransactionType};

pub struct BudgetSpending {
    pub by_category: HashMap<u64, Decimal>,
    /// Spending in other currencies with no stored rate for its day, so it isn't counted.
    pub unconverted: Vec<UnconvertedSpending>,
}

#[derive(Serialize)]
pub struct UnconvertedSpending {
    pub currency: String,
    pub amount: Decimal,
}

/// What each category spent across the budget's whole days in WIB, fees included, like the overview counts it, in the
/// budget's currency; other currencies convert at the stored rate of the day they were spent.
pub async fn sum_budget_spending(budget: &Budget) -> laravel::Result<BudgetSpending> {
    let from = to_wib_timestamp(budget.period_start.to_datetime(Time::midnight()))?;
    let until = to_wib_timestamp(budget.period_end.tomorrow()?.to_datetime(Time::midnight()))?;

    let rows = db::table("transactions")
        .filter(col("user_id").eq(budget.user_id))
        .filter(col("status").ne(TransactionStatus::Reversed))
        .filter(col("type").eq(TransactionType::Expense))
        .filter(col("category_id").is_not_null())
        .filter(col("occurred_at").ge(from) & col("occurred_at").lt(until))
        .select((
            "category_id",
            "currency",
            "occurred_at",
            db::raw!("amount + fee").alias("spent"),
        ))
        .get::<(u64, String, Timestamp, Decimal)>()
        .await?;

    let mut by_category: HashMap<u64, Decimal> = HashMap::new();
    let mut unconverted: HashMap<String, Decimal> = HashMap::new();
    let mut rates: HashMap<(String, Date), Option<Decimal>> = HashMap::new();
    for (category_id, currency, occurred_at, spent) in rows {
        let day = occurred_at.in_tz(TIMEZONE)?.date();
        let rate = match rates.get(&(currency.clone(), day)) {
            Some(rate) => rate.clone(),
            None => {
                let rate = find_exchange_rate(&currency, &budget.currency, day).await?;
                rates.insert((currency.clone(), day), rate.clone());
                rate
            }
        };
        match rate {
            Some(rate) => *by_category.entry(category_id).or_default() += spent * rate,
            None => *unconverted.entry(currency).or_default() += spent,
        }
    }

    Ok(BudgetSpending {
        by_category: by_category
            .into_iter()
            .map(|(id, spent)| (id, spent.round(2)))
            .collect(),
        unconverted: unconverted
            .into_iter()
            .map(|(currency, amount)| UnconvertedSpending { currency, amount })
            .collect(),
    })
}
