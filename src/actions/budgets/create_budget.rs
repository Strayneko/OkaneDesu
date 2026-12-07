use laravel::db;
use laravel::model::create;

use crate::actions::budgets::save_budget_limits;
use crate::http::handlers::budgets::BudgetInput;
use crate::models::{Budget, User};

pub async fn create_budget(user: &User, input: BudgetInput) -> laravel::Result<Budget> {
    db::transaction(async |_| {
        let budget = create!(Budget {
            user: user,
            name: &input.name,
            period_start: input.period_start,
            period_end: input.period_end,
            currency: &input.currency,
        })
        .await?;
        save_budget_limits(user, &budget, &input.limits).await?;

        Ok(budget)
    })
    .await
}
