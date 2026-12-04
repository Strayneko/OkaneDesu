use crate::models::Budget;

/// Its category limits go with it through the foreign key's cascade.
pub async fn delete_budget(budget: Budget) -> laravel::Result<()> {
    budget.delete().await
}
