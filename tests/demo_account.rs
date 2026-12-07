use app::actions;
use app::jobs::{ProcessEmail, SyncGmail};
use app::mail::LinkEmail;
use app::models::{EmailMessage, EmailStatus, Integration, IntegrationSender, User};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{mail, queue};

/// Set by `app::testing::configure`.
const DEMO_EMAIL: &str = "demo@example.test";
const GMAIL_NOTICE: &str = "The demo account can't use Gmail sync. Create your own account to connect Gmail.";
const PROFILE_NOTICE: &str = "The demo account's name and password can't be changed.";

fn with_google() -> Application {
    app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "client-id"),
            ("GOOGLE_CLIENT_SECRET", "client-secret"),
        ])
        .create()
}

async fn demo_user() -> laravel::Result<User> {
    create!(User::factory() { name: "Demo User", email: DEMO_EMAIL }).await
}

async fn demo_inbox(demo: &User) -> laravel::Result<(Integration, IntegrationSender, EmailMessage)> {
    let integration = Integration::factory().for_(Integration::user, demo).create().await?;
    let sender = create!(IntegrationSender {
        integration: &integration,
        bank: "bca",
        sender: "bca@bca.co.id",
    })
    .await?;
    let email = create!(EmailMessage {
        integration: &integration,
        gmail_message_id: "demo-mail",
        sender: "bca@bca.co.id",
        bank: "bca",
        subject: "Transfer Notification",
        received_at: laravel::now().timestamp(),
        status: EmailStatus::NeedsReview,
    })
    .await?;

    Ok((integration, sender, email))
}

#[laravel::test(app = with_google)]
async fn the_demo_account_cannot_use_any_gmail_action(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let http = client::fake().prevent_stray_requests();
    let demo = demo_user().await?;
    let (integration, sender, email) = demo_inbox(&demo).await?;
    let id = integration.id;

    for response in [
        app.get("/integrations/gmail/connect").acting_as(&demo).await,
        app.get("/integrations/gmail/callback").acting_as(&demo).await,
        app.put(format!("/integrations/{id}"))
            .acting_as(&demo)
            .form([("import_period", "last_30_days")])
            .await,
        app.delete(format!("/integrations/{id}")).acting_as(&demo).await,
        app.post(format!("/integrations/{id}/senders"))
            .acting_as(&demo)
            .form([("bank", "bca"), ("sender", "new@bca.co.id")])
            .await,
        app.delete(format!("/integrations/{id}/senders/{}", sender.id))
            .acting_as(&demo)
            .await,
        app.post(format!("/integrations/{id}/sync-runs")).acting_as(&demo).await,
    ] {
        response
            .assert_redirect_to("/integrations")
            .assert_session_has("status", GMAIL_NOTICE);
    }
    for response in [
        app.post(format!("/email-messages/{}/reprocessings", email.id))
            .acting_as(&demo)
            .await,
        app.post("/email-reprocessings")
            .acting_as(&demo)
            .form([("all", "1")])
            .await,
    ] {
        response
            .assert_redirect_to("/email-messages")
            .assert_session_has("status", GMAIL_NOTICE);
    }

    queue.assert_nothing_pushed();
    http.assert_nothing_sent();
    let unchanged = Integration::find_or_fail(id).await?;
    assert_eq!(unchanged.status, integration.status);
    assert_eq!(unchanged.import_period, integration.import_period);
    app.assert_database_count("integration_senders", 1).await;
    assert_eq!(
        EmailMessage::find_or_fail(email.id).await?.status,
        EmailStatus::NeedsReview
    );
    Ok(())
}

#[laravel::test]
async fn the_demo_account_can_still_open_the_gmail_pages(app: Application) -> laravel::Result<()> {
    let demo = demo_user().await?;
    demo_inbox(&demo).await?;

    app.get("/integrations")
        .acting_as(&demo)
        .await
        .assert_inertia()
        .component("integrations/Index")
        .has_count("integrations", 1)
        .equals("is_demo", true);
    app.get("/email-messages")
        .acting_as(&demo)
        .await
        .assert_inertia()
        .component("email_messages/Index");

    let someone = User::factory().create().await?;
    app.get("/integrations")
        .acting_as(&someone)
        .await
        .assert_inertia()
        .equals("is_demo", false);
    Ok(())
}

#[laravel::test]
async fn the_demo_account_cannot_change_its_name_or_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let demo = demo_user().await?;

    app.put("/settings/profile")
        .acting_as(&demo)
        .form([("name", "Hacked")])
        .await
        .assert_redirect_to("/settings")
        .assert_session_has("status", PROFILE_NOTICE);
    app.put("/settings/password")
        .acting_as(&demo)
        .form([
            ("current_password", "password"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_redirect_to("/settings")
        .assert_session_has("status", PROFILE_NOTICE);

    assert_eq!(User::find_or_fail(demo.id).await?.name, "Demo User");
    mail.assert_nothing_sent();
    Ok(())
}

#[laravel::test]
async fn a_reset_link_cannot_change_the_demo_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    demo_user().await?;

    app.post("/forgot-password")
        .form([("email", DEMO_EMAIL)])
        .await
        .assert_redirect();
    let url = mail.queued::<LinkEmail>()[0].mailable().url.clone();
    let token = url.split("/reset-password/").nth(1).unwrap().split('?').next().unwrap();

    app.post("/reset-password")
        .form([
            ("token", token),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_forbidden();

    app.post("/login")
        .form([("email", DEMO_EMAIL), ("password", "password")])
        .await
        .assert_redirect_to("/dashboard");
    Ok(())
}

#[laravel::test(app = with_google)]
async fn gmail_actions_refuse_the_demo_inbox_even_without_http(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let http = client::fake().prevent_stray_requests();
    let demo = demo_user().await?;
    let (mut integration, _, _) = demo_inbox(&demo).await?;
    let other = Integration::factory().create().await?;

    assert!(
        actions::integrations::ensure_fresh_gmail_token(&mut integration)
            .await
            .is_err()
    );
    assert!(
        actions::integrations::disconnect_gmail(&demo, integration.clone(), false)
            .await
            .is_err()
    );
    actions::integrations::queue_gmail_syncs().await?;

    http.assert_nothing_sent();
    queue.assert_pushed_times::<SyncGmail>(1);
    queue.assert_pushed_where::<SyncGmail>(|job| job.integration_id == other.id);
    queue.assert_not_pushed::<ProcessEmail>();
    assert!(Integration::find(integration.id).await?.is_some());
    Ok(())
}

fn without_demo() -> Application {
    app::testing::configure().with_envs([("DEMO_EMAIL", "")]).create()
}

#[laravel::test(app = without_demo)]
async fn without_demo_email_nobody_is_the_demo_account(app: Application) -> laravel::Result<()> {
    let user = demo_user().await?;

    assert!(!user.is_demo());
    app.put("/settings/profile")
        .acting_as(&user)
        .form([("name", "Renamed")])
        .await
        .assert_session_has("status", "Name saved.");
    Ok(())
}
