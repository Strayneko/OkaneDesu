use app::actions;
use app::jobs::{ProcessEmail, SyncGmail};
use app::models::{
    EmailMessage, ImportPeriod, Integration, IntegrationProvider, IntegrationSender, IntegrationStatus, SyncKind,
    SyncRun, SyncStatus, User,
};
use laravel::auth::social::Token;
use laravel::http::client::{self, Request};
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::date;

const SENDER: &str = "bca@example.com";

fn with_gmail() -> Application {
    app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "client-id"),
            ("GOOGLE_CLIENT_SECRET", "client-secret"),
        ])
        .create()
}

fn token(expires_at: Timestamp) -> Token {
    Token {
        access: "access-token".to_owned(),
        refresh: Some("refresh-token".to_owned()),
        expires_at: Some(expires_at),
        scopes: Vec::new(),
    }
}

async fn integration(history_id: Option<&str>, last_synced_at: Option<Timestamp>) -> laravel::Result<Integration> {
    let integration = integration_without_senders(history_id, last_synced_at).await?;
    add_sender(&integration, "bca", SENDER).await?;
    Ok(integration)
}

async fn integration_without_senders(
    history_id: Option<&str>,
    last_synced_at: Option<Timestamp>,
) -> laravel::Result<Integration> {
    let user = User::factory().create().await?;
    create!(Integration {
        user_id: user.id,
        provider: IntegrationProvider::Gmail,
        email: "me@gmail.com",
        token: token(laravel::now().plus(1.hours()).timestamp()),
        history_id: history_id,
        last_synced_at: last_synced_at,
    })
    .await
}

async fn add_sender(integration: &Integration, bank: &str, sender: &str) -> laravel::Result<IntegrationSender> {
    create!(IntegrationSender {
        integration: integration,
        bank: bank,
        sender: sender,
    })
    .await
}

fn message(id: &str, from: &str) -> serde_json::Value {
    json!({
        "id": id,
        "threadId": format!("t-{id}"),
        "internalDate": "1796344237000",
        "payload": { "headers": [
            { "name": "From", "value": from },
            { "name": "Subject", "value": "Internet Transaction Journal" },
        ]},
    })
}

/// One fake Gmail: two pages of search results, one history page, and the metadata for each id.
fn gmail(request: &Request) -> client::FakeResponse {
    let url = request.url();
    let body = if url.contains("/profile") {
        json!({ "emailAddress": "me@gmail.com", "historyId": "500" })
    } else if url.contains("/history") {
        json!({ "history": [{ "messagesAdded": [{ "message": { "id": "m9" } }] }], "historyId": "450" })
    } else if url.contains("/messages?") && url.contains("pageToken=p2") {
        json!({ "messages": [{ "id": "m3" }] })
    } else if url.contains("/messages?") {
        json!({ "messages": [{ "id": "m1" }, { "id": "m2" }], "nextPageToken": "p2" })
    } else if url.contains("/messages/m3") {
        message("m3", "spam@example.com")
    } else {
        let id = url
            .split("/messages/")
            .nth(1)
            .unwrap_or_default()
            .split('?')
            .next()
            .unwrap_or_default();
        message(id, &format!("BCA <{SENDER}>"))
    };
    client::response().json(body)
}

async fn last_run(integration: &Integration) -> laravel::Result<SyncRun> {
    Ok(SyncRun::query()
        .filter(SyncRun::integration_id.eq(integration.id))
        .order_by(SyncRun::id.desc())
        .first()
        .await?
        .unwrap())
}

