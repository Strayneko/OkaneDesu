use app::actions;
use app::jobs::ProcessEmail;
use app::models::{
    AuditAction, CategorySource, ConditionGroup, EmailMessage, EmailStatus, FinancialAccount, Integration,
    RuleCondition, RuleField, RuleOperator, SyncKind, SyncRun, Transaction, TransactionAudit, TransactionRule,
    TransactionSource, TransactionType, User,
};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::db::Json;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::queue;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn counterparty_contains(value: &str) -> Json<Vec<ConditionGroup>> {
    Json(vec![ConditionGroup {
        conditions: vec![RuleCondition {
            field: RuleField::Counterparty,
            operator: RuleOperator::Contains,
            value: value.to_owned(),
        }],
    }])
}

const SENDER: &str = "bca@example.com";
const SAMPLE: &str = include_str!("fixtures/mybca/va_payment.html");
const REFERENCE: &str = "1234567890123456789012TVA0000000001";
const SIGNED: &str = "mx.google.com; dkim=pass header.i=@example.com header.s=s1; spf=pass";

fn with_gmail() -> Application {
    app::testing::configure()
        .with_envs([
            ("GOOGLE_CLIENT_ID", "client-id"),
            ("GOOGLE_CLIENT_SECRET", "client-secret"),
        ])
        .create()
}

/// 04 Dec 2026 05:38:45 WIB, the sample's transaction date.
fn received_at() -> Timestamp {
    "2026-12-03T22:38:45Z".parse().unwrap()
}

/// A `format=full` Gmail message with a plain and an HTML part.
fn full_message(html: &str, authentication: &str) -> serde_json::Value {
    let encode = |text: &str| URL_SAFE_NO_PAD.encode(text);
    json!({
        "id": "m1",
        "internalDate": "1796337525000",
        "payload": {
            "mimeType": "multipart/alternative",
            "headers": [
                { "name": "From", "value": format!("BCA <{SENDER}>") },
                { "name": "Authentication-Results", "value": authentication },
            ],
            "parts": [
                { "mimeType": "text/plain", "body": { "data": encode("Plain text version") } },
                { "mimeType": "text/html", "body": { "data": encode(html) } },
            ],
        },
    })
}

fn fake_gmail(html: &str, authentication: &str) -> client::HttpFake {
    client::fake()
        .prevent_stray_requests()
        .with("gmail.googleapis.com/*", full_message(html, authentication))
}

async fn pending_email(integration: &Integration, id: &str) -> laravel::Result<EmailMessage> {
    create!(EmailMessage {
        integration_id: integration.id,
        gmail_message_id: id,
        sender: SENDER,
        bank: "bca",
        subject: "Internet Transaction Journal",
        received_at: received_at(),
    })
    .await
}

async fn setup() -> laravel::Result<(User, Integration)> {
    let user = User::factory().create().await?;
    let integration = Integration::factory().for_(Integration::user, &user).create().await?;
    Ok((user, integration))
}

async fn process(app: &Application, email: &EmailMessage) -> laravel::Result<EmailMessage> {
    app.job(ProcessEmail {
        email_message_id: email.id,
    })
    .await
    .assert_succeeded();
    Ok(EmailMessage::find(email.id).await?.unwrap())
}

