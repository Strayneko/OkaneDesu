use laravel::model::create;

use crate::models::{AccountKind, FinancialAccount, User};

/// An archived account still matches, so old emails land where they always did.
pub async fn find_or_create_bca_account(user: &User, account_mask: &str) -> laravel::Result<FinancialAccount> {
    let existing = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .filter(FinancialAccount::bank.eq("bca"))
        .filter(FinancialAccount::account_mask.eq(account_mask))
        .first()
        .await?;
    if let Some(account) = existing {
        return Ok(account);
    }

    create!(FinancialAccount {
        user: user,
        name: format!("BCA {account_mask}"),
        kind: AccountKind::Bank,
        bank: "bca",
        account_mask: account_mask,
    })
    .await
}
