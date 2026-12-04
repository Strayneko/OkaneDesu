use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("integrations", |table| {
            table.string("sender").nullable();
        })
        .await
}
