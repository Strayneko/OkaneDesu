use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("transaction_rules", |table| {
            table.enumeration("match_mode", ["all", "any"]).default("all");
            table.jsonb("conditions").default("[]");
        })
        .await?;

    // Each existing rule's single field/operator/value becomes its first condition.
    tx.query(
        "UPDATE transaction_rules SET conditions = jsonb_build_array(jsonb_build_object(\
         'field', field::text, 'operator', operator::text, 'value', value))",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("transaction_rules", |table| {
            table.drop_column(["field", "operator", "value"]);
        })
        .await
}
