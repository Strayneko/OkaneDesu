use app::models::{
    Budget, BudgetCategory, Category, CategoryKind, ExchangeRate, FinancialAccount, Transaction, TransactionStatus,
    User,
};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

fn at(value: &str) -> Timestamp {
    value.parse().unwrap()
}

fn day(value: &str) -> Date {
    value.parse().unwrap()
}

fn idr(value: &str) -> Decimal {
    value.parse().unwrap()
}

async fn limits_of(budget_id: u64) -> laravel::Result<Vec<BudgetCategory>> {
    BudgetCategory::query()
        .filter(BudgetCategory::budget_id.eq(budget_id))
        .order_by(BudgetCategory::category_id)
        .get()
        .await
}

#[laravel::test]
async fn guests_cannot_see_budgets(app: Application) {
    app.get("/budgets").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_create_a_budget_and_skip_blank_limits(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let food = create!(Category::factory() { user: &user, name: "Food" }).await?;
    let fun = create!(Category::factory() { user: &user, name: "Fun" }).await?;
    let (food_id, fun_id) = (food.id.to_string(), fun.id.to_string());

    app.post("/budgets")
        .acting_as(&user)
        .form([
            ("name", "December"),
            ("period_start", "2026-12-01"),
            ("period_end", "2026-12-31"),
            ("currency", "IDR"),
            ("limits[0][category_id]", food_id.as_str()),
            ("limits[0][amount]", "2000000"),
            ("limits[1][category_id]", fun_id.as_str()),
            ("limits[1][amount]", ""),
        ])
        .await
        .assert_redirect_to("/budgets");

    let budget = Budget::first_where(Budget::user_id.eq(user.id)).await?.unwrap();
    let limits = limits_of(budget.id).await?;
    assert_eq!(limits.len(), 1);
    assert_eq!(limits[0].category_id, food.id);
    assert_eq!(limits[0].amount_limit.to_string(), "2000000.00");

    Ok(())
}

#[laravel::test]
async fn a_budget_rejects_foreign_or_income_categories_and_a_backwards_period(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let salary = create!(Category::factory() { user: &user, kind: CategoryKind::Income }).await?;
    let stranger = User::factory().create().await?;
    let theirs = create!(Category::factory() { user: &stranger }).await?;

    for category in [salary.id, theirs.id] {
        let id = category.to_string();
        app.post("/budgets")
            .acting_as(&user)
            .form([
                ("name", "December"),
                ("period_start", "2026-12-01"),
                ("period_end", "2026-12-31"),
                ("currency", "IDR"),
                ("limits[0][category_id]", id.as_str()),
                ("limits[0][amount]", "1000"),
            ])
            .await
            .assert_invalid(&["limits"]);
    }

    app.post("/budgets")
        .acting_as(&user)
        .form([
            ("name", "Backwards"),
            ("period_start", "2026-12-31"),
            ("period_end", "2026-12-01"),
            ("currency", "IDR"),
        ])
        .await
        .assert_invalid(&["period_end"]);

    assert!(Budget::first_where(Budget::user_id.eq(user.id)).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn the_index_shows_spending_against_each_limit(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(FinancialAccount::factory() { user: &user }).await?;
    let food = create!(Category::factory() { user: &user, name: "Food" }).await?;
    let budget = create!(Budget::factory() {
        user: &user,
        period_start: day("2026-12-01"),
        period_end: day("2026-12-31"),
    })
    .await?;
    create!(BudgetCategory {
        budget: &budget,
        category_id: food.id,
        amount_limit: idr("100000")
    })
    .await?;
    let spend = |amount: &str, occurred_at: &str, status| {
        create!(Transaction::factory() {
            user: &user,
            financial_account: &account,
            category_id: food.id,
            amount: idr(amount),
            fee: idr("500"),
            status: status,
            occurred_at: at(occurred_at),
        })
    };

    // 1 December 00:30 WIB is inside, 30 November 23:00 WIB is not.
    spend("40000", "2026-11-30T17:30:00Z", TransactionStatus::Confirmed).await?;
    spend("70000", "2026-11-30T16:00:00Z", TransactionStatus::Confirmed).await?;
    spend("99999", "2026-12-10T02:00:00Z", TransactionStatus::Reversed).await?;

    app.get("/budgets")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("budgets/Index")
        .has_count("budgets", 1)
        .equals("budgets.0.lines.0.category_id", food.id)
        .equals("budgets.0.lines.0.limit", "100000.00")
        .equals("budgets.0.lines.0.spent", "40500.00");

    Ok(())
}

#[laravel::test]
async fn users_can_edit_and_delete_only_their_own_budgets(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let food = create!(Category::factory() { user: &user }).await?;
    let budget = create!(Budget::factory() { user: &user }).await?;
    create!(BudgetCategory {
        budget: &budget,
        category_id: food.id,
        amount_limit: idr("5000")
    })
    .await?;
    let food_id = food.id.to_string();

    app.get(format!("/budgets/{}/edit", budget.id))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("budgets/Form")
        .equals("limits.0.amount_limit", "5000.00");

    app.put(format!("/budgets/{}", budget.id))
        .acting_as(&user)
        .form([
            ("name", "Renamed"),
            ("period_start", "2026-12-01"),
            ("period_end", "2026-12-31"),
            ("currency", "IDR"),
            ("limits[0][category_id]", food_id.as_str()),
            ("limits[0][amount]", "7500"),
        ])
        .await
        .assert_redirect_to("/budgets");
    assert_eq!(limits_of(budget.id).await?[0].amount_limit.to_string(), "7500.00");

    let stranger = User::factory().create().await?;
    app.delete(format!("/budgets/{}", budget.id))
        .acting_as(&stranger)
        .await
        .assert_not_found();

    app.delete(format!("/budgets/{}", budget.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/budgets");
    assert!(Budget::find(budget.id).await?.is_none());
    assert!(limits_of(budget.id).await?.is_empty());

    Ok(())
}

#[laravel::test]
async fn foreign_spending_converts_into_the_budget_currency_at_its_days_rate(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let dollars = create!(FinancialAccount::factory() { user: &user, currency: "USD" }).await?;
    let euros = create!(FinancialAccount::factory() { user: &user, currency: "EUR" }).await?;
    let food = create!(Category::factory() { user: &user, name: "Food" }).await?;
    let budget = create!(Budget::factory() {
        user: &user,
        currency: "IDR",
        period_start: day("2026-12-01"),
        period_end: day("2026-12-31"),
    })
    .await?;
    create!(BudgetCategory {
        budget: &budget,
        category_id: food.id,
        amount_limit: idr("1000000")
    })
    .await?;
    create!(ExchangeRate {
        base: "USD",
        quote: "IDR",
        rate: idr("16000"),
        rated_on: day("2026-12-03"),
    })
    .await?;
    for (account, amount) in [(&dollars, "10"), (&euros, "5")] {
        create!(Transaction::factory() {
            user: &user,
            financial_account: account,
            currency: &account.currency,
            category_id: food.id,
            amount: idr(amount),
            fee: idr("0"),
            occurred_at: at("2026-12-04T03:00:00Z"),
        })
        .await?;
    }

    // USD converts at 3 December's rate; EUR has no stored rate, so it's listed rather than guessed.
    app.get("/budgets")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("budgets.0.currency", "IDR")
        .equals("budgets.0.lines.0.spent", "160000.00")
        .equals("budgets.0.unconverted.0.currency", "EUR")
        .equals("budgets.0.unconverted.0.amount", "5.00");

    Ok(())
}
