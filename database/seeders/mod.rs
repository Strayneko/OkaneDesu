mod budgets;
mod categories;
mod email_messages;
mod financial_accounts;
mod integrations;
mod merchants;
mod review_emails;
mod sync_runs;
mod transaction_rules;
mod transactions;
mod users;

pub use budgets::budgets;
pub use categories::categories;
pub use email_messages::email_messages;
pub use financial_accounts::financial_accounts;
pub use integrations::integrations;
pub use merchants::merchants;
pub use review_emails::review_emails;
pub use sync_runs::sync_runs;
pub use transaction_rules::transaction_rules;
pub use transactions::transactions;
pub use users::users;

use laravel::db::seeder;

/// A test user (test@example.com / password) with accounts, categories, rules, budgets, a Gmail inbox,
/// its sync history and emails, three months of transactions, and a review queue. Each seeder seeds what it needs first.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    users().await?;
    categories().await?;
    financial_accounts().await?;
    merchants().await?;
    transaction_rules().await?;
    budgets().await?;
    integrations().await?;
    sync_runs().await?;
    email_messages().await?;
    transactions().await?;
    review_emails().await?;

    Ok(())
}
