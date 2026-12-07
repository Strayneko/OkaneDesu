use app::models::{FinancialAccount, Transaction, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_see_accounts(app: Application) {
    app.get("/financial-accounts").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_only_see_their_own_accounts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    FinancialAccount::factory()
        .for_(FinancialAccount::user, &user)
        .create()
        .await?;
    FinancialAccount::factory().create().await?;

    app.get("/financial-accounts")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("financial_accounts/Index")
        .has_count("accounts", 1);

    Ok(())
}

#[laravel::test]
async fn users_can_create_an_account(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/financial-accounts")
        .acting_as(&user)
        .form([
            ("name", "BCA Tahapan"),
            ("kind", "bank"),
            ("bank", "BCA"),
            ("account_mask", "9392XXXX34"),
            ("currency", "idr"),
            ("opening_balance", "1500000.50"),
            ("confirmed_balance", ""),
        ])
        .await
        .assert_redirect_to("/financial-accounts");

    let account = FinancialAccount::first_where(FinancialAccount::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(account.bank.as_deref(), Some("bca"));
    assert_eq!(
        account.account_mask.as_deref(),
        Some("9392xxxx34"),
        "lowercase, like MyBCA emails"
    );
    assert_eq!(account.currency, "IDR");
    assert_eq!(account.opening_balance.to_string(), "1500000.50");
    assert!(account.confirmed_balance_at.is_none());

    Ok(())
}

#[laravel::test]
async fn the_same_bank_number_cannot_be_added_twice(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let existing = FinancialAccount::factory()
        .for_(FinancialAccount::user, &user)
        .create()
        .await?;

    app.post("/financial-accounts")
        .acting_as(&user)
        .form([
            ("name", "Duplicate"),
            ("kind", "bank"),
            ("bank", "bca"),
            ("account_mask", existing.account_mask.as_deref().unwrap()),
            ("currency", "IDR"),
            ("opening_balance", "0"),
        ])
        .await
        .assert_invalid(&["account_mask"]);

    Ok(())
}

#[laravel::test]
async fn the_bank_must_be_a_registered_one(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/financial-accounts")
        .acting_as(&user)
        .form([
            ("name", "Mystery"),
            ("kind", "bank"),
            ("bank", "mystery bank"),
            ("currency", "IDR"),
            ("opening_balance", "0"),
        ])
        .await
        .assert_invalid(&["bank"]);

    Ok(())
}

#[laravel::test]
async fn destroying_an_account_archives_it(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = FinancialAccount::factory()
        .for_(FinancialAccount::user, &user)
        .create()
        .await?;

    app.delete(format!("/financial-accounts/{}", account.id))
        .acting_as(&user)
        .await
        .assert_redirect_to("/financial-accounts");

    assert!(FinancialAccount::find_or_fail(account.id).await?.archived_at.is_some());

    Ok(())
}

#[laravel::test]
async fn other_users_accounts_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = FinancialAccount::factory().create().await?;
    let url = format!("/financial-accounts/{}", account.id);

    app.get(format!("{url}/edit")).acting_as(&user).await.assert_not_found();
    app.put(&url)
        .acting_as(&user)
        .form([
            ("name", "Mine now"),
            ("kind", "cash"),
            ("currency", "IDR"),
            ("opening_balance", "0"),
        ])
        .await
        .assert_not_found();
    app.delete(&url).acting_as(&user).await.assert_not_found();

    assert_eq!(FinancialAccount::find_or_fail(account.id).await?.name, account.name);

    Ok(())
}

#[laravel::test]
async fn the_currency_is_locked_once_money_has_moved(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let account = create!(FinancialAccount::factory() { user: &user, currency: "IDR" }).await?;
    let fields = |currency| {
        [
            ("name", "Jago"),
            ("kind", "bank"),
            ("currency", currency),
            ("opening_balance", "0"),
        ]
    };

    app.put(format!("/financial-accounts/{}", account.id))
        .acting_as(&user)
        .form(fields("USD"))
        .await
        .assert_redirect_to("/financial-accounts");

    let saving = create!(FinancialAccount::factory() { user: &user, currency: "IDR" }).await?;
    create!(Transaction::factory() { user: &user, financial_account: &saving, transfer_account_id: account.id })
        .await?;
    app.put(format!("/financial-accounts/{}", account.id))
        .acting_as(&user)
        .form(fields("EUR"))
        .await
        .assert_invalid(&["currency"]);
    app.put(format!("/financial-accounts/{}", account.id))
        .acting_as(&user)
        .form(fields("USD"))
        .await
        .assert_redirect_to("/financial-accounts");

    assert_eq!(FinancialAccount::find_or_fail(account.id).await?.currency, "USD");

    Ok(())
}
