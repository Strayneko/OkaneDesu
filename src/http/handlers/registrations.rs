use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidatesRequest;

use crate::actions;
use crate::config::services::Registrations;
use crate::http::handlers::email_verifications;
use crate::models::User;

#[laravel::input]
pub struct Registration {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

// Checked before validation, so a closed form can't reveal which emails already have accounts.
impl ValidatesRequest for Registration {
    async fn authorize(_request: &Request) -> laravel::Result<bool> {
        Ok(Registrations::open())
    }
}

pub async fn create() -> Page {
    head::merge(Head::new().title("Create an account"));

    inertia::render("auth/Register", props! { registration_open => Registrations::open() })
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<Registration>) -> laravel::Result<Redirect> {
    let user = actions::auth::register_user(form).await?;

    auth.login(&user).await?;
    let cooldown = actions::auth::send_verification_link(&user).await?;

    Ok(redirect!(email_verifications::show).with("resend_in", cooldown.seconds()))
}
