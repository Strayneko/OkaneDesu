use app::actions::exchange_rates::UNAVAILABLE_KEY;
use app::models::{
    AuditAction, Category, CategorySource, ConditionGroup, ExchangeRate, FinancialAccount, RuleCondition, RuleField,
    RuleOperator, Transaction, TransactionAudit, TransactionRule, TransactionSource, TransactionType, User,
};
use laravel::cache;
use laravel::db::Json;
use laravel::http::client;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::civil::Date;
use serde_json::json;

fn counterparty_contains(value: &str) -> Json<Vec<ConditionGroup>> {
    Json(vec![ConditionGroup {
        conditions: vec![RuleCondition {
            field: RuleField::Counterparty,
            operator: RuleOperator::Contains,
            value: value.to_owned(),
        }],
    }])
}

async fn user_with_account() -> laravel::Result<(User, FinancialAccount)> {
    let user = User::factory().create().await?;
    let account = FinancialAccount::factory()
        .for_(FinancialAccount::user, &user)
        .create()
        .await?;

    Ok((user, account))
}

fn form<'a>(account: &'a str, extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut fields = vec![
        ("financial_account_id", account),
        ("kind", "expense"),
        ("amount", "25000"),
        ("fee", ""),
        ("description", "QRIS payment"),
        ("counterparty", "Indomaret Sudirman"),
        ("occurred_at", "2026-12-04T10:30"),
        ("status", "confirmed"),
        ("category_id", ""),
        ("transfer_account_id", ""),
    ];
    for (key, value) in extra {
        fields.retain(|(existing, _)| existing != key);
        fields.push((key, value));
    }
    fields
}

async fn audits(transaction_id: laravel::str::Uuid) -> laravel::Result<Vec<TransactionAudit>> {
    TransactionAudit::query()
        .filter(TransactionAudit::transaction_id.eq(transaction_id))
        .order_by(TransactionAudit::id)
        .get()
        .await
}

#[laravel::test]
async fn guests_cannot_see_transactions(app: Application) {
    app.get("/transactions").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_record_a_manual_transaction(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let account_id = account.id.to_string();
    let category_id = category.id.to_string();

    app.post("/transactions")
        .acting_as(&user)
        .form(form(&account_id, &[("category_id", &category_id), ("fee", "1000")]))
        .await
        .assert_redirect_to("/transactions");

    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(transaction.amount.to_string(), "25000.00");
    assert_eq!(transaction.fee.to_string(), "1000.00");
    assert_eq!(transaction.currency, account.currency);
    assert_eq!(transaction.category_id, Some(category.id));
    assert_eq!(transaction.category_source, Some(CategorySource::Manual));
    // 10:30 WIB is 03:30 UTC.
    assert_eq!(transaction.occurred_at.to_string(), "2026-12-04T03:30:00Z");

    let audits = audits(transaction.id).await?;
    assert_eq!(audits.len(), 1);
    assert_eq!(audits[0].action, AuditAction::Created);
    assert_eq!(audits[0].changes["description"], "QRIS payment");

    Ok(())
}

#[laravel::test]
async fn a_transaction_needs_a_positive_amount_and_the_users_own_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let (_, foreign_account) = user_with_account().await?;
    let foreign_id = foreign_account.id.to_string();

    app.post("/transactions")
        .acting_as(&user)
        .form(form(&foreign_id, &[("amount", "0")]))
        .await
        .assert_invalid(&["financial_account_id", "amount"]);
    let (owner, account) = user_with_account().await?;
    let account_id = account.id.to_string();
    app.post("/transactions")
        .acting_as(&owner)
        .form(form(&account_id, &[("amount", "1000000000000000")]))
        .await
        .assert_invalid(&["amount"]);

    assert_eq!(Transaction::query().count().await?, 0);

    Ok(())
}

