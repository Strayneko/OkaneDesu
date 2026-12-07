use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.timestamp("tour_completed_at").nullable();
        })
        .await?;

    // People who already use the app have seen the old tutorial; only new accounts get the tour on their own.
    tx.query("UPDATE users SET tour_completed_at = created_at").statement().await?;

    Ok(())
}
