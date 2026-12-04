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
        .equals("month_start", "2026-12-01")
        .has_count("balances", 1)
        .equals("balances.0.name", "BCA")
        // 1,000,000 + 500,000 − 200,000 − 50,000 − 102,500; the reversed 999 doesn't count...
        .equals("balances.0.calculated", "1147500.00")
        .has_count("month", 1)
        .equals("month.0.currency", "IDR")
        .equals("month.0.income", "500000.00")
        .equals("month.0.expense", "102500.00")
        .has_count("spending", 1)
        .equals("spending.0.category_id", food.id)
        .equals("spending.0.total", "102500.00")
        .has_count("recent", 5)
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

    Ok(())
}
