use laravel::model::update;
use laravel::validation::invalid;

use crate::actions::financial_accounts::ensure_unique_account_number;
use crate::http::handlers::financial_accounts::AccountInput;
use crate::models::{FinancialAccount, Transaction, User};

/// A changed confirmed balance is re-stamped; an unchanged one keeps when it was confirmed.
/// The currency is locked once money has moved, since stored amounts are in the old one.
pub async fn update_financial_account(
    user: &User,
    account: &mut FinancialAccount,
    input: AccountInput,
) -> laravel::Result<()> {
    ensure_unique_account_number(user, &input, Some(account.id)).await?;
    if input.currency != account.currency && has_transactions(account).await? {
        invalid!(currency => "This account already has transactions, so its currency can't change.");
    }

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

async fn has_transactions(account: &FinancialAccount) -> laravel::Result<bool> {
    Transaction::query()
        .filter(Transaction::financial_account_id.eq(account.id) | Transaction::transfer_account_id.eq(account.id))
        .exists()
        .await
}
