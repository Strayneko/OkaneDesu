use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::actions;
use crate::actions::transactions::TIMEZONE;
use crate::models::{Budget, BudgetCategory, BudgetPolicy, Category, CategoryKind, FinancialAccount, User};

#[laravel::input]
#[validate(authenticated)]
pub struct BudgetInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required)]
    pub period_start: Date,
    #[validate(required, after_or_equal(period_start))]
    pub period_end: Date,
    #[transform(uppercase)]
    #[validate(required, min_length(3), max_length(3), alpha)]
    pub currency: String,
    #[serde(default)]
    #[validate(max_items(200))]
    pub limits: Vec<BudgetLimitInput>,
}

#[laravel::input]
pub struct BudgetLimitInput {
    #[validate(required)]
    pub category_id: u64,
    #[validate(min_value(0), decimal(0, 2))]
    pub amount: Option<Decimal>,
}

#[derive(Serialize)]
struct BudgetLine {
    category_id: u64,
    limit: Decimal,
    spent: Decimal,
}

#[derive(Serialize)]
struct BudgetSummary {
    #[serde(flatten)]
    budget: Budget,
    lines: Vec<BudgetLine>,
    unconverted: Vec<actions::budgets::UnconvertedSpending>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Budgets"));

    let budgets = Budget::query()
        .filter(Budget::user_id.eq(user.id))
        .order_by(Budget::period_start.desc())
        .order_by(Budget::id.desc())
        .get()
        .await?;

    let mut summaries = Vec::with_capacity(budgets.len());
    for budget in budgets {
        let spending = actions::budgets::sum_budget_spending(&budget).await?;
        let spent = spending.by_category;
        let lines = limits(&budget)
            .await?
            .into_iter()
            .map(|limit| BudgetLine {
                spent: spent.get(&limit.category_id).cloned().unwrap_or_default(),
                category_id: limit.category_id,
                limit: limit.amount_limit,
            })
            .collect();
        summaries.push(BudgetSummary {
            budget,
            lines,
            unconverted: spending.unconverted,
        });
    }

    Ok(inertia::render(
        "budgets/Index",
        props! { budgets => summaries, categories => expense_categories(&user).await?, today => laravel::now().in_tz(TIMEZONE)?.date() },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("New budget"));

    Ok(inertia::render(
        "budgets/Form",
        props! { budget => None::<Budget>, limits => Vec::<BudgetCategory>::new(), categories => expense_categories(&user).await?, currencies => account_currencies(&user).await? },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BudgetInput>,
) -> laravel::Result<Redirect> {
    actions::budgets::create_budget(&user, input).await?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, budget: Budget) -> laravel::Result<Page> {
    user.authorize(BudgetPolicy::manage, &budget).await?;
    head::merge(Head::new().title("Edit budget"));

    let limits = limits(&budget).await?;

    Ok(inertia::render(
        "budgets/Form",
        props! { budget, limits, categories => expense_categories(&user).await?, currencies => account_currencies(&user).await? },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut budget: Budget,
    Valid(input): Valid<BudgetInput>,
) -> laravel::Result<Redirect> {
    user.authorize(BudgetPolicy::manage, &budget).await?;
    actions::budgets::update_budget(&user, &mut budget, input).await?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, budget: Budget) -> laravel::Result<Redirect> {
    user.authorize(BudgetPolicy::manage, &budget).await?;
    actions::budgets::delete_budget(budget).await?;

    Ok(redirect!(index))
}

async fn limits(budget: &Budget) -> laravel::Result<Vec<BudgetCategory>> {
    BudgetCategory::query()
        .filter(BudgetCategory::budget_id.eq(budget.id))
        .order_by(BudgetCategory::id)
        .get()
        .await
}

async fn expense_categories(user: &User) -> laravel::Result<Vec<Category>> {
    Category::query()
        .filter(Category::user_id.eq(user.id))
        .filter(Category::kind.eq(CategoryKind::Expense))
        .order_by(Category::name)
        .get()
        .await
}

async fn account_currencies(user: &User) -> laravel::Result<Vec<String>> {
    let mut currencies = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .order_by(FinancialAccount::currency)
        .pluck(FinancialAccount::currency)
        .await?;
    currencies.dedup();

    Ok(currencies)
}