#[laravel::test(app = with_gmail)]
async fn the_initial_import_stores_matching_mail_across_pages(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*", gmail);
    let integration = integration(None, None).await?;
    let job = || SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Initial,
        scheduled: false,
    };

    app.job(job()).await.assert_succeeded();

    let emails = EmailMessage::query()
        .filter(EmailMessage::integration_id.eq(integration.id))
        .order_by(EmailMessage::gmail_message_id)
        .get()
        .await?;
    assert_eq!(
        emails
            .iter()
            .map(|email| email.gmail_message_id.as_str())
            .collect::<Vec<_>>(),
        ["m1", "m2"]
    );
    assert_eq!(emails[0].sender, SENDER);
    assert_eq!(emails[0].subject, "Internet Transaction Journal");
    assert_eq!(emails[0].received_at, Timestamp::from_millisecond(1_796_344_237_000)?);

    let integration = Integration::find(integration.id).await?.unwrap();
    assert_eq!(integration.history_id.as_deref(), Some("500"));
    assert!(integration.last_synced_at.is_some());
    let run = last_run(&integration).await?;
    assert_eq!(run.status, SyncStatus::Succeeded);
    assert_eq!(run.messages_found, 2);
    assert!(emails.iter().all(|email| email.sync_run_id == Some(run.id)));
    http.assert_sent(|request| request.url().contains("q=from"));

    let fetched = |http: &client::HttpFake| {
        http.sent()
            .iter()
            .filter(|request| request.url().contains("format=metadata"))
            .count()
    };
    let before = fetched(&http);
    app.job(job()).await.assert_succeeded();

    app.assert_database_count("email_messages", 2).await;
    assert_eq!(
        fetched(&http),
        before + 1,
        "only the skipped sender's message is fetched again"
    );
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn incremental_sync_stores_new_mail_and_moves_the_cursor(app: Application) -> laravel::Result<()> {
    let queue = queue::fake().only::<ProcessEmail>();
    let _http = client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*", gmail);
    let integration = integration(Some("400"), None).await?;

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Incremental,
        scheduled: false,
    })
    .await
    .assert_succeeded();

    app.assert_database_has(
        "email_messages",
        json!({ "gmail_message_id": "m9", "status": "pending" }),
    )
    .await;
    let integration = Integration::find(integration.id).await?.unwrap();
    assert_eq!(integration.history_id.as_deref(), Some("450"));
    queue.assert_pushed_times::<ProcessEmail>(1);
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn an_expired_cursor_falls_back_to_a_resync(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*/history*", 404)
        .with("gmail.googleapis.com/*", gmail);
    let last_synced_at = laravel::now().minus(5.days()).timestamp();
    let integration = integration(Some("1"), Some(last_synced_at)).await?;

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Incremental,
        scheduled: false,
    })
    .await
    .assert_succeeded();

    let since = format!("after%3A{}", (last_synced_at - 48.hours()).as_second());
    http.assert_sent(|request| request.url().contains("/messages?") && request.url().contains(&since));
    assert_eq!(last_run(&integration).await?.kind, SyncKind::Resync);
    assert_eq!(
        Integration::find(integration.id).await?.unwrap().history_id.as_deref(),
        Some("500")
    );
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn an_expiring_token_is_refreshed_first(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .prevent_stray_requests()
        .with(
            "oauth2.googleapis.com/token",
            json!({ "access_token": "fresh", "expires_in": 3600 }),
        )
        .with("gmail.googleapis.com/*", gmail);
    let mut integration = integration(Some("400"), None).await?;
    laravel::model::update!(integration {
        token: token(laravel::now().timestamp())
    })
    .await?;

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Incremental,
        scheduled: false,
    })
    .await
    .assert_succeeded();

    http.assert_sent(|request| request.url().contains("/token") && request.data()["refresh_token"] == "refresh-token");
    http.assert_sent(|request| {
        request.url().contains("/history") && request.has_header("authorization", "Bearer fresh")
    });
    let integration = Integration::find(integration.id).await?.unwrap();
    assert_eq!(integration.token.access, "fresh");
    assert_eq!(integration.token.refresh.as_deref(), Some("refresh-token"));
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn a_revoked_grant_marks_the_integration_revoked(app: Application) -> laravel::Result<()> {
    let _http = client::fake().prevent_stray_requests().with(
        "oauth2.googleapis.com/token",
        client::response().status(400).json(json!({ "error": "invalid_grant" })),
    );
    let mut integration = integration(Some("400"), None).await?;
    laravel::model::update!(integration {
        token: token(laravel::now().timestamp())
    })
    .await?;

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Incremental,
        scheduled: false,
    })
    .await
    .assert_failed();

    let integration = Integration::find(integration.id).await?.unwrap();
    assert_eq!(integration.status, IntegrationStatus::Revoked);
    assert_eq!(last_run(&integration).await?.status, SyncStatus::Failed);
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn rate_limits_fail_the_attempt_so_the_job_backs_off(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*/messages?*", 429)
        .with("gmail.googleapis.com/*", gmail);
    let integration = integration(None, None).await?;

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Initial,
        scheduled: false,
    })
    .await
    .assert_failed();

    let run = last_run(&integration).await?;
    assert_eq!(run.status, SyncStatus::Failed);
    assert!(Integration::find(integration.id).await?.unwrap().last_error.is_some());
    app.assert_database_count("email_messages", 0).await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn without_a_sender_nothing_is_fetched(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let integration = integration_without_senders(None, None).await?;

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Initial,
        scheduled: false,
    })
    .await
    .assert_succeeded();

    http.assert_nothing_sent();
    let run = last_run(&integration).await?;
    assert_eq!(run.status, SyncStatus::Failed);
    assert!(run.error.unwrap().contains("No bank sender"));
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn every_sender_is_searched_and_its_mail_tagged_with_its_bank(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*", |request: &Request| {
            if request.url().contains("/messages/m2") {
                client::response().json(message("m2", "Other Bank <alerts@other.test>"))
            } else {
                gmail(request)
            }
        });
    let integration = integration(None, None).await?;
    add_sender(&integration, "other", "alerts@other.test").await?;

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Initial,
        scheduled: false,
    })
    .await
    .assert_succeeded();

    http.assert_sent(|request| request.url().contains("alerts%40other.test") && request.url().contains("+OR+"));
    let emails = EmailMessage::query()
        .filter(EmailMessage::integration_id.eq(integration.id))
        .order_by(EmailMessage::gmail_message_id)
        .get()
        .await?;
    let tagged: Vec<(&str, &str)> = emails
        .iter()
        .map(|email| (email.gmail_message_id.as_str(), email.bank.as_str()))
        .collect();
    assert_eq!(tagged, [("m1", "bca"), ("m2", "other")]);
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn the_schedule_queues_only_active_integrations(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let active = integration(None, None).await?;
    let mut revoked = integration(None, None).await?;
    laravel::model::update!(revoked {
        status: IntegrationStatus::Revoked
    })
    .await?;

    actions::integrations::queue_gmail_syncs().await?;

    queue.assert_pushed_times::<SyncGmail>(1);
    queue.assert_pushed_where::<SyncGmail>(|job| {
        job.integration_id == active.id && job.kind == SyncKind::Incremental && job.scheduled
    });
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn a_new_sync_closes_runs_that_were_cut_off(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*", gmail);
    let integration = integration(Some("400"), None).await?;
    let stuck = create!(SyncRun {
        integration_id: integration.id,
        kind: SyncKind::Incremental,
        started_at: laravel::now().minus(1.hours()).timestamp(),
    })
    .await?;
    let recent = create!(SyncRun {
        integration_id: integration.id,
        kind: SyncKind::Incremental,
        started_at: laravel::now().timestamp(),
    })
    .await?;

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Incremental,
        scheduled: false,
    })
    .await
    .assert_succeeded();

    let stuck = SyncRun::find(stuck.id).await?.unwrap();
    assert_eq!(stuck.status, SyncStatus::Failed);
    assert!(stuck.finished_at.is_some());
    assert_eq!(SyncRun::find(recent.id).await?.unwrap().status, SyncStatus::Running);
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn the_import_searches_the_chosen_period(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*", gmail);
    let mut integration = integration(None, None).await?;
    update!(integration {
        import_period: ImportPeriod::Range,
        import_from: date(2026, 11, 1),
        import_until: date(2026, 11, 30),
    })
    .await?;

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Initial,
        scheduled: false,
    })
    .await
    .assert_succeeded();

    // 1 Nov 00:00 WIB up to, not including, 1 Dec 00:00 WIB.
    http.assert_sent(|request| {
        let url = request.url();
        url.contains("q=from") && url.contains("1793466000") && url.contains("1796058000")
    });
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn a_rolling_period_searches_back_from_now(app: Application) -> laravel::Result<()> {
    let http = client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*", gmail);
    let mut integration = integration(None, None).await?;
    update!(integration {
        import_period: ImportPeriod::Week
    })
    .await?;
    let week_ago = laravel::now().minus(7.days()).timestamp().as_second();

    app.job(SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Initial,
        scheduled: false,
    })
    .await
    .assert_succeeded();

    let query = http
        .sent()
        .iter()
        .map(|request| request.url().to_owned())
        .find(|url| url.contains("q=from"))
        .unwrap();
    let after: i64 = query
        .split("after%3A")
        .nth(1)
        .unwrap()
        .chars()
        .take_while(char::is_ascii_digit)
        .collect::<String>()
        .parse()?;
    assert!(
        (after - week_ago).abs() < 60,
        "searched from {after}, a week ago is {week_ago}"
    );
    assert!(!query.contains("before"));
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn a_scheduled_sync_is_recorded_as_scheduled(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake().only::<ProcessEmail>();
    let _http = client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*", gmail);
    let integration = integration(Some("400"), None).await?;
    let sync = |scheduled| SyncGmail {
        integration_id: integration.id,
        kind: SyncKind::Incremental,
        scheduled,
    };

    app.job(sync(true)).await.assert_succeeded();
    assert!(last_run(&integration).await?.scheduled);

    app.job(sync(false)).await.assert_succeeded();
    assert!(!last_run(&integration).await?.scheduled);
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn a_sync_run_page_lists_the_emails_it_imported(app: Application) -> laravel::Result<()> {
    let integration = integration(None, None).await?;
    let user = User::find(integration.user_id).await?.unwrap();
    let run = |integration: &Integration| {
        create!(SyncRun {
            integration_id: integration.id,
            kind: SyncKind::Initial,
            started_at: laravel::now().timestamp(),
        })
    };
    let email = |run: &SyncRun, id: &str| {
        create!(EmailMessage {
            integration_id: run.integration_id,
            sync_run_id: run.id,
            gmail_message_id: id,
            sender: SENDER,
            bank: "bca",
            subject: "Transfer Notification",
            received_at: laravel::now().timestamp(),
        })
    };
    let this = run(&integration).await?;
    let earlier = run(&integration).await?;
    email(&this, "m1").await?;
    email(&earlier, "m2").await?;
    let url = format!("/integrations/{}/sync-runs/{}", integration.id, this.id);

    app.get(&url)
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("integrations/SyncRun")
        .equals("run.id", this.id)
        .has_count("emails", 1)
        .equals("emails.0.gmail_message_id", "m1");

    let stranger = User::factory().create().await?;
    app.get(&url).acting_as(&stranger).await.assert_not_found();

    let other = Integration::factory().for_(Integration::user, &user).create().await?;
    app.get(format!("/integrations/{}/sync-runs/{}", other.id, this.id))
        .acting_as(&user)
        .await
        .assert_not_found();
    Ok(())
}
