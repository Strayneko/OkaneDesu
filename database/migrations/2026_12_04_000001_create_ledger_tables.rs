use laravel::db::{AnyTransaction, col};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("financial_accounts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.enumeration("kind", ["bank", "cash", "ewallet"]);
            table.string("bank").nullable();
            table.string("account_mask").nullable();
            table.char("currency").length(3).default("IDR");
            table.decimal("opening_balance", 18, 2).default(0);
            table.decimal("confirmed_balance", 18, 2).nullable();
            table.timestamp("confirmed_balance_at").nullable();
            table.timestamp("archived_at").nullable();
            table.timestamps();

            table.unique(["user_id", "bank", "account_mask"]);
        })
        .await?;

    tx.schema()
        .create("categories", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.enumeration("kind", ["expense", "income"]);
            table.string("color").length(7).nullable();
            table.timestamps();

            table.unique(["user_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("merchants", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("normalized_name");
            table.foreign_id("default_category_id").nullable().references("categories").null_on_delete();
            table.timestamps();

            table.unique(["user_id", "normalized_name"]);
        })
        .await?;

    tx.schema()
        .create("transaction_rules", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.integer("priority").default(100);
            table.enumeration("field", ["counterparty", "description", "sender"]);
            table.enumeration("operator", ["contains", "equals", "starts_with"]);
            table.string("value");
            table.enumeration("transaction_type", ["income", "expense", "transfer"]).nullable();
            table.boolean("active").default(true);
            table.timestamps();

            table.index(["user_id", "active", "priority"]);
        })
        .await?;

    tx.schema()
        .create("budgets", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.date("period_start");
            table.date("period_end");
            table.timestamps();

            table.index(["user_id", "period_start"]);
            table.check("budgets_period_check", col("period_end").ge(col("period_start")));
        })
        .await?;

    tx.schema()
        .create("budget_categories", |table| {
            table.id();
            table.foreign_id("budget_id").constrained().cascade_on_delete();
            table.foreign_id("category_id").constrained().cascade_on_delete();
            table.decimal("limit", 18, 2);
            table.timestamps();

            table.unique(["budget_id", "category_id"]);
            table.check("budget_categories_limit_check", col("limit").ge(0));
        })
        .await
}
