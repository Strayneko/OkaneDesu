use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::integrations::bank_choices;
use crate::models::{AccountKind, FinancialAccount, FinancialAccountPolicy, User};
use crate::rules::KnownBank;

#[laravel::input(fills = FinancialAccount)]
#[validate(authenticated)]
pub struct AccountInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required)]
    pub kind: AccountKind,
    #[transform(lowercase)]
    #[validate(KnownBank)]
    pub bank: Option<String>,
    // Lowercase like the masks in bank emails, so ingestion finds this account.
    #[transform(lowercase)]
    #[validate(max_length(50))]
    pub account_mask: Option<String>,
    #[transform(uppercase)]
    #[validate(required, min_length(3), max_length(3), alpha)]
    pub currency: String,
    #[validate(required, decimal(0, 2))]
    pub opening_balance: Decimal,
    #[validate(decimal(0, 2))]
    pub confirmed_balance: Option<Decimal>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Accounts"));

    let accounts = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .order_by(FinancialAccount::archived_at.desc())
        .order_by(FinancialAccount::name)
        .get()
        .await?;
    let balances = actions::financial_accounts::calculate_account_balances(&user).await?;

    Ok(inertia::render(
        "financial_accounts/Index",
        props! { accounts, balances },
    ))
}

pub async fn create() -> Page {
    head::merge(Head::new().title("New account"));

    inertia::render(
        "financial_accounts/Form",
        props! { account => None::<FinancialAccount>, banks => bank_choices() },
    )
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<AccountInput>,
) -> laravel::Result<Redirect> {
    actions::financial_accounts::create_financial_account(&user, input).await?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, account: FinancialAccount) -> laravel::Result<Page> {
    user.authorize(FinancialAccountPolicy::manage, &account).await?;
    head::merge(Head::new().title("Edit account"));

    Ok(inertia::render(
        "financial_accounts/Form",
        props! { account, banks => bank_choices() },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut account: FinancialAccount,
    Valid(input): Valid<AccountInput>,
) -> laravel::Result<Redirect> {
    user.authorize(FinancialAccountPolicy::manage, &account).await?;
    actions::financial_accounts::update_financial_account(&user, &mut account, input).await?;

    Ok(redirect!(index))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut account: FinancialAccount,
) -> laravel::Result<Redirect> {
    user.authorize(FinancialAccountPolicy::manage, &account).await?;

    actions::financial_accounts::archive_financial_account(&mut account).await?;

    Ok(redirect!(index))
}