#[laravel::test(app = with_gmail)]
async fn a_mybca_email_becomes_a_categorized_transaction(app: Application) -> laravel::Result<()> {
    let _http = fake_gmail(SAMPLE, SIGNED);
    let (user, integration) = setup().await?;
    let rule =
        create!(TransactionRule::factory() { user: &user, condition_groups: counterparty_contains("ovo") }).await?;
    let email = pending_email(&integration, "m1").await?;

    let email = process(&app, &email).await?;

    assert_eq!(email.status, EmailStatus::Processed);
    assert_eq!(email.parser.as_deref(), Some("mybca"));
    assert!(email.body.is_none(), "a recorded email's body is not kept");

    let account = FinancialAccount::first_where(FinancialAccount::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(account.account_mask.as_deref(), Some("1234xxxx56"));
    assert_eq!(account.bank.as_deref(), Some("bca"));

    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(transaction.financial_account_id, account.id);
    assert_eq!(transaction.email_message_id, Some(email.id));
    assert_eq!(transaction.amount, "36000".parse()?);
    assert_eq!(transaction.fee, "0".parse()?);
    assert_eq!(transaction.occurred_at, received_at());
    assert_eq!(transaction.bank_reference.as_deref(), Some(REFERENCE));
    assert_eq!(transaction.source, TransactionSource::Email);
    assert_eq!(transaction.category_id, Some(rule.category_id));
    assert_eq!(transaction.category_source, Some(CategorySource::Rule));
    app.assert_database_has(
        "transaction_audits",
        json!({ "transaction_id": transaction.id.to_string(), "action": "created" }),
    )
    .await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn an_existing_account_with_the_same_mask_is_reused(app: Application) -> laravel::Result<()> {
    let _http = fake_gmail(SAMPLE, SIGNED);
    let (user, integration) = setup().await?;
    let account = create!(FinancialAccount::factory() { user: &user, account_mask: "1234xxxx56" }).await?;
    let email = pending_email(&integration, "m1").await?;

    process(&app, &email).await?;

    app.assert_database_count("financial_accounts", 1).await;
    app.assert_database_has(
        "transactions",
        json!({ "financial_account_id": account.id, "bank_reference": REFERENCE }),
    )
    .await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn a_second_email_with_the_same_reference_is_a_duplicate(app: Application) -> laravel::Result<()> {
    let _http = fake_gmail(SAMPLE, SIGNED);
    let (_, integration) = setup().await?;
    let first = pending_email(&integration, "m1").await?;
    let second = pending_email(&integration, "m2").await?;

    process(&app, &first).await?;
    let second = process(&app, &second).await?;

    assert_eq!(second.status, EmailStatus::Duplicate);
    app.assert_database_count("transactions", 1).await;

    let again = process(&app, &first).await?;
    assert_eq!(
        again.status,
        EmailStatus::Processed,
        "a processed email is not processed twice"
    );
    app.assert_database_count("transactions", 1).await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn a_changed_amount_for_a_known_reference_goes_to_review(app: Application) -> laravel::Result<()> {
    let (user, integration) = setup().await?;
    let first = pending_email(&integration, "m1").await?;
    let corrected = pending_email(&integration, "m2").await?;

    let http = fake_gmail(SAMPLE, SIGNED);
    process(&app, &first).await?;
    drop(http);
    let _http = fake_gmail(&SAMPLE.replace("IDR 36,000.00", "IDR 46,000.00"), SIGNED);
    let corrected = process(&app, &corrected).await?;

    assert_eq!(corrected.status, EmailStatus::NeedsReview);
    assert!(corrected.error.as_deref().unwrap_or_default().contains(REFERENCE));
    assert!(corrected.body.is_some(), "the body is kept for review");
    assert!(corrected.body_purge_at.is_some());

    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(transaction.amount, "36000".parse()?, "the original is not overwritten");
    app.assert_database_count("transactions", 1).await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn mail_without_a_dkim_pass_from_the_sender_domain_goes_to_review(app: Application) -> laravel::Result<()> {
    let (_, integration) = setup().await?;

    for authentication in [
        "mx.google.com; dkim=fail header.i=@example.com",
        "mx.google.com; dkim=pass header.i=@evil.test",
    ] {
        let _http = fake_gmail(SAMPLE, authentication);
        let email = pending_email(&integration, authentication).await?;
        let email = process(&app, &email).await?;
        assert_eq!(email.status, EmailStatus::NeedsReview, "{authentication}");
    }

    app.assert_database_count("transactions", 0).await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn failed_transactions_are_ignored(app: Application) -> laravel::Result<()> {
    let _http = fake_gmail(
        &SAMPLE.replace("<span>Successful</span>", "<span>Failed</span>"),
        SIGNED,
    );
    let (_, integration) = setup().await?;
    let failed = pending_email(&integration, "m1").await?;

    assert_eq!(process(&app, &failed).await?.status, EmailStatus::Ignored);
    app.assert_database_count("transactions", 0).await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn an_email_from_an_unknown_bank_goes_to_review(app: Application) -> laravel::Result<()> {
    let http = client::fake().prevent_stray_requests();
    let (_, integration) = setup().await?;
    let mut email = pending_email(&integration, "m1").await?;
    update!(email { bank: "gone" }).await?;

    let email = process(&app, &email).await?;

    assert_eq!(email.status, EmailStatus::NeedsReview);
    assert!(email.error.unwrap().contains("\"gone\""));
    http.assert_nothing_sent();
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn accounts_are_matched_per_bank(app: Application) -> laravel::Result<()> {
    let _http = fake_gmail(SAMPLE, SIGNED);
    let (user, integration) = setup().await?;
    let other_bank =
        create!(FinancialAccount::factory() { user: &user, bank: "bri", account_mask: "1234xxxx56" }).await?;
    let email = pending_email(&integration, "m1").await?;

    process(&app, &email).await?;

    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_ne!(transaction.financial_account_id, other_bank.id);
    app.assert_database_has(
        "financial_accounts",
        json!({ "id": transaction.financial_account_id, "bank": "bca", "name": "BCA 1234xxxx56" }),
    )
    .await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn a_finished_sync_queues_the_pending_emails(_app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let (_, integration) = setup().await?;
    let pending = pending_email(&integration, "m1").await?;
    let mut done = pending_email(&integration, "m2").await?;
    actions::ingestion::settle_email(&mut done, EmailStatus::Processed, None, None).await?;

    actions::ingestion::queue_pending_emails(integration.id).await?;

    queue.assert_pushed_times::<ProcessEmail>(1);
    queue.assert_pushed_where::<ProcessEmail>(|job| job.email_message_id == pending.id);
    Ok(())
}

async fn email_with_status(integration: &Integration, id: &str, status: EmailStatus) -> laravel::Result<EmailMessage> {
    let mut email = pending_email(integration, id).await?;
    actions::ingestion::settle_email(
        &mut email,
        status,
        Some("Unknown transfer type".to_owned()),
        Some(SAMPLE),
    )
    .await?;
    Ok(email)
}

#[laravel::test(app = with_gmail)]
async fn the_review_queue_lists_only_the_users_emails_needing_review(app: Application) -> laravel::Result<()> {
    let (user, integration) = setup().await?;
    email_with_status(&integration, "m1", EmailStatus::NeedsReview).await?;
    email_with_status(&integration, "m2", EmailStatus::Failed).await?;
    email_with_status(&integration, "m3", EmailStatus::Processed).await?;
    let (_, other) = setup().await?;
    email_with_status(&other, "m4", EmailStatus::NeedsReview).await?;

    app.get("/email-messages")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("email_messages/Index")
        .has_count("emails.data", 2)
        .equals("emails.data.0.gmail_message_id", "m2")
        .equals("emails.data.0.draft.account_mask", "1234xxxx56")
        .equals("mailboxes", json!({ integration.id.to_string(): integration.email }));
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn reprocessing_sends_the_email_back_to_the_parser(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let (user, integration) = setup().await?;
    let email = email_with_status(&integration, "m1", EmailStatus::NeedsReview).await?;

    app.post(format!("/email-messages/{}/reprocessings", email.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/email-messages");

    let email = EmailMessage::find(email.id).await?.unwrap();
    assert_eq!(email.status, EmailStatus::Pending);
    assert_eq!(email.error, None);
    queue.assert_pushed_where::<ProcessEmail>(|job| job.email_message_id == email.id);
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn an_email_can_be_recorded_by_hand_and_is_marked_processed(app: Application) -> laravel::Result<()> {
    let (user, integration) = setup().await?;
    let account = FinancialAccount::factory()
        .for_(FinancialAccount::user, &user)
        .create()
        .await?;
    let email = email_with_status(&integration, "m1", EmailStatus::NeedsReview).await?;
    let form = |account: &FinancialAccount| {
        [
            ("financial_account_id", account.id.to_string()),
            ("kind", "transfer".to_owned()),
            ("amount", "36000".to_owned()),
            ("description", "Transfer to SEABANK".to_owned()),
            ("occurred_at", "2026-12-04T05:38:45".to_owned()),
            ("status", "confirmed".to_owned()),
        ]
    };
    let url = format!("/email-messages/{}/transactions", email.id);

    let stranger = User::factory().create().await?;
    let strangers_account = FinancialAccount::factory()
        .for_(FinancialAccount::user, &stranger)
        .create()
        .await?;
    app.post(&url)
        .acting_as(&stranger)
        .form(form(&strangers_account))
        .await
        .assert_not_found();

    app.post(&url)
        .acting_as(&user)
        .form(form(&account))
        .await
        .assert_redirect_to("/email-messages");

    let email = EmailMessage::find(email.id).await?.unwrap();
    assert_eq!(email.status, EmailStatus::Processed);
    assert!(email.body.is_none());
    let transaction = Transaction::first_where(Transaction::email_message_id.eq(email.id))
        .await?
        .unwrap();
    assert_eq!(transaction.kind, TransactionType::Transfer);
    assert_eq!(transaction.description, "Transfer to SEABANK");
    assert_eq!(transaction.source, TransactionSource::Manual);
    assert_eq!(transaction.occurred_at, received_at());
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn an_email_recorded_by_hand_converts_a_transfer_to_another_currency(app: Application) -> laravel::Result<()> {
    let (user, integration) = setup().await?;
    let account = create!(FinancialAccount::factory() { user: &user, currency: "IDR" }).await?;
    let dollars = create!(FinancialAccount::factory() { user: &user, currency: "USD" }).await?;
    let email = email_with_status(&integration, "m1", EmailStatus::NeedsReview).await?;
    let http = client::fake()
        .with(
            "rates.test/v1/currencies",
            json!({ "IDR": "Indonesian Rupiah", "USD": "United States Dollar" }),
        )
        .with(
            "rates.test/v1/2026-12-04?base=IDR&symbols=USD",
            json!({ "date": "2026-12-04", "rates": { "USD": 0.0000625 } }),
        );

    app.post(format!("/email-messages/{}/transactions", email.id))
        .acting_as(&user)
        .form([
            ("financial_account_id", account.id.to_string()),
            ("transfer_account_id", dollars.id.to_string()),
            ("kind", "transfer".to_owned()),
            ("amount", "1600000".to_owned()),
            ("description", "Top up".to_owned()),
            ("occurred_at", "2026-12-04T05:38:45".to_owned()),
            ("status", "confirmed".to_owned()),
        ])
        .await
        .assert_redirect_to("/email-messages");

    http.assert_sent_count(2);
    let transaction = Transaction::first_where(Transaction::email_message_id.eq(email.id))
        .await?
        .unwrap();
    assert_eq!(transaction.transfer_amount, Some("100".parse()?));

    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn chosen_or_all_review_emails_can_be_reprocessed_at_once(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let (user, integration) = setup().await?;
    let first = email_with_status(&integration, "m1", EmailStatus::NeedsReview).await?;
    let second = email_with_status(&integration, "m2", EmailStatus::Failed).await?;
    let processed = email_with_status(&integration, "m3", EmailStatus::Processed).await?;
    let (_, other) = setup().await?;
    let strangers = email_with_status(&other, "m4", EmailStatus::NeedsReview).await?;
    let status =
        async |email: &EmailMessage| Ok::<_, laravel::Error>(EmailMessage::find(email.id).await?.unwrap().status);

    app.post("/email-reprocessings")
        .acting_as(&user)
        .form([("ids[]", first.id.to_string()), ("ids[]", strangers.id.to_string())])
        .await
        .assert_redirect_to("/email-messages");
    assert_eq!(status(&first).await?, EmailStatus::Pending);
    assert_eq!(status(&second).await?, EmailStatus::Failed);
    assert_eq!(status(&strangers).await?, EmailStatus::NeedsReview);

    app.post("/email-reprocessings")
        .acting_as(&user)
        .form([("all", "1")])
        .await
        .assert_redirect_to("/email-messages");
    assert_eq!(status(&second).await?, EmailStatus::Pending);
    assert_eq!(status(&processed).await?, EmailStatus::Processed);
    assert_eq!(status(&strangers).await?, EmailStatus::NeedsReview);
    queue.assert_pushed_times::<ProcessEmail>(2);
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn dismissing_ignores_the_email_and_drops_its_body(app: Application) -> laravel::Result<()> {
    let (user, integration) = setup().await?;
    let email = email_with_status(&integration, "m1", EmailStatus::NeedsReview).await?;

    app.post(format!("/email-messages/{}/dismissals", email.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/email-messages");

    let email = EmailMessage::find(email.id).await?.unwrap();
    assert_eq!(email.status, EmailStatus::Ignored);
    assert!(email.body.is_none());
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn another_users_email_cannot_be_reprocessed_or_dismissed(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, other) = setup().await?;
    let email = email_with_status(&other, "m1", EmailStatus::NeedsReview).await?;

    for action in ["reprocessings", "dismissals"] {
        app.post(format!("/email-messages/{}/{action}", email.id))
            .acting_as(&user)
            .await
            .assert_not_found();
    }

    let email = EmailMessage::find(email.id).await?.unwrap();
    assert_eq!(email.status, EmailStatus::NeedsReview);
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn the_daily_cleanup_purges_expired_bodies_and_old_sync_runs(app: Application) -> laravel::Result<()> {
    let (_, integration) = setup().await?;
    let expired = email_with_status(&integration, "m1", EmailStatus::NeedsReview).await?;
    let kept = email_with_status(&integration, "m2", EmailStatus::NeedsReview).await?;
    laravel::model::update!(EmailMessage::query().filter(EmailMessage::id.eq(expired.id)) {
        body_purge_at: laravel::now().minus(1.days()).timestamp(),
    })
    .await?;
    for days in [31, 1] {
        create!(SyncRun {
            integration_id: integration.id,
            kind: SyncKind::Incremental,
            started_at: laravel::now().minus(days.days()).timestamp(),
        })
        .await?;
    }

    actions::ingestion::purge_expired_email_bodies().await?;
    actions::ingestion::prune_old_sync_runs().await?;

    assert!(EmailMessage::find(expired.id).await?.unwrap().body.is_none());
    assert!(EmailMessage::find(kept.id).await?.unwrap().body.is_some());
    app.assert_database_count("sync_runs", 1).await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn a_second_job_for_a_recorded_email_keeps_it_processed(app: Application) -> laravel::Result<()> {
    let _http = fake_gmail(SAMPLE, SIGNED);
    let (_, integration) = setup().await?;
    let email = pending_email(&integration, "m1").await?;
    process(&app, &email).await?;

    // The second job loaded the email while it was still pending.
    laravel::model::update!(EmailMessage::query().filter(EmailMessage::id.eq(email.id)) {
        status: EmailStatus::Pending,
    })
    .await?;
    let email = process(&app, &email).await?;

    assert_eq!(email.status, EmailStatus::Processed);
    app.assert_database_count("transactions", 1).await;
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn an_email_whose_processing_gave_up_shows_as_failed(_app: Application) -> laravel::Result<()> {
    let (_, integration) = setup().await?;
    let pending = pending_email(&integration, "m1").await?;
    let mut processed = pending_email(&integration, "m2").await?;
    actions::ingestion::settle_email(&mut processed, EmailStatus::Processed, None, None).await?;
    let error = laravel::Error::msg("Gmail is unavailable");

    actions::ingestion::fail_email_processing(pending.clone(), &error).await?;
    actions::ingestion::fail_email_processing(processed.clone(), &error).await?;

    let pending = EmailMessage::find(pending.id).await?.unwrap();
    assert_eq!(pending.status, EmailStatus::Failed);
    assert_eq!(pending.error.as_deref(), Some("Gmail is unavailable"));
    let processed = EmailMessage::find(processed.id).await?.unwrap();
    assert_eq!(
        processed.status,
        EmailStatus::Processed,
        "a recorded email is not marked failed"
    );
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn an_email_for_a_hand_entered_transaction_links_to_it(app: Application) -> laravel::Result<()> {
    let _http = fake_gmail(SAMPLE, SIGNED);
    let (user, integration) = setup().await?;
    let account = create!(FinancialAccount::factory() { user: &user, account_mask: "1234xxxx56" }).await?;
    // Entered by hand later the same day, at a rounded time.
    let manual = create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        kind: TransactionType::Transfer,
        amount: "36000".parse::<laravel::numeric::Decimal>()?,
        occurred_at: received_at() + 3.hours(),
    })
    .await?;
    // A different amount is a different transaction.
    create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        kind: TransactionType::Transfer,
        amount: "36500".parse::<laravel::numeric::Decimal>()?,
        occurred_at: received_at(),
    })
    .await?;
    let email = pending_email(&integration, "m1").await?;

    let email = process(&app, &email).await?;

    assert_eq!(email.status, EmailStatus::Duplicate);
    app.assert_database_count("transactions", 2).await;
    let manual = Transaction::find(manual.id).await?.unwrap();
    assert_eq!(manual.bank_reference.as_deref(), Some(REFERENCE));
    assert_eq!(manual.email_message_id, Some(email.id));
    assert_eq!(manual.source, TransactionSource::Manual);
    let audit = TransactionAudit::first_where(TransactionAudit::transaction_id.eq(manual.id))
        .await?
        .unwrap();
    assert_eq!(audit.action, AuditAction::Updated);
    Ok(())
}

#[laravel::test(app = with_gmail)]
async fn the_review_queue_loads_ten_at_a_time(app: Application) -> laravel::Result<()> {
    let (user, integration) = setup().await?;
    for index in 0..12 {
        email_with_status(&integration, &format!("m{index}"), EmailStatus::NeedsReview).await?;
    }

    let next = std::cell::RefCell::new(String::new());
    app.get("/email-messages")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("emails.data", 10)
        .satisfies("emails.next_page_url", |url: String| {
            *next.borrow_mut() = url;
            true
        });

    let path = next.into_inner();
    let path = &path[path.find("/email-messages").unwrap()..];
    app.get(path)
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("emails.data", 2)
        .equals("emails.next_page_url", serde_json::Value::Null);
    Ok(())
}
