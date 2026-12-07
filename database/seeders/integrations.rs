use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Integration, IntegrationSender, User};

use super::users::seeded_users;

/// A connected Gmail inbox for each seeded user. Its token is fake, so a real sync of it fails.
#[seeder]
pub async fn integrations() -> laravel::Result<()> {
    super::users().await?;
    for user in seeded_users().await? {
        seed_integrations(user).await?;
    }

    Ok(())
}

async fn seed_integrations(user: User) -> laravel::Result<()> {
    let integration = create!(Integration::factory() {
        user: &user,
        email: inbox_email(&user),
        history_id: "100200",
        last_synced_at: laravel::now().minus(3.hours()).timestamp(),
    })
    .await?;
    create!(IntegrationSender {
        integration: &integration,
        bank: "bca",
        sender: super::email_messages::SENDER,
    })
    .await?;

    Ok(())
}

/// `demo@example.com` gets `demo.user@gmail.com`...
fn inbox_email(user: &User) -> String {
    let name = user.email.split('@').next().unwrap_or_default();
    format!("{name}.user@gmail.com")
}

pub(super) async fn inbox(user: &User) -> laravel::Result<Integration> {
    Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Run the integrations seeder first."))
}
