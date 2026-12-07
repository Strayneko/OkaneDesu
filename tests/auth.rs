use app::mail::LinkEmail;
use app::models::{Category, User};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_to_login(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
    app.get("/").await.assert_redirect_to("/dashboard");
}

#[laravel::test]
async fn the_login_page_renders(app: Application) {
    app.get("/login").await.assert_inertia().component("auth/Login");
}

#[laravel::test]
async fn people_can_register_and_get_default_categories(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let response = app
        .post("/register")
        .form([
            ("name", "Rendi"),
            ("email", "Rendi@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await;

    response.assert_redirect_to("/verify-email");

    let user = User::query()
        .filter(User::email.eq("rendi@example.com"))
        .first_or_fail()
        .await?;
    let categories = Category::query().filter(Category::user_id.eq(user.id)).count().await?;
    assert_eq!(categories, 12);

    app.get("/dashboard")
        .with_cookies_from(&response)
        .await
        .assert_redirect_to("/verify-email");

    let emails = mail.queued::<LinkEmail>();
    app.get(&emails[0].mailable().url)
        .await
        .assert_redirect_to("/dashboard");

    let user = User::query().find_or_fail(user.id).await?;
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn unverified_users_are_sent_to_the_verification_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to("/verify-email");
    app.get("/verify-email")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("auth/VerifyEmail");

    Ok(())
}

#[laravel::test]
async fn people_can_reset_a_forgotten_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let url = mail.queued::<LinkEmail>()[0].mailable().url.clone();
    app.get(&url).await.assert_inertia().component("auth/ResetPassword");

    let token = reset_token(&url);
    let reset = [
        ("token", token.as_str()),
        ("password", "correct-horse-battery"),
        ("password_confirmation", "correct-horse-battery"),
    ];
    app.post("/reset-password")
        .form(reset)
        .await
        .assert_redirect_to("/login");
    app.post("/reset-password")
        .form(reset)
        .await
        .assert_redirect_to("/forgot-password");

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "correct-horse-battery")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn email_links_expire_after_five_minutes(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await;
    let token = reset_token(&mail.queued::<LinkEmail>()[0].mailable().url);

    app.travel(6.minutes());

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/forgot-password");

    Ok(())
}

#[laravel::test]
async fn each_resend_waits_thirty_seconds_longer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;
    let resend = async || app.post("/verify-email").acting_as(&user).await;

    app.freeze_time();
    resend().await;
    assert_eq!(mail.queued::<LinkEmail>().len(), 1);

    app.travel(29.seconds());
    resend().await;
    assert_eq!(mail.queued::<LinkEmail>().len(), 1);

    app.travel(1.second());
    resend().await;
    assert_eq!(mail.queued::<LinkEmail>().len(), 2);

    app.travel(59.seconds());
    resend().await;
    assert_eq!(mail.queued::<LinkEmail>().len(), 2);

    app.travel(1.second());
    resend().await;
    assert_eq!(mail.queued::<LinkEmail>().len(), 3);

    Ok(())
}

fn reset_token(url: &str) -> String {
    url.split("/reset-password/")
        .nth(1)
        .unwrap()
        .split('?')
        .next()
        .unwrap()
        .to_owned()
}

#[laravel::test]
async fn registration_rejects_a_taken_email(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/register")
        .form([
            ("name", "Someone"),
            ("email", user.email.as_str()),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_invalid(&["email"]);

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn emails_ignore_letter_case(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let shouted = user.email.to_uppercase();

    app.post("/register")
        .form([
            ("name", "Someone"),
            ("email", shouted.as_str()),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_invalid(&["email"]);

    app.post("/login")
        .form([("email", shouted.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard");

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_is_rejected(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "wrong")])
        .await
        .assert_invalid(&["email"]);

    app.get("/dashboard").await.assert_redirect_to("/login");

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout").acting_as(&user).await.assert_redirect_to("/login");

    Ok(())
}

fn registration_closed() -> Application {
    app::testing::configure()
        .with_envs([("REGISTRATION_ENABLED", "false")])
        .create()
}

#[laravel::test(app = registration_closed)]
async fn the_register_page_says_registration_is_closed(app: Application) {
    app.get("/register")
        .await
        .assert_inertia()
        .component("auth/Register")
        .equals("registration_open", false);
}

#[laravel::test(app = registration_closed)]
async fn nobody_can_register_while_registration_is_closed(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .form([
            ("name", "Rendi"),
            ("email", "rendi@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_forbidden();

    assert_eq!(User::query().count().await?, 0);

    Ok(())
}

#[laravel::test(app = registration_closed)]
async fn a_closed_registration_does_not_reveal_taken_emails(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taken@example.com" }).await?;

    app.post("/register")
        .form([("email", "taken@example.com")])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test(app = registration_closed)]
async fn the_store_new_user_action_refuses_while_registration_is_closed() {
    let form: app::http::handlers::registrations::Registration = serde_json::from_value(serde_json::json!({
        "name": "Rendi",
        "email": "rendi@example.com",
        "password": "correct-horse-battery",
    }))
    .unwrap();

    assert!(app::actions::auth::store_new_user(&form).await.is_err());
}