#[laravel::test]
async fn the_first_matching_rule_by_priority_categorizes(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let groceries = create!(Category::factory() { user: &user }).await?;
    let shopping = create!(Category::factory() { user: &user }).await?;
    let ignored = create!(Category::factory() { user: &user }).await?;

    create!(TransactionRule::factory() { user: &user, category: &ignored, priority: 1, condition_groups: counterparty_contains("indomaret"), active: false })
        .await?;
    create!(TransactionRule::factory() {
        user: &user,
        category: &ignored,
        priority: 2,
        condition_groups: counterparty_contains("indomaret"),
        transaction_type: TransactionType::Income,
    })
    .await?;
    create!(TransactionRule::factory() { user: &user, category: &shopping, priority: 20, condition_groups: counterparty_contains("indo") }).await?;
    create!(TransactionRule::factory() { user: &user, category: &groceries, priority: 10, condition_groups: counterparty_contains("INDOMARET  sudirman") })
        .await?;

    let account_id = account.id.to_string();
    app.post("/transactions")
        .acting_as(&user)
        .form(form(&account_id, &[]))
        .await
        .assert_redirect_to("/transactions");

    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(transaction.category_id, Some(groceries.id));
    assert_eq!(transaction.category_source, Some(CategorySource::Rule));

    Ok(())
}

#[laravel::test]
async fn updating_audits_only_the_changed_columns(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let transaction = create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        category_id: category.id,
        category_source: CategorySource::Rule,
        amount: "25000".parse::<laravel::numeric::Decimal>().unwrap(),
        description: "QRIS payment",
        counterparty: "Indomaret Sudirman",
        occurred_at: "2026-12-04T03:30:00Z".parse::<laravel::time::Timestamp>().unwrap(),
    })
    .await?;
    let (account_id, category_id) = (account.id.to_string(), category.id.to_string());

    app.put(format!("/transactions/{}", transaction.id))
        .acting_as(&user)
        .form(form(&account_id, &[("amount", "30000"), ("category_id", &category_id)]))
        .await
        .assert_redirect_to("/transactions");

    let updated = Transaction::find_or_fail(transaction.id).await?;
    assert_eq!(updated.amount.to_string(), "30000.00");
    assert_eq!(updated.category_source, Some(CategorySource::Rule));

    let audits = audits(transaction.id).await?;
    assert_eq!(audits.len(), 1);
    assert_eq!(audits[0].action, AuditAction::Updated);
    assert_eq!(
        audits[0].changes,
        json!({ "amount": { "from": "25000.00", "to": "30000.00" } })
    );

    Ok(())
}

#[laravel::test]
async fn moving_to_another_account_takes_its_currency(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let dollars = create!(FinancialAccount::factory() { user: &user, currency: "USD" }).await?;
    let transaction = create!(Transaction::factory() { user: &user, financial_account: &account }).await?;
    let dollars_id = dollars.id.to_string();

    app.put(format!("/transactions/{}?page=2&kind=expense", transaction.id))
        .acting_as(&user)
        .form(form(&dollars_id, &[]))
        .await
        .assert_redirect_to("/transactions?page=2&kind=expense");

    let updated = Transaction::find_or_fail(transaction.id).await?;
    assert_eq!(updated.financial_account_id, dollars.id);
    assert_eq!(updated.currency, "USD");

    Ok(())
}

