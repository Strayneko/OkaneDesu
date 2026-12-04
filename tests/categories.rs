use app::models::{Category, FinancialAccount, Transaction, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_create_and_rename_a_category(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Coffee"), ("kind", "expense"), ("color", "#6b4f2a")])
        .await
        .assert_redirect_to("/categories");

    let category = Category::first_where(Category::user_id.eq(user.id)).await?.unwrap();

    app.put(format!("/categories/{}", category.id))
        .acting_as(&user)
        .form([("name", "Coffee & Tea"), ("kind", "expense"), ("color", "#6b4f2a")])
        .await
        .assert_redirect_to("/categories");

    assert_eq!(Category::find_or_fail(category.id).await?.name, "Coffee & Tea");

    Ok(())
}

#[laravel::test]
async fn category_names_are_unique_per_user(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    create!(Category::factory() { user: &user, name: "Coffee" }).await?;
    create!(Category::factory() { name: "Taken elsewhere" }).await?;

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Coffee"), ("kind", "expense")])
        .await
        .assert_invalid(&["name"]);

    app.post("/categories")
        .acting_as(&user)
        .form([("name", "Taken elsewhere"), ("kind", "expense")])
        .await
        .assert_redirect_to("/categories");

    Ok(())
}

#[laravel::test]
async fn a_category_in_use_cannot_be_deleted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = FinancialAccount::factory()
        .for_(FinancialAccount::user, &user)
        .create()
        .await?;
    let used = create!(Category::factory() { user: &user }).await?;
    let unused = create!(Category::factory() { user: &user }).await?;
    create!(Transaction::factory() { user: &user, financial_account: &account, category_id: used.id }).await?;

    app.delete(format!("/categories/{}", used.id))
        .acting_as(&user)
        .await
        .assert_invalid(&["category"]);
    app.delete(format!("/categories/{}", unused.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/categories");

    app.assert_model_exists(&used).await;
    app.assert_model_missing(&unused).await;

    Ok(())
}

#[laravel::test]
async fn other_users_categories_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = Category::factory().create().await?;

    app.put(format!("/categories/{}", category.id))
        .acting_as(&user)
        .form([("name", "Mine"), ("kind", "expense")])
        .await
        .assert_not_found();
    app.delete(format!("/categories/{}", category.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_model_exists(&category).await;

    Ok(())
}
