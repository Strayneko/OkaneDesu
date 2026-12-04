use app::jobs::SyncGmail;
use app::models::{
    EmailMessage, FinancialAccount, ImportPeriod, Integration, IntegrationSender, IntegrationStatus, SyncKind,
    Transaction, TransactionSource, TransactionType, User,
};
use laravel::auth::social::{self, Email, Provider, Token};
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::civil::date;

const GMAIL_READONLY: &str = "https://www.googleapis.com/auth/gmail.readonly";

fn with_google() -> Application {
    app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "client-id"),
            ("GOOGLE_CLIENT_SECRET", "client-secret"),
        ])
        .create()
}

fn google_user(scopes: &[&str], refresh: Option<&str>) -> social::User {
    social::User {
        provider: Provider::GOOGLE,
        id: "google-123".to_owned(),
        name: None,
        nickname: None,
        email: Some(Email {
            address: "Me@Gmail.com".to_owned(),
            verified: true,
        }),
        avatar: None,
        token: Token {
            access: "new-access".to_owned(),
            refresh: refresh.map(str::to_owned),
            expires_at: Some(laravel::now().plus(1.hours()).timestamp()),
            scopes: scopes.iter().map(|scope| (*scope).to_owned()).collect(),
        },
        raw: serde_json::Value::Null,
    }
}

async fn integration_for(user: &User) -> laravel::Result<Integration> {
    Integration::factory().for_(Integration::user, user).create().await
}

#[laravel::test(app = with_google)]
async fn connecting_redirects_to_google(app: Application) -> laravel::Result<()> {
    let social = social::fake();
    let user = User::factory().create().await?;

    app.get("/integrations/gmail/connect")
        .acting_as(&user)
        .await
        .assert_redirect();

    social.assert_redirected(Provider::GOOGLE);
    Ok(())
}

