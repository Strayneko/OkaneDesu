use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("integration_senders", |table| {
            table.id();
            table.foreign_id("integration_id").constrained().cascade_on_delete();
            table.string("bank").length(50);
            table.string("sender");
            table.timestamps();

            table.unique(["integration_id", "sender"]);
        })
        .await?;

    // Every saved sender so far was a MyBCA one...
    tx.query(
        "INSERT INTO integration_senders (integration_id, bank, sender, created_at, updated_at) \
         SELECT id, 'bca', sender, now(), now() FROM integrations WHERE sender IS NOT NULL AND sender <> ''",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("integrations", |table| {
            table.drop_column("sender");
        })
        .await?;

    // The default only backfills existing emails; imports always set the bank of the sender that matched.
    tx.schema()
        .alter("email_messages", |table| {
            table.string("bank").length(50).default("bca");
        })
        .await
}
