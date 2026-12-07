use laravel::db;
use laravel::model::update;

use crate::actions::budgets::save_budget_limits;
use crate::http::handlers::budgets::BudgetInput;
use crate::models::{Budget, User};

pub async fn update_budget(user: &User, budget: &mut Budget, input: BudgetInput) -> laravel::Result<()> {
    db::transaction(async |_| {
        update!(budget {
            name: &input.name,
            period_start: input.period_start,
            period_end: input.period_end,
            currency: &input.currency,
        })
        .await?;
        save_budget_limits(user, budget, &input.limits).await
    })
    .await
}