#[laravel::test]
async fn deleting_keeps_an_audit_of_the_transaction(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let transaction = create!(Transaction::factory() { user: &user, financial_account: &account }).await?;

    app.delete(format!("/transactions/{}", transaction.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/transactions");

    app.assert_model_missing(&transaction).await;
    let audits = audits(transaction.id).await?;
    assert_eq!(audits.len(), 1);
    assert_eq!(audits[0].action, AuditAction::Deleted);

    Ok(())
}

#[laravel::test]
async fn other_users_transactions_are_not_found(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let (owner, owner_account) = user_with_account().await?;
    let transaction = create!(Transaction::factory() { user: &owner, financial_account: &owner_account }).await?;
    let url = format!("/transactions/{}", transaction.id);
    let account_id = account.id.to_string();

    app.get(format!("{url}/edit")).acting_as(&user).await.assert_not_found();
    app.put(&url)
        .acting_as(&user)
        .form(form(&account_id, &[]))
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();

    app.assert_model_exists(&transaction).await;

    Ok(())
}

#[laravel::test]
async fn the_list_is_scoped_filtered_and_paginated(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let (stranger, stranger_account) = user_with_account().await?;
    let at = |value: &str| value.parse::<laravel::time::Timestamp>().unwrap();
    let salary = create!(Category::factory() { user: &user }).await?;

    create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        category_id: salary.id,
        description: "Gaji Desember",
        kind: TransactionType::Income,
        occurred_at: at("2026-12-01T02:00:00Z"),
    })
    .await?;
    create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        description: "Kopi",
        counterparty: "Kopi Kenangan",
        occurred_at: at("2026-11-30T18:00:00Z"),
    })
    .await?;
    create!(Transaction::factory() { user: &stranger, financial_account: &stranger_account, description: "Kopi" })
        .await?;

    app.get("/transactions")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("transactions/Index")
        .equals("transactions.total", 2);

    app.get("/transactions?search=kenangan")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("transactions.data", 1)
        .equals("transactions.data.0.description", "Kopi");

    app.get(&format!("/transactions?category={}", salary.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("transactions.data", 1)
        .equals("transactions.data.0.description", "Gaji Desember");
    app.get("/transactions?category=0")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("transactions.data", 1)
        .equals("transactions.data.0.description", "Kopi");

    app.get("/transactions?kind=income&kind_typo=1")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("transactions.data", 1)
        .equals("transactions.data.0.description", "Gaji Desember");

    // 2026-11-30T18:00Z is already 1 December in WIB.
    app.get("/transactions?from=2026-12-01&to=2026-12-01")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("transactions.data", 2);

    for _ in 0..25 {
        create!(Transaction::factory() { user: &user, financial_account: &account }).await?;
    }
    app.get("/transactions?page=2")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("transactions.current_page", 2)
        .has_count("transactions.data", 2);

    app.get("/transactions?from=2020-01-01&to=2030-12-31&search=&account=&kind=expense")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals(
            "transactions.next_page_url",
            "http://localhost/transactions?from=2020-01-01&to=2030-12-31&kind=expense&page=2",
        );

    Ok(())
}

#[laravel::test]
async fn a_transfer_can_land_in_another_own_account(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let savings = create!(FinancialAccount::factory() { user: &user, currency: &account.currency }).await?;
    let (account_id, savings_id) = (account.id.to_string(), savings.id.to_string());

    app.post("/transactions")
        .acting_as(&user)
        .form(form(
            &account_id,
            &[("kind", "transfer"), ("transfer_account_id", &savings_id)],
        ))
        .await
        .assert_redirect_to("/transactions");

    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(transaction.transfer_account_id, Some(savings.id));

    let balances = app::actions::financial_accounts::calculate_account_balances(&user).await?;
    let landed = balances.iter().find(|balance| balance.id == savings.id).unwrap();
    assert_eq!(landed.calculated, savings.opening_balance + "25000".parse::<Decimal>()?);

    Ok(())
}

async fn rupiah_to_dollar(rated_on: &str, rate: &str) -> laravel::Result<ExchangeRate> {
    create!(ExchangeRate {
        base: "IDR",
        quote: "USD",
        rate: rate.parse::<Decimal>().unwrap(),
        rated_on: rated_on.parse::<Date>().unwrap(),
    })
    .await
}

fn published() -> serde_json::Value {
    json!({ "IDR": "Indonesian Rupiah", "JPY": "Japanese Yen", "USD": "United States Dollar" })
}

async fn user_with_rupiah_and_dollars() -> laravel::Result<(User, FinancialAccount, FinancialAccount)> {
    let (user, account) = user_with_account().await?;
    let dollars = create!(FinancialAccount::factory() { user: &user, currency: "USD" }).await?;
    Ok((user, account, dollars))
}

#[laravel::test]
async fn a_transfer_to_another_currency_converts_at_that_days_rate(app: Application) -> laravel::Result<()> {
    let (user, account, dollars) = user_with_rupiah_and_dollars().await?;
    let (account_id, dollars_id) = (account.id.to_string(), dollars.id.to_string());
    // Stored for the day before; a later day's rate must not be used.
    rupiah_to_dollar("2026-12-03", "0.0000625").await?;
    rupiah_to_dollar("2026-12-05", "0.0001").await?;
    let http = client::fake();

    app.post("/transactions")
        .acting_as(&user)
        .form(form(
            &account_id,
            &[
                ("kind", "transfer"),
                ("transfer_account_id", &dollars_id),
                ("amount", "1600000"),
            ],
        ))
        .await
        .assert_redirect_to("/transactions");

    http.assert_sent_count(0);
    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(transaction.currency, account.currency);
    assert_eq!(transaction.transfer_amount, Some("100".parse()?));
    let balances = app::actions::financial_accounts::calculate_account_balances(&user).await?;
    let landed = balances.iter().find(|balance| balance.id == dollars.id).unwrap();
    assert_eq!(landed.calculated, dollars.opening_balance + "100".parse::<Decimal>()?);

    Ok(())
}

#[laravel::test]
async fn a_missing_or_stale_rate_is_fetched_for_that_day(app: Application) -> laravel::Result<()> {
    let (user, account, dollars) = user_with_rupiah_and_dollars().await?;
    let (account_id, dollars_id) = (account.id.to_string(), dollars.id.to_string());
    let transfer = form(
        &account_id,
        &[
            ("kind", "transfer"),
            ("transfer_account_id", &dollars_id),
            ("amount", "1600000"),
        ],
    );
    // Too old to stand in for 4 December.
    rupiah_to_dollar("2026-11-01", "0.0001").await?;

    let http = client::fake()
        .with("rates.test/v1/currencies", published())
        .with("rates.test/v1/2026-12-04?base=IDR&symbols=USD", 404);
    for _ in 0..2 {
        app.post("/transactions")
            .acting_as(&user)
            .form(transfer.clone())
            .await
            .assert_invalid(&["transfer_account_id"]);
    }
    // The failure is remembered, so the second save doesn't ask again during the outage.
    http.assert_sent_count(2);
    drop(http);
    cache::forget(UNAVAILABLE_KEY).await?;

    let http = client::fake().with(
        "rates.test/v1/2026-12-04?base=IDR&symbols=USD",
        json!({ "date": "2026-12-04", "rates": { "USD": 0.0000625 } }),
    );
    app.post("/transactions")
        .acting_as(&user)
        .form(transfer)
        .await
        .assert_redirect_to("/transactions");

    http.assert_sent_count(1);
    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(transaction.transfer_amount, Some("100".parse()?));
    app.assert_database_count("exchange_rates", 2).await;

    Ok(())
}

#[laravel::test]
async fn an_unpublished_currency_is_refused_without_asking_for_its_rate(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let dong = create!(FinancialAccount::factory() { user: &user, currency: "VND" }).await?;
    let (account_id, dong_id) = (account.id.to_string(), dong.id.to_string());
    let http = client::fake().with("rates.test/v1/currencies", published());

    app.post("/transactions")
        .acting_as(&user)
        .form(form(
            &account_id,
            &[("kind", "transfer"), ("transfer_account_id", &dong_id)],
        ))
        .await
        .assert_invalid(&["transfer_account_id"]);

    http.assert_sent_count(1);

    Ok(())
}

#[laravel::test]
async fn rate_lookups_are_limited_per_person(app: Application) -> laravel::Result<()> {
    let (user, account, dollars) = user_with_rupiah_and_dollars().await?;
    let (account_id, dollars_id) = (account.id.to_string(), dollars.id.to_string());
    // Answers with a day too old to use, so every save looks the rate up again.
    let http = client::fake().with("rates.test/v1/currencies", published()).with(
        "rates.test/v1/2026-12-04?base=IDR&symbols=USD",
        json!({ "date": "2020-01-01", "rates": { "USD": 0.0001 } }),
    );

    for _ in 0..31 {
        app.post("/transactions")
            .acting_as(&user)
            .form(form(
                &account_id,
                &[("kind", "transfer"), ("transfer_account_id", &dollars_id)],
            ))
            .await
            .assert_invalid(&["transfer_account_id"]);
    }

    // The currency list once, then 30 lookups; the 31st is refused without a request.
    http.assert_sent_count(31);

    Ok(())
}

fn without_rates_api() -> Application {
    app::testing::configure().with_env("CURRENCY_RATE_API", "").create()
}

#[laravel::test(app = without_rates_api)]
async fn without_a_rates_api_transfers_must_share_a_currency(app: Application) -> laravel::Result<()> {
    let (user, account, dollars) = user_with_rupiah_and_dollars().await?;
    let (account_id, dollars_id) = (account.id.to_string(), dollars.id.to_string());
    let http = client::fake();

    app.post("/transactions")
        .acting_as(&user)
        .form(form(
            &account_id,
            &[("kind", "transfer"), ("transfer_account_id", &dollars_id)],
        ))
        .await
        .assert_invalid(&["transfer_account_id"]);

    http.assert_sent_count(0);

    Ok(())
}

#[laravel::test]
async fn the_demo_only_converts_at_stored_rates(app: Application) -> laravel::Result<()> {
    let demo = create!(User::factory() { email: "demo@example.test" }).await?;
    let account = create!(FinancialAccount::factory() { user: &demo, currency: "IDR" }).await?;
    let dollars = create!(FinancialAccount::factory() { user: &demo, currency: "USD" }).await?;
    let (account_id, dollars_id) = (account.id.to_string(), dollars.id.to_string());
    let transfer = form(
        &account_id,
        &[
            ("kind", "transfer"),
            ("transfer_account_id", &dollars_id),
            ("amount", "1600000"),
        ],
    );
    let http = client::fake();

    app.post("/transactions")
        .acting_as(&demo)
        .form(transfer.clone())
        .await
        .assert_invalid(&["transfer_account_id"]);
    http.assert_sent_count(0);

    rupiah_to_dollar("2026-12-03", "0.0000625").await?;
    app.post("/transactions")
        .acting_as(&demo)
        .form(transfer)
        .await
        .assert_redirect_to("/transactions");

    Ok(())
}

#[laravel::test]
async fn a_converted_amount_must_be_neither_nothing_nor_too_large(app: Application) -> laravel::Result<()> {
    let (user, account, dollars) = user_with_rupiah_and_dollars().await?;
    let (account_id, dollars_id) = (account.id.to_string(), dollars.id.to_string());
    let rupiah = create!(FinancialAccount::factory() { user: &user, currency: "IDR" }).await?;
    let rupiah_id = rupiah.id.to_string();
    rupiah_to_dollar("2026-12-03", "0.0000625").await?;
    create!(ExchangeRate {
        base: "USD",
        quote: "IDR",
        rate: "16000".parse::<Decimal>()?,
        rated_on: "2026-12-03".parse::<Date>()?,
    })
    .await?;

    for (from, to, amount) in [
        (&account_id, &dollars_id, "50"),
        (&dollars_id, &rupiah_id, "9000000000000"),
    ] {
        app.post("/transactions")
            .acting_as(&user)
            .form(form(
                from,
                &[("kind", "transfer"), ("transfer_account_id", to), ("amount", amount)],
            ))
            .await
            .assert_invalid(&["amount"]);
    }
    assert!(
        Transaction::first_where(Transaction::user_id.eq(user.id))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn whole_unit_currencies_round_to_whole_units(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let yen = create!(FinancialAccount::factory() { user: &user, currency: "JPY" }).await?;
    let (account_id, yen_id) = (account.id.to_string(), yen.id.to_string());
    create!(ExchangeRate {
        base: "IDR",
        quote: "JPY",
        rate: "0.0087496".parse::<Decimal>()?,
        rated_on: "2026-12-04".parse::<Date>()?,
    })
    .await?;

    app.post("/transactions")
        .acting_as(&user)
        .form(form(
            &account_id,
            &[
                ("kind", "transfer"),
                ("transfer_account_id", &yen_id),
                ("amount", "1000000"),
            ],
        ))
        .await
        .assert_redirect_to("/transactions");

    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(
        transaction.transfer_amount.map(|amount| amount.to_string()),
        Some("8750.00".into())
    );

    Ok(())
}

#[laravel::test]
async fn editing_a_transfer_keeps_its_converted_amount_unless_the_money_changes(
    app: Application,
) -> laravel::Result<()> {
    let (user, account, dollars) = user_with_rupiah_and_dollars().await?;
    let (account_id, dollars_id) = (account.id.to_string(), dollars.id.to_string());
    rupiah_to_dollar("2026-12-03", "0.0000625").await?;
    let fields = [
        ("kind", "transfer"),
        ("transfer_account_id", dollars_id.as_str()),
        ("amount", "1600000"),
    ];
    app.post("/transactions")
        .acting_as(&user)
        .form(form(&account_id, &fields))
        .await
        .assert_redirect_to("/transactions");
    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    // A newer rate for the same day arrives after the transfer was recorded.
    rupiah_to_dollar("2026-12-04", "0.0001").await?;

    app.put(format!("/transactions/{}", transaction.id))
        .acting_as(&user)
        .form(form(
            &account_id,
            &[fields[0], fields[1], fields[2], ("description", "Savings top-up")],
        ))
        .await
        .assert_redirect_to("/transactions");
    let kept = Transaction::find_or_fail(transaction.id).await?;
    assert_eq!(kept.transfer_amount, Some("100".parse()?));

    app.put(format!("/transactions/{}", transaction.id))
        .acting_as(&user)
        .form(form(&account_id, &[fields[0], fields[1], ("amount", "3200000")]))
        .await
        .assert_redirect_to("/transactions");
    let repriced = Transaction::find_or_fail(transaction.id).await?;
    assert_eq!(repriced.transfer_amount, Some("320".parse()?));

    Ok(())
}

#[laravel::test]
async fn only_transfers_keep_a_destination_account(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let savings = create!(FinancialAccount::factory() { user: &user, currency: &account.currency }).await?;
    let (account_id, savings_id) = (account.id.to_string(), savings.id.to_string());

    app.post("/transactions")
        .acting_as(&user)
        .form(form(&account_id, &[("transfer_account_id", &savings_id)]))
        .await
        .assert_redirect_to("/transactions");

    let transaction = Transaction::first_where(Transaction::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(transaction.transfer_account_id, None);

    Ok(())
}

#[laravel::test]
async fn a_transfer_rejects_a_bad_destination(app: Application) -> laravel::Result<()> {
    let (user, account) = user_with_account().await?;
    let stranger = User::factory().create().await?;
    let theirs = create!(FinancialAccount::factory() { user: &stranger }).await?;
    let account_id = account.id.to_string();

    for destination in [account.id, theirs.id] {
        let destination = destination.to_string();
        app.post("/transactions")
            .acting_as(&user)
            .form(form(
                &account_id,
                &[("kind", "transfer"), ("transfer_account_id", &destination)],
            ))
            .await
            .assert_invalid(&["transfer_account_id"]);
    }
    assert!(
        Transaction::first_where(Transaction::user_id.eq(user.id))
            .await?
            .is_none()
    );

    Ok(())
}

#[laravel::test]
async fn an_imported_transfer_edited_into_another_currency_lands_there(app: Application) -> laravel::Result<()> {
    let (user, account, dollars) = user_with_rupiah_and_dollars().await?;
    rupiah_to_dollar("2026-12-03", "0.0000625").await?;
    let imported = create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        kind: TransactionType::Transfer,
        amount: "1600000".parse::<Decimal>()?,
        fee: "2500".parse::<Decimal>()?,
        currency: &account.currency,
        occurred_at: "2026-12-04T03:30:00Z".parse::<laravel::time::Timestamp>()?,
        source: TransactionSource::Email,
    })
    .await?;
    let (account_id, dollars_id) = (account.id.to_string(), dollars.id.to_string());

    app.put(format!("/transactions/{}", imported.id))
        .acting_as(&user)
        .form(form(
            &account_id,
            &[
                ("kind", "transfer"),
                ("transfer_account_id", &dollars_id),
                ("amount", "1600000.00"),
                ("fee", "2500.00"),
            ],
        ))
        .await
        .assert_redirect_to("/transactions");

    let edited = Transaction::find_or_fail(imported.id).await?;
    assert_eq!(edited.transfer_account_id, Some(dollars.id));
    assert_eq!(edited.transfer_amount, Some("100".parse()?));
    let balances = app::actions::financial_accounts::calculate_account_balances(&user).await?;
    let landed = balances.iter().find(|balance| balance.id == dollars.id).unwrap();
    assert_eq!(landed.calculated, dollars.opening_balance + "100".parse::<Decimal>()?);

    Ok(())
}
