use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("email_messages", |table| {
            // Old runs are pruned after 30 days, but their emails stay.
            table.foreign_id("sync_run_id").nullable().references("sync_runs").null_on_delete();
        })
        .await
}
