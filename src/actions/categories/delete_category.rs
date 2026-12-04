use laravel::validation::invalid;

use crate::models::{Category, Transaction, TransactionRule};

/// A category still used by transactions or rules is kept, so nothing silently loses its category.
pub async fn delete_category(category: Category) -> laravel::Result<()> {
    let in_use = Transaction::query()
        .filter(Transaction::category_id.eq(category.id))
        .exists()
        .await?
        || TransactionRule::query()
            .filter(TransactionRule::category_id.eq(category.id))
            .exists()
            .await?;

    if in_use {
        invalid!(category => "This category is used by transactions or rules. Recategorize them first.");
    }

    category.delete().await
}
