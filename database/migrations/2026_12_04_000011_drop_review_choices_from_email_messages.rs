use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("email_messages", |table| {
            table.drop_column("transaction_type");
            table.drop_column("description");
        })
        .await
}
