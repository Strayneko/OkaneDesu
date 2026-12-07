use laravel::model::create;

use crate::actions::auth::ensure_registration_open;
use crate::http::handlers::registrations::Registration;
use crate::models::User;

// Guarded here, at the only place a user row is written, so no caller can skip it.
pub async fn store_new_user(form: &Registration) -> laravel::Result<User> {
    ensure_registration_open()?;

    create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await
}
