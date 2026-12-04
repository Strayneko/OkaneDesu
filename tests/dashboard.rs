use app::models::{
    Category, EmailMessage, EmailStatus, FinancialAccount, Integration, Transaction, TransactionStatus,
    TransactionType, User,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(value: &str) -> Timestamp {
    value.parse().unwrap()
}

fn idr(value: &str) -> Decimal {
    value.parse().unwrap()
}

#[laravel::test]
async fn guests_cannot_see_the_dashboard(app: Application) {
    app.get("/dashboard").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_dashboard_sums_this_month_and_the_balances(app: Application) -> laravel::Result<()> {
    // 15 December 2026 in WIB; the month starts at 2026-11-30T17:00Z...
    app.travel_to(at("2026-12-15T05:00:00Z"));

    let user = User::factory().create().await?;
    let account =
        create!(FinancialAccount::factory() { user: &user, name: "BCA", opening_balance: idr("1000000") }).await?;
    create!(FinancialAccount::factory() { user: &user, name: "Old", archived_at: at("2026-01-01T00:00:00Z") }).await?;
    let food = create!(Category::factory() { user: &user, name: "Food" }).await?;
    let tx = |kind, amount: &str, occurred_at: &str| {
        create!(Transaction::factory() {
            user: &user,
            financial_account: &account,
            kind: kind,
            amount: idr(amount),
            occurred_at: at(occurred_at),
        })
    };

    tx(TransactionType::Income, "500000", "2026-12-01T02:00:00Z").await?;
    tx(TransactionType::Transfer, "200000", "2026-12-02T02:00:00Z").await?;
    tx(TransactionType::Expense, "50000", "2026-11-30T16:00:00Z").await?;
    create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        category_id: food.id,
        amount: idr("100000"),
        fee: idr("2500"),
        occurred_at: at("2026-11-30T18:00:00Z"),
    })
    .await?;
    create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        amount: idr("999"),
        status: TransactionStatus::Reversed,
        occurred_at: at("2026-12-03T02:00:00Z"),
    })
    .await?;

    let stranger = User::factory().create().await?;
    let stranger_account = create!(FinancialAccount::factory() { user: &stranger }).await?;
    create!(Transaction::factory() {
        user: &stranger,
        financial_account: &stranger_account,
        occurred_at: at("2026-12-05T02:00:00Z"),
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Dashboard")
        .equals("period.kind", "month")
        .equals("period.start", "2026-12-01")
        .equals("period.end", "2026-12-31")
        .has_count("balances", 1)
        .equals("balances.0.name", "BCA")
        // 1,000,000 + 500,000 − 200,000 − 50,000 − 102,500; the reversed 999 doesn't count...
        .equals("balances.0.calculated", "1147500.00")
        .has_count("totals", 1)
        .equals("totals.0.currency", "IDR")
        .equals("totals.0.income", "500000.00")
        .equals("totals.0.expense", "102500.00")
        .has_count("spending", 1)
        .equals("spending.0.category_id", food.id)
        .equals("spending.0.total", "102500.00")
        // The 50,000 on 30 November (23:00 WIB) belongs to last month...
        .has_count("recent", 4)
        .equals("recent.0.status", "reversed");

    Ok(())
}

#[laravel::test]
async fn the_dashboard_shows_sync_status_and_the_review_count(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let integration = Integration::factory().for_(Integration::user, &user).create().await?;
    for (id, status) in [
        ("a", EmailStatus::NeedsReview),
        ("b", EmailStatus::Failed),
        ("c", EmailStatus::Processed),
    ] {
        create!(EmailMessage {
            integration_id: integration.id,
            gmail_message_id: id,
            sender: "bca@example.com",
            bank: "bca",
            subject: "Internet Transaction Journal",
            received_at: at("2026-12-03T22:38:45Z"),
            status: status,
        })
        .await?;
    }
    let stranger = User::factory().create().await?;
    Integration::factory()
        .for_(Integration::user, &stranger)
        .create()
        .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("integrations", 1)
        .equals("integrations.0.email", integration.email.as_str())
        .equals("review_count", 2);

    // Every page shares the count for the sidebar badge...
    app.get("/transactions")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("review_count", 2);
    app.get("/transactions")
        .acting_as(&stranger)
        .await
        .assert_inertia()
        .equals("review_count", 0);

    Ok(())
}

/// Thursday 3 December 2026, 12:00 WIB. This week runs Monday 30 November to Sunday 6 December.
async fn spending_around_the_turn_of_the_month(app: &Application) -> laravel::Result<User> {
    app.travel_to(at("2026-12-03T05:00:00Z"));

    let user = User::factory().create().await?;
    let account = create!(FinancialAccount::factory() { user: &user }).await?;
    let tx = |kind, amount: &str, occurred_at: &str| {
        create!(Transaction::factory() {
            user: &user,
            financial_account: &account,
            kind: kind,
            amount: idr(amount),
            occurred_at: at(occurred_at),
        })
    };

    create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        amount: idr("10000"),
        fee: idr("500"),
        occurred_at: at("2026-12-03T01:00:00Z"),
    })
    .await?;
    // 00:30 WIB today, though still 2 December in UTC...
    tx(TransactionType::Expense, "20000", "2026-12-02T17:30:00Z").await?;
    tx(TransactionType::Expense, "160000", "2026-12-01T02:00:00Z").await?;
    // Monday 30 November: this week, but last month...
    tx(TransactionType::Expense, "40000", "2026-11-30T05:00:00Z").await?;
    // Sunday 29 November, 23:00 WIB: last week...
    tx(TransactionType::Expense, "80000", "2026-11-29T16:00:00Z").await?;
    tx(TransactionType::Transfer, "1000000", "2026-12-03T02:00:00Z").await?;
    tx(TransactionType::Income, "500000", "2026-12-03T02:00:00Z").await?;
    create!(Transaction::factory() {
        user: &user,
        financial_account: &account,
        amount: idr("999"),
        status: TransactionStatus::Reversed,
        occurred_at: at("2026-12-03T02:00:00Z"),
    })
    .await?;

    let stranger = User::factory().create().await?;
    let stranger_account = create!(FinancialAccount::factory() { user: &stranger }).await?;
    create!(Transaction::factory() {
        user: &stranger,
        financial_account: &stranger_account,
        occurred_at: at("2026-12-03T02:00:00Z"),
    })
    .await?;

    Ok(user)
}

