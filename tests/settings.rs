use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_settings_page_renders(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/settings")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("settings/Edit");
    app.get("/settings").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn people_can_change_their_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/profile")
        .acting_as(&user)
        .form([("name", "Rendi")])
        .await
        .assert_redirect_to("/settings")
        .assert_session_has("status", "Name saved.");
    assert_eq!(User::find_or_fail(user.id).await?.name, "Rendi");

    app.put("/settings/profile")
        .acting_as(&user)
        .form([("name", "")])
        .await
        .assert_invalid(&["name"]);

    Ok(())
}

#[laravel::test]
async fn people_can_change_their_password_with_the_current_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "wrong"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_invalid(&["current_password"]);

    app.put("/settings/password")
        .acting_as(&user)
        .form([
            ("current_password", "password"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/settings");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "correct-horse-battery")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}
