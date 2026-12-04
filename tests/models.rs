use app::models::{Budget, Category, FinancialAccount, Transaction, TransactionRule, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn factories_satisfy_the_schema(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = FinancialAccount::factory()
        .for_(FinancialAccount::user, &user)
        .create()
        .await?;

    create!(Transaction::factory() { user: &user, financial_account: &account }).await?;
    Category::factory().create().await?;
    TransactionRule::factory().create().await?;
    Budget::factory().create().await?;

    Ok(())
}

#[laravel::test]
async fn a_bank_reference_is_unique_per_account(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = FinancialAccount::factory()
        .for_(FinancialAccount::user, &user)
        .create()
        .await?;

    create!(Transaction::factory() { user: &user, financial_account: &account, bank_reference: "REF1" }).await?;
    let duplicate =
        create!(Transaction::factory() { user: &user, financial_account: &account, bank_reference: "REF1" }).await;

    assert!(duplicate.is_err());

    Ok(())
}
