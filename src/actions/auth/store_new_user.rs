use laravel::model::create;

use crate::http::handlers::registrations::Registration;
use crate::models::User;

pub async fn store_new_user(form: &Registration) -> laravel::Result<User> {
    create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await
}
