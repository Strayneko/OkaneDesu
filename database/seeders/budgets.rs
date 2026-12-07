use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::models::{Budget, BudgetCategory, User};

use super::categories::category_ids;
use super::users::seeded_users;

const LIMITS: [(&str, i64); 5] = [
    ("Food & Beverage", 2_000_000),
    ("Groceries", 1_500_000),
    ("Transportation", 800_000),
    ("Shopping", 1_000_000),
    ("Entertainment", 300_000),
];

#[seeder]
pub async fn budgets() -> laravel::Result<()> {
    super::categories().await?;
    for user in seeded_users().await? {
        seed_budgets(user).await?;
    }

    Ok(())
}

async fn seed_budgets(user: User) -> laravel::Result<()> {
    let categories = category_ids(&user).await?;

    let this_month = laravel::time::today().first_of_month();
    let last_month = this_month.checked_sub(1.month())?;

    for start in [last_month, this_month] {
        let budget = create!(Budget {
            user: &user,
            name: format!("{} budget", start.strftime("%B %Y")),
            period_start: start,
            period_end: start.last_of_month(),
        })
        .await?;

        for (category, limit) in LIMITS {
            create!(BudgetCategory {
                budget: &budget,
                category_id: categories[category],
                amount_limit: Decimal::from(limit),
            })
            .await?;
        }
    }

    Ok(())
}
