use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("budgets", |table| {
            // Limits are in this currency; spending in others is converted at the rate of its day.
            table.char("currency").length(3).default("IDR");
        })
        .await
}
