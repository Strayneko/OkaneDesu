use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

const EMAIL: &str = "test@example.com";

/// The account every other seeder fills with data. Running it again keeps the existing user.
#[seeder]
pub async fn users() -> laravel::Result<()> {
    User::first_or_create(
        User::email.eq(EMAIL),
        create!(User::factory() {
            name: "Test User",
            email: EMAIL,
        }),
    )
    .await?;

    Ok(())
}

pub(super) async fn test_user() -> laravel::Result<User> {
    User::query()
        .filter(User::email.eq(EMAIL))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Run the users seeder first."))
}
