use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("transaction_rules", |table| {
            table.jsonb("condition_groups").default("[]");
        })
        .await?;

    // An "all" rule is one group; an "any" rule becomes one group per condition.
    tx.query(
        "UPDATE transaction_rules SET condition_groups = CASE \
         WHEN match_mode = 'all' THEN jsonb_build_array(jsonb_build_object('conditions', conditions)) \
         ELSE (SELECT coalesce(jsonb_agg(jsonb_build_object('conditions', jsonb_build_array(c))), '[]'::jsonb) \
               FROM jsonb_array_elements(conditions) AS c) \
         END",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("transaction_rules", |table| {
            table.drop_column(["match_mode", "conditions"]);
        })
        .await
}
