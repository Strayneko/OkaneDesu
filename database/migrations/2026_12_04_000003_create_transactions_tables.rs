use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("transactions", |table| {
            table.uuid("id").primary();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("financial_account_id").constrained().cascade_on_delete();
            table.foreign_id("email_message_id").nullable().references("email_messages").null_on_delete();
            table.foreign_id("category_id").nullable().references("categories").null_on_delete();
            table.enumeration("category_source", ["rule", "manual"]).nullable();
            table.foreign_id("merchant_id").nullable().references("merchants").null_on_delete();
            table.enumeration("type", ["income", "expense", "transfer"]);
            table.decimal("amount", 18, 2);
            table.decimal("fee", 18, 2).default(0);
            table.char("currency").length(3).default("IDR");
            table.string("description").length(1000);
            table.string("counterparty").nullable();
            table.timestamp("occurred_at");
            table.string("bank_reference").nullable();
            table.enumeration("source", ["email", "manual"]);
            table.enumeration("status", ["confirmed", "pending", "reversed", "refunded"]).default("confirmed");
            table.foreign_uuid("related_transaction_id").nullable().references("transactions").null_on_delete();
            table.timestamps();

            // NULL references stay distinct in Postgres, so manual rows never collide...
            table.unique(["financial_account_id", "bank_reference"]);
            table.index(["user_id", "occurred_at"]);
            table.index(["user_id", "category_id"]);
            table.index(["user_id", "type"]);
            table.index(["financial_account_id", "occurred_at"]);
            table.index("email_message_id");
            table.check("transactions_amount_check", col("amount").gt(0));
            table.check("transactions_fee_check", col("fee").ge(0));
        })
        .await?;

    tx.schema()
        .create("transaction_audits", |table| {
            table.id();
            // No foreign key: audits must outlive a deleted transaction...
            table.uuid("transaction_id");
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.enumeration("action", ["created", "updated", "deleted"]);
            table.jsonb("changes");
            table.timestamp("created_at").use_current();

            table.index("transaction_id");
        })
        .await
}