#[laravel::test]
async fn the_week_view_sums_spending_per_wib_day(app: Application) -> laravel::Result<()> {
    let user = spending_around_the_turn_of_the_month(&app).await?;

    app.get("/dashboard?period=week")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("today", "2026-12-03")
        .equals("period.kind", "week")
        .equals("period.start", "2026-11-30")
        .equals("period.end", "2026-12-06")
        .has_count("daily", 3)
        .equals("daily.0.date", "2026-11-30")
        .equals("daily.0.total", "40000.00")
        .equals("daily.1.date", "2026-12-01")
        .equals("daily.1.total", "160000.00")
        .equals("daily.2.date", "2026-12-03")
        .equals("daily.2.total", "30500.00")
        .equals("totals.0.expense", "230500.00")
        .has_count("recent", 7);

    Ok(())
}

#[laravel::test]
async fn any_day_opens_its_week_or_month(app: Application) -> laravel::Result<()> {
    let user = spending_around_the_turn_of_the_month(&app).await?;

    app.get("/dashboard?period=month&date=2026-11-15")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period.start", "2026-11-01")
        .equals("period.end", "2026-11-30")
        .equals("totals.0.expense", "120000.00")
        .has_count("daily", 2)
        .has_count("recent", 2);

    app.get("/dashboard?period=week&date=2026-11-29")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period.start", "2026-11-23")
        .equals("period.end", "2026-11-29")
        .has_count("daily", 1)
        .equals("daily.0.total", "80000.00");

    Ok(())
}

#[laravel::test]
async fn a_future_day_falls_back_to_the_current_period(app: Application) -> laravel::Result<()> {
    let user = spending_around_the_turn_of_the_month(&app).await?;

    app.get("/dashboard?period=month&date=2027-03-01")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period.start", "2026-12-01");

    Ok(())
}

#[laravel::test]
async fn the_periods_reach_back_to_the_first_transaction(app: Application) -> laravel::Result<()> {
    let user = spending_around_the_turn_of_the_month(&app).await?;

    app.get("/dashboard?period=week")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("periods", json!(["2026-11-30", "2026-11-23"]));
    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("periods", json!(["2026-12-01", "2026-11-01"]));

    Ok(())
}

#[laravel::test]
async fn without_transactions_only_the_current_period_is_listed(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-03T05:00:00Z"));
    let user = User::factory().create().await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("daily", 0)
        .equals("periods", json!(["2026-12-01"]));

    Ok(())
}

#[laravel::test]
async fn a_custom_range_sums_the_picked_days(app: Application) -> laravel::Result<()> {
    let user = spending_around_the_turn_of_the_month(&app).await?;

    // 29 November–1 December WIB, inclusive at both ends...
    app.get("/dashboard?period=custom&from=2026-11-29&to=2026-12-01")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period.kind", "custom")
        .equals("period.start", "2026-11-29")
        .equals("period.end", "2026-12-01")
        .equals("periods", json!([]))
        .has_count("daily", 3)
        .equals("totals.0.expense", "280000.00")
        .has_count("recent", 3);

    Ok(())
}

#[laravel::test]
async fn a_custom_range_stops_at_today_and_keeps_its_start_before_its_end(app: Application) -> laravel::Result<()> {
    let user = spending_around_the_turn_of_the_month(&app).await?;

    app.get("/dashboard?period=custom&from=2026-11-23&to=2027-01-23")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period.start", "2026-11-23")
        .equals("period.end", "2026-12-03");
    app.get("/dashboard?period=custom&from=2026-12-02&to=2026-11-30")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period.start", "2026-11-30")
        .equals("period.end", "2026-11-30");
    app.get("/dashboard?period=custom")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("period.start", "2026-12-01")
        .equals("period.end", "2026-12-03");

    Ok(())
}

#[laravel::test]
async fn a_transfer_between_own_accounts_moves_the_money(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let bca =
        create!(FinancialAccount::factory() { user: &user, name: "BCA", opening_balance: idr("1000000") }).await?;
    let jago = create!(FinancialAccount::factory() { user: &user, name: "Jago", opening_balance: idr("0") }).await?;
    create!(Transaction::factory() {
        user: &user,
        financial_account: &bca,
        transfer_account_id: jago.id,
        kind: TransactionType::Transfer,
        amount: idr("300000"),
        fee: idr("2500"),
    })
    .await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("balances.0.name", "BCA")
        // The fee is spent, so only the amount lands...
        .equals("balances.0.calculated", "697500.00")
        .equals("balances.1.name", "Jago")
        .equals("balances.1.calculated", "300000.00")
        .equals("totals.0.expense", "0");

    Ok(())
}
