use laravel::hash::Password;
use laravel::prelude::*;

use crate::actions;
use crate::actions::auth::LinkCooldown;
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

pub async fn update(user: Authenticated<User>, Valid(input): Valid<PasswordInput>) -> laravel::Result<Redirect> {
    let cooldown = actions::auth::request_password_change(&user, &input.password).await?;

    let status = match cooldown {
        LinkCooldown::Ready { .. } => "Check your email to confirm your new password.".to_owned(),
        LinkCooldown::Waiting { seconds } => format!("Wait {seconds} seconds before asking for another email."),
    };

    Ok(redirect!(profiles::edit)
        .with("status", status)
        .with("resend_in", cooldown.seconds()))
}
