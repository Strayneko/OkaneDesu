use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("transactions", |table| {
            // The user's own account a transfer lands in; empty when the money leaves for someone else...
            table.foreign_id("transfer_account_id").nullable().references("financial_accounts").null_on_delete();
        })
        .await
}
