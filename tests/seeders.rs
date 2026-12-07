use app::models::{
    EmailMessage, EmailStatus, FinancialAccount, Integration, Transaction, TransactionAudit, TransactionSource, User,
};
use app::seeders;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_default_seeder_builds_a_connected_ledger_for_the_demo_user(app: Application) -> laravel::Result<()> {
    app.seed(seeders::database).await;

    let user = User::query()
        .filter(User::email.eq("demo@example.test"))
        .first()
        .await?
        .unwrap();
    assert!(laravel::hash::check("DemoAccount123!", &user.password).await);
    assert!(
        User::first_where(User::email.eq("test@example.com")).await?.is_none(),
        "the test user is seeded only in the local environment",
    );
    let accounts = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .get()
        .await?;
    let transactions = Transaction::query()
        .filter(Transaction::user_id.eq(user.id))
        .get()
        .await?;
    let integration = Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .first()
        .await?
        .unwrap();
    let processed = EmailMessage::query()
        .filter(EmailMessage::integration_id.eq(integration.id))
        .filter(EmailMessage::status.eq(EmailStatus::Processed))
        .count()
        .await?;

    assert!(!transactions.is_empty());
    assert!(
        transactions
            .iter()
            .all(|tx| accounts.iter().any(|account| account.id == tx.financial_account_id))
    );
    let emailed: Vec<_> = transactions
        .iter()
        .filter(|tx| tx.source == TransactionSource::Email)
        .collect();
    assert_eq!(emailed.len() as u64, processed);
    assert!(
        emailed
            .iter()
            .all(|tx| tx.email_message_id.is_some() && tx.bank_reference.is_some())
    );
    assert!(transactions.iter().any(|tx| tx.category_id.is_some()));
    assert_eq!(
        TransactionAudit::query()
            .filter(TransactionAudit::user_id.eq(user.id))
            .count()
            .await?,
        transactions.len() as u64,
    );

    app.get("/dashboard").acting_as(&user).await.assert_ok();
    app.get("/transactions").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_transactions_seeder_seeds_what_it_needs_on_its_own(app: Application) -> laravel::Result<()> {
    app.seed(seeders::transactions).await;

    assert!(Transaction::query().count().await? > 0);

    Ok(())
}

#[laravel::test]
async fn the_demo_seeder_fills_only_the_demo_user_once(app: Application) -> laravel::Result<()> {
    let someone = Integration::factory().create().await?;

    app.seed(seeders::demo).await;
    let demo = User::first_where(User::email.eq("demo@example.test")).await?.unwrap();
    let transactions = Transaction::query()
        .filter(Transaction::user_id.eq(demo.id))
        .count()
        .await?;
    assert!(transactions > 0);
    assert_eq!(
        EmailMessage::query()
            .filter(EmailMessage::integration_id.eq(someone.id))
            .count()
            .await?,
        0,
    );

    app.seed(seeders::demo).await;
    assert_eq!(Transaction::query().count().await?, transactions);
    Ok(())
}
