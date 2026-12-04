use app::models::{Category, TransactionRule, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_create_a_rule(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;

    app.post("/transaction-rules")
        .acting_as(&user)
        .form([
            ("category_id", category.id.to_string().as_str()),
            ("priority", "10"),
            ("field", "counterparty"),
            ("operator", "contains"),
            ("value", "Indomaret"),
            ("transaction_type", "expense"),
            ("active", "1"),
        ])
        .await
        .assert_redirect_to("/transaction-rules");

    let rule = TransactionRule::first_where(TransactionRule::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(rule.category_id, category.id);
    assert_eq!(rule.priority, 10);
    assert!(rule.active);

    Ok(())
}

#[laravel::test]
async fn a_rule_cannot_target_another_users_category(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let foreign = Category::factory().create().await?;

    app.post("/transaction-rules")
        .acting_as(&user)
        .form([
            ("category_id", foreign.id.to_string().as_str()),
            ("priority", "10"),
            ("field", "counterparty"),
            ("operator", "contains"),
            ("value", "x"),
        ])
        .await
        .assert_invalid(&["category_id"]);

    Ok(())
}

#[laravel::test]
async fn other_users_rules_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let own_category = create!(Category::factory() { user: &user }).await?;
    let rule = TransactionRule::factory().create().await?;

    app.put(format!("/transaction-rules/{}", rule.id))
        .acting_as(&user)
        .form([
            ("category_id", own_category.id.to_string().as_str()),
            ("priority", "1"),
            ("field", "description"),
            ("operator", "equals"),
            ("value", "hijacked"),
        ])
        .await
        .assert_not_found();
    app.delete(format!("/transaction-rules/{}", rule.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_model_exists(&rule).await;

    Ok(())
}
