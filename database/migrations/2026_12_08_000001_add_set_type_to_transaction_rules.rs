use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("transaction_rules", |table| {
            table.enumeration("set_type", ["income", "expense", "transfer"]).nullable();
        })
        .await
}
