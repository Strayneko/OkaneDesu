use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Integration, IntegrationSender, User};

use super::users::test_user;

/// A connected Gmail inbox for the test user. Its token is fake, so a real sync of it fails.
#[seeder]
pub async fn integrations() -> laravel::Result<()> {
    super::users().await?;
    let user = test_user().await?;

    let integration = create!(Integration::factory() {
        user: &user,
        email: "test.user@gmail.com",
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

pub(super) async fn inbox(user: &User) -> laravel::Result<Integration> {
    Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Run the integrations seeder first."))
}
