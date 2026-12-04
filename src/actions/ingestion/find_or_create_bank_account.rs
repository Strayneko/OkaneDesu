use laravel::model::create;

use crate::banks::Bank;
use crate::models::{AccountKind, FinancialAccount, User};

/// An archived account still matches, so old emails land where they always did.
pub async fn find_or_create_bank_account(
    user: &User,
    bank: &dyn Bank,
    account_mask: &str,
) -> laravel::Result<FinancialAccount> {
    let existing = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .filter(FinancialAccount::bank.eq(bank.key()))
        .filter(FinancialAccount::account_mask.eq(account_mask))
        .first()
        .await?;
    if let Some(account) = existing {
        return Ok(account);
    }

    create!(FinancialAccount {
        user: user,
        name: format!("{} {account_mask}", bank.name()),
        kind: AccountKind::Bank,
        bank: bank.key(),
        account_mask: account_mask,
    })
    .await
}
