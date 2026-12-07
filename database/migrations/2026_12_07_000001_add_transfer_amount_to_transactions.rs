use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("transactions", |table| {
            // What lands in the destination account, in its currency; empty when both accounts share a currency.
            table.decimal("transfer_amount", 18, 2).nullable();
        })
        .await
}
