use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("integrations", |table| {
            table
                .enumeration("import_period", ["day", "week", "month", "range"])
                .default("month");
            table.date("import_from").nullable();
            table.date("import_until").nullable();
        })
        .await
}
