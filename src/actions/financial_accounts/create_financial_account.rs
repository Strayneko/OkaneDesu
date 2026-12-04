use laravel::model::create;

use crate::actions::financial_accounts::ensure_unique_account_number;
use crate::http::handlers::financial_accounts::AccountInput;
use crate::models::{FinancialAccount, User};

pub async fn create_financial_account(user: &User, input: AccountInput) -> laravel::Result<FinancialAccount> {
    ensure_unique_account_number(user, &input, None).await?;

    let confirmed_at = input.confirmed_balance.is_some().then(|| laravel::now().timestamp());
    create!(FinancialAccount {
        user: user,
        confirmed_balance_at: confirmed_at,
        ..input
    })
    .await
}
