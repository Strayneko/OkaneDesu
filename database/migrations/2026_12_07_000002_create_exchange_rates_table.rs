use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exchange_rates", |table| {
            table.id();
            table.string("base").length(3);
            table.string("quote").length(3);
            table.decimal("rate", 24, 10);
            table.date("rated_on");
            table.timestamps();

            table.unique(["base", "quote", "rated_on"]);
        })
        .await
}
