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

use laravel::db::{self, seeder};

use crate::config::services::Demo;
use crate::models::{FinancialAccount, User};

/// The demo user (demo@example.test / DemoAccount123!), plus a test user (test@example.com / password) locally, each with accounts, categories, rules, budgets, a Gmail inbox,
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

/// Only the `DEMO_EMAIL` user, with the same data as `database`. Safe to run anywhere, and again:
/// it leaves other users alone and does nothing once the demo user has data.
#[seeder(without_events)]
pub async fn demo() -> laravel::Result<()> {
    let Some(email) = Demo::email() else {
        return Err(laravel::Error::msg("Set DEMO_EMAIL first."));
    };
    // Overlapping deploys wait here until the first run's db:seed transaction commits, then see its data and skip.
    db::query!("SELECT pg_advisory_xact_lock(7426001)").statement().await?;
    if let Some(user) = User::first_where(User::email.eq(&email)).await?
        && FinancialAccount::query()
            .filter(FinancialAccount::user_id.eq(user.id))
            .count()
            .await?
            > 0
    {
        tracing::info!("The demo user already has data; nothing to seed.");
        return Ok(());
    }

    users::seed_only_the_demo_user();
    database().await
}
