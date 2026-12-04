use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("email_messages", |table| {
            table.enumeration("transaction_type", ["income", "expense", "transfer"]).nullable();
        })
        .await
}
