use laravel::hash::Password;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::{password_reset_links, sessions};

#[laravel::input]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

pub async fn create(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    head::merge(Head::new().title("Reset password"));

    inertia::render("auth/ResetPassword", props! { "token" => token, "email" => email })
}

pub async fn store(Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    if !actions::auth::reset_forgotten_password(&form.token, &form.password).await? {
        return Ok(redirect!(password_reset_links::create).with(
            "status",
            "That reset link has expired or was already used. Ask for a new one.",
        ));
    }

    Ok(redirect!(sessions::create).with("status", "Your password has been reset. Log in with the new one."))
}
