use std::sync::atomic::{AtomicBool, Ordering};

use laravel::db::seeder;
use laravel::model::create;

use crate::config::services::Demo;
use crate::models::User;

const TEST_EMAIL: &str = "test@example.com";

/// Set by the `demo` seeder so the shared seeders fill only the demo user...
static DEMO_ONLY: AtomicBool = AtomicBool::new(false);

/// The accounts every other seeder fills with data: the public demo login when `DEMO_EMAIL` is set,
/// plus a test user locally. Running it again keeps the existing users.
#[seeder]
pub async fn users() -> laravel::Result<()> {
    if let Some(email) = Demo::email() {
        User::first_or_create(
            User::email.eq(&email),
            create!(User::factory() {
                name: "Demo User",
                email: &email,
                password: "DemoAccount123!",
            }),
        )
        .await?;
    }

    if laravel::config().app.env.is_local() && !DEMO_ONLY.load(Ordering::Relaxed) {
        User::first_or_create(
            User::email.eq(TEST_EMAIL),
            create!(User::factory() {
                name: "Test User",
                email: TEST_EMAIL,
            }),
        )
        .await?;
    }

    Ok(())
}

pub(super) async fn seeded_users() -> laravel::Result<Vec<User>> {
    let test_user = (!DEMO_ONLY.load(Ordering::Relaxed)).then(|| TEST_EMAIL.to_owned());
    let emails: Vec<String> = Demo::email().into_iter().chain(test_user).collect();

    User::query()
        .filter(User::email.is_in(&emails))
        .order_by(User::id)
        .get()
        .await
}

pub(super) fn seed_only_the_demo_user() {
    DEMO_ONLY.store(true, Ordering::Relaxed);
}
