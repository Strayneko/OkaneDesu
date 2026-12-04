use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::profiles;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct PasswordInput {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

pub async fn update(auth: Auth<User>, Valid(input): Valid<PasswordInput>) -> laravel::Result<Redirect> {
    actions::auth::update_user_password(&auth, &input.password).await?;

    Ok(redirect!(profiles::edit).with("status", "Password changed. Your other devices are signed out."))
}
