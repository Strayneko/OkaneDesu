use laravel::model::create;
use laravel::validation::invalid;

use crate::http::handlers::budgets::BudgetLimitInput;
use crate::models::{Budget, BudgetCategory, Category, CategoryKind, User};

/// Replaces the budget's limits; a blank amount means the category has no limit.
pub async fn save_budget_limits(user: &User, budget: &Budget, limits: &[BudgetLimitInput]) -> laravel::Result<()> {
    let limits: Vec<_> = limits
        .iter()
        .filter_map(|limit| limit.amount.clone().map(|amount| (limit.category_id, amount)))
        .collect();
    if limits.is_empty() {
        invalid!(limits => "Set a limit for at least one category.");
    }

    let ids: Vec<u64> = limits.iter().map(|(id, _)| *id).collect();
    let owned = Category::query()
        .filter(Category::id.is_in(&ids))
        .filter(Category::user_id.eq(user.id))
        .filter(Category::kind.eq(CategoryKind::Expense))
        .count()
        .await?;
    if owned != ids.len() as u64 {
        invalid!(limits => "Limits can only go on your own expense categories.");
    }

    BudgetCategory::query()
        .filter(BudgetCategory::budget_id.eq(budget.id))
        .delete()
        .await?;
    for (category_id, amount) in limits {
        create!(BudgetCategory {
            budget: budget,
            category_id: category_id,
            amount_limit: amount,
        })
        .await?;
    }

    Ok(())
}
