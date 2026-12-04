use laravel::model::update;

use crate::actions::financial_accounts::ensure_unique_account_number;
use crate::http::handlers::financial_accounts::AccountInput;
use crate::models::{FinancialAccount, User};

/// A changed confirmed balance is re-stamped; an unchanged one keeps when it was confirmed.
pub async fn update_financial_account(
    user: &User,
    account: &mut FinancialAccount,
    input: AccountInput,
) -> laravel::Result<()> {
    ensure_unique_account_number(user, &input, Some(account.id)).await?;

    let confirmed_at = if input.confirmed_balance == account.confirmed_balance {
        account.confirmed_balance_at
    } else {
        input.confirmed_balance.is_some().then(|| laravel::now().timestamp())
    };
    update!(account {
        confirmed_balance_at: confirmed_at,
        ..input
    })
    .await
}