#[laravel::test(app = with_google)]
async fn the_callback_stores_the_token_and_starts_the_import(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let _social = social::fake().with(Provider::GOOGLE, google_user(&[GMAIL_READONLY], Some("refresh")));
    let user = User::factory().create().await?;

    app.get("/integrations/gmail/callback")
        .acting_as(&user)
        .await
        .assert_redirect_to("/integrations");

    let integration = Integration::first_where(Integration::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(integration.email, "me@gmail.com");
    assert_eq!(integration.status, IntegrationStatus::Active);
    assert_eq!(integration.token.refresh.as_deref(), Some("refresh"));
    queue.assert_pushed_where::<SyncGmail>(|job| job.integration_id == integration.id && job.kind == SyncKind::Initial);

    Ok(())
}

#[laravel::test(app = with_google)]
async fn the_callback_requires_gmail_access_and_a_refresh_token(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;

    for google in [google_user(&[], Some("refresh")), google_user(&[GMAIL_READONLY], None)] {
        let _social = social::fake().with(Provider::GOOGLE, google);
        app.get("/integrations/gmail/callback")
            .acting_as(&user)
            .await
            .assert_redirect_to("/integrations")
            .assert_session_present("status");
    }

    app.assert_database_count("integrations", 0).await;
    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test(app = with_google)]
async fn a_denied_callback_returns_to_the_page(app: Application) -> laravel::Result<()> {
    let _social = social::fake().denied(Provider::GOOGLE);
    let user = User::factory().create().await?;

    app.get("/integrations/gmail/callback")
        .acting_as(&user)
        .await
        .assert_redirect_to("/integrations");

    app.assert_database_count("integrations", 0).await;
    Ok(())
}

#[laravel::test(app = with_google)]
async fn reconnecting_the_same_mailbox_reactivates_it(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = User::factory().create().await?;
    create!(Integration {
        user_id: user.id,
        provider: app::models::IntegrationProvider::Gmail,
        email: "me@gmail.com",
        status: IntegrationStatus::Revoked,
        token: google_user(&[GMAIL_READONLY], Some("old")).token,
    })
    .await?;
    let _social = social::fake().with(Provider::GOOGLE, google_user(&[GMAIL_READONLY], Some("new")));

    app.get("/integrations/gmail/callback")
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_database_count("integrations", 1).await;
    let integration = Integration::first_where(Integration::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(integration.status, IntegrationStatus::Active);
    assert_eq!(integration.token.refresh.as_deref(), Some("new"));
    Ok(())
}

#[laravel::test(app = with_google)]
async fn the_page_lists_integrations_without_tokens(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    integration_for(&user).await?;
    Integration::factory().create().await?;

    app.get("/integrations")
        .acting_as(&user)
        .await
        .assert_dont_see("access-token")
        .assert_dont_see("refresh-token")
        .assert_inertia()
        .component("integrations/Index")
        .has_count("integrations", 1)
        .equals("banks.0.key", "bca");

    Ok(())
}

#[laravel::test(app = with_google)]
async fn disconnecting_revokes_and_keeps_transactions_by_default(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .prevent_stray_requests()
        .with("oauth2.googleapis.com/revoke", 200);
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;
    let transaction = imported_transaction(&user, &integration).await?;

    app.delete(format!("/integrations/{}", integration.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/integrations");

    http.assert_sent(|request| request.url().contains("/revoke") && request.data()["token"] == "refresh-token");
    app.assert_database_count("integrations", 0).await;
    app.assert_database_count("email_messages", 0).await;
    assert!(Transaction::find(transaction.id).await?.is_some());
    Ok(())
}

#[laravel::test(app = with_google)]
async fn disconnecting_still_works_when_google_refuses_the_revoke(app: Application) -> laravel::Result<()> {
    let _http = client::fake().prevent_stray_requests().with(
        "oauth2.googleapis.com/revoke",
        client::response().status(400).json(json!({ "error": "invalid_token" })),
    );
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;

    app.delete(format!("/integrations/{}", integration.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/integrations");

    app.assert_database_count("integrations", 0).await;
    Ok(())
}

#[laravel::test(app = with_google)]
async fn disconnecting_can_delete_imported_transactions(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .prevent_stray_requests()
        .with("oauth2.googleapis.com/revoke", 200);
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;
    let transaction = imported_transaction(&user, &integration).await?;

    app.delete(format!("/integrations/{}", integration.id))
        .acting_as(&user)
        .form([("delete_transactions", "1")])
        .await
        .assert_redirect_to("/integrations");

    assert!(Transaction::find(transaction.id).await?.is_none());
    app.assert_database_has("transaction_audits", json!({ "action": "deleted" }))
        .await;
    Ok(())
}

#[laravel::test(app = with_google)]
async fn other_users_integrations_are_not_found(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let _http = client::fake().prevent_stray_requests();
    let user = User::factory().create().await?;
    let other = Integration::factory().create().await?;

    app.delete(format!("/integrations/{}", other.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.post(format!("/integrations/{}/sync-runs", other.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_database_count("integrations", 1).await;
    Ok(())
}

#[laravel::test(app = with_google)]
async fn manual_sync_is_queued_and_throttled(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;
    let url = format!("/integrations/{}/sync-runs", integration.id);

    app.post(&url)
        .acting_as(&user)
        .await
        .assert_redirect_to("/integrations");
    app.post(&url).acting_as(&user).await.assert_too_many_requests();

    queue.assert_pushed_times::<SyncGmail>(1);
    Ok(())
}

async fn imported_transaction(user: &User, integration: &Integration) -> laravel::Result<Transaction> {
    let account = FinancialAccount::factory()
        .for_(FinancialAccount::user, user)
        .create()
        .await?;
    let email = create!(EmailMessage {
        integration_id: integration.id,
        gmail_message_id: "m-1",
        sender: "bca@example.com",
        bank: "bca",
        subject: "Transaction",
        received_at: laravel::now().timestamp(),
    })
    .await?;

    create!(Transaction {
        user_id: user.id,
        financial_account_id: account.id,
        email_message_id: email.id,
        kind: TransactionType::Expense,
        amount: laravel::numeric::Decimal::from(36000),
        description: "Transfer to BCA Virtual Account",
        occurred_at: laravel::now().timestamp(),
        source: TransactionSource::Email,
    })
    .await
}

#[laravel::test(app = with_google)]
async fn choosing_a_date_range_saves_it_and_imports_it(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;

    app.patch(format!("/integrations/{}", integration.id))
        .acting_as(&user)
        .form([
            ("import_period", "range"),
            ("import_from", "2026-11-01"),
            ("import_until", "2026-11-30"),
        ])
        .await
        .assert_redirect_to("/integrations");

    let integration = Integration::find(integration.id).await?.unwrap();
    assert_eq!(integration.import_period, ImportPeriod::Range);
    assert_eq!(integration.import_from, Some(date(2026, 11, 1)));
    assert_eq!(integration.import_until, Some(date(2026, 11, 30)));
    queue.assert_pushed_where::<SyncGmail>(|job| job.integration_id == integration.id && job.kind == SyncKind::Initial);
    Ok(())
}

#[laravel::test(app = with_google)]
async fn a_rolling_period_clears_the_range(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;

    app.patch(format!("/integrations/{}", integration.id))
        .acting_as(&user)
        .form([
            ("import_period", "day"),
            ("import_from", "2026-11-01"),
            ("import_until", "2026-11-30"),
        ])
        .await
        .assert_redirect_to("/integrations");

    let integration = Integration::find(integration.id).await?.unwrap();
    assert_eq!(integration.import_period, ImportPeriod::Day);
    assert_eq!(integration.import_from, None);
    assert_eq!(integration.import_until, None);
    Ok(())
}

#[laravel::test(app = with_google)]
async fn a_date_range_needs_both_days_in_order(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;
    let url = format!("/integrations/{}", integration.id);

    app.patch(&url)
        .acting_as(&user)
        .form([("import_period", "range")])
        .await
        .assert_invalid(&["import_from", "import_until"]);
    app.patch(&url)
        .acting_as(&user)
        .form([
            ("import_period", "range"),
            ("import_from", "2026-11-30"),
            ("import_until", "2026-11-01"),
        ])
        .await
        .assert_invalid(&["import_until"]);
    app.patch(&url)
        .acting_as(&user)
        .form([("import_period", "fortnight")])
        .await
        .assert_invalid(&["import_period"]);

    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test(app = with_google)]
async fn other_users_import_periods_are_not_found(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = User::factory().create().await?;
    let other = Integration::factory().create().await?;

    app.patch(format!("/integrations/{}", other.id))
        .acting_as(&user)
        .form([("import_period", "day")])
        .await
        .assert_not_found();
    Ok(())
}

async fn senders_of(integration: &Integration) -> laravel::Result<Vec<IntegrationSender>> {
    IntegrationSender::query()
        .filter(IntegrationSender::integration_id.eq(integration.id))
        .get()
        .await
}

#[laravel::test(app = with_google)]
async fn adding_a_sender_saves_it_and_imports_from_it(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;

    app.post(format!("/integrations/{}/senders", integration.id))
        .acting_as(&user)
        .form([("bank", "bca"), ("sender", " Alerts@BCA.example ")])
        .await
        .assert_redirect_to("/integrations");

    let senders = senders_of(&integration).await?;
    assert_eq!(senders.len(), 1);
    assert_eq!(
        (senders[0].bank.as_str(), senders[0].sender.as_str()),
        ("bca", "alerts@bca.example")
    );
    queue.assert_pushed_where::<SyncGmail>(|job| job.integration_id == integration.id && job.kind == SyncKind::Initial);
    Ok(())
}

#[laravel::test(app = with_google)]
async fn a_sender_needs_an_address_a_known_bank_and_no_twin(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;
    create!(IntegrationSender {
        integration: &integration,
        bank: "bca",
        sender: "alerts@bca.example",
    })
    .await?;
    let url = format!("/integrations/{}/senders", integration.id);

    app.post(&url)
        .acting_as(&user)
        .form([("bank", "bca"), ("sender", "not an address")])
        .await
        .assert_invalid(&["sender"]);
    app.post(&url)
        .acting_as(&user)
        .form([("bank", "nope"), ("sender", "alerts@nope.example")])
        .await
        .assert_invalid(&["bank"]);
    app.post(&url)
        .acting_as(&user)
        .form([("bank", "bca"), ("sender", "ALERTS@bca.example")])
        .await
        .assert_invalid(&["sender"]);

    assert_eq!(senders_of(&integration).await?.len(), 1);
    queue.assert_nothing_pushed();
    Ok(())
}

#[laravel::test(app = with_google)]
async fn removing_a_sender_deletes_only_that_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let integration = integration_for(&user).await?;
    let sender = create!(IntegrationSender {
        integration: &integration,
        bank: "bca",
        sender: "alerts@bca.example",
    })
    .await?;
    let other_inbox = integration_for(&user).await?;

    app.delete(format!("/integrations/{}/senders/{}", other_inbox.id, sender.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    app.delete(format!("/integrations/{}/senders/{}", integration.id, sender.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/integrations");

    assert!(senders_of(&integration).await?.is_empty());
    Ok(())
}

#[laravel::test(app = with_google)]
async fn other_users_senders_are_not_found(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let user = User::factory().create().await?;
    let other = Integration::factory().create().await?;
    let sender = create!(IntegrationSender {
        integration: &other,
        bank: "bca",
        sender: "alerts@bca.example",
    })
    .await?;

    app.post(format!("/integrations/{}/senders", other.id))
        .acting_as(&user)
        .form([("bank", "bca"), ("sender", "mine@bca.example")])
        .await
        .assert_not_found();
    app.delete(format!("/integrations/{}/senders/{}", other.id, sender.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    assert_eq!(senders_of(&other).await?.len(), 1);
    Ok(())
}
