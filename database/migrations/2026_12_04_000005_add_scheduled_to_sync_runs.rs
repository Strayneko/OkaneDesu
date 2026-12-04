use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("sync_runs", |table| {
            table.boolean("scheduled").default(false);
        })
        .await
}
