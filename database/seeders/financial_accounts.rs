use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;

use crate::models::{AccountKind, FinancialAccount, User};

use super::users::seeded_users;

pub(super) const BCA: &str = "BCA Tahapan";
pub(super) const CASH: &str = "Cash wallet";
pub(super) const GOPAY: &str = "GoPay";

#[seeder]
pub async fn financial_accounts() -> laravel::Result<()> {
    super::users().await?;
    for user in seeded_users().await? {
        seed_financial_accounts(user).await?;
    }

    Ok(())
}

async fn seed_financial_accounts(user: User) -> laravel::Result<()> {
    let now = laravel::now();

    create!(FinancialAccount {
        user: &user,
        name: BCA,
        kind: AccountKind::Bank,
        bank: "bca",
        account_mask: "0123xxxx89",
        opening_balance: Decimal::from(5_000_000),
    })
    .await?;

    create!(FinancialAccount {
        user: &user,
        name: CASH,
        kind: AccountKind::Cash,
        opening_balance: Decimal::from(750_000),
    })
    .await?;

    create!(FinancialAccount {
        user: &user,
        name: GOPAY,
        kind: AccountKind::Ewallet,
        opening_balance: Decimal::from(150_000),
    })
    .await?;

    create!(FinancialAccount {
        user: &user,
        name: "Old BCA savings",
        kind: AccountKind::Bank,
        bank: "bca",
        account_mask: "0456xxxx12",
        archived_at: now.minus(120.days()).timestamp(),
    })
    .await?;

    Ok(())
}

pub(super) async fn account(user: &User, name: &str) -> laravel::Result<FinancialAccount> {
    FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .filter(FinancialAccount::name.eq(name))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg(format!("Seed the {name} account first.")))
}
