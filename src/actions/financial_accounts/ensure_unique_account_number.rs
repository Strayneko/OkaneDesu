use laravel::validation::invalid;

use crate::http::handlers::financial_accounts::AccountInput;
use crate::models::{FinancialAccount, User};

pub async fn ensure_unique_account_number(
    user: &User,
    input: &AccountInput,
    ignore: Option<u64>,
) -> laravel::Result<()> {
    let (Some(bank), Some(mask)) = (&input.bank, &input.account_mask) else {
        return Ok(());
    };

    let taken = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .filter(FinancialAccount::bank.eq(bank))
        .filter(FinancialAccount::account_mask.eq(mask))
        .filter(ignore.map(|id| FinancialAccount::id.ne(id)))
        .exists()
        .await?;

    if taken {
        invalid!(account_mask => "You already have an account with this bank and number.");
    }

    Ok(())
}
