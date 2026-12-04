use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("integrations", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.enumeration("provider", ["gmail"]);
            table.string("email");
            table.text("token");
            table.enumeration("status", ["active", "revoked", "error"]).default("active");
            table.string("history_id").nullable();
            table.timestamp("last_synced_at").nullable();
            table.text("last_error").nullable();
            table.timestamps();

            table.unique(["user_id", "provider", "email"]);
        })
        .await?;

    tx.schema()
        .create("sync_runs", |table| {
            table.id();
            table.foreign_id("integration_id").constrained().cascade_on_delete();
            table.enumeration("kind", ["initial", "incremental", "resync"]);
            table.enumeration("status", ["running", "succeeded", "failed"]).default("running");
            table.timestamp("started_at");
            table.timestamp("finished_at").nullable();
            table.integer("messages_found").default(0);
            table.integer("transactions_created").default(0);
            table.text("error").nullable();
            table.timestamps();

            table.index(["integration_id", "started_at"]);
        })
        .await?;

    tx.schema()
        .create("email_messages", |table| {
            table.id();
            table.foreign_id("integration_id").constrained().cascade_on_delete();
            table.string("gmail_message_id");
            table.string("thread_id").nullable();
            table.string("sender");
            table.string("subject").length(1000);
            table.timestamp("received_at");
            table.string("parser").nullable();
            table.integer("parser_version").nullable();
            table
                .enumeration(
                    "status",
                    ["pending", "processed", "ignored", "duplicate", "needs_review", "failed"],
                )
                .default("pending");
            table.text("error").nullable();
            table.text("body").nullable();
            table.timestamp("body_purge_at").nullable();
            table.timestamp("processed_at").nullable();
            table.timestamps();

            table.unique(["integration_id", "gmail_message_id"]);
            table.index(["integration_id", "status"]);
            table.index("body_purge_at");
        })
        .await
}
