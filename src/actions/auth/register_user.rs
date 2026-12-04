use laravel::db;

use crate::actions::auth::store_new_user;
use crate::actions::categories::seed_default_categories;
use crate::http::handlers::registrations::Registration;
use crate::models::User;

/// A user and their default categories are created together or not at all.
pub async fn register_user(form: Registration) -> laravel::Result<User> {
    db::transaction(async |_| {
        let user = store_new_user(&form).await?;
        seed_default_categories(&user).await?;

        Ok(user)
    })
    .await
}
