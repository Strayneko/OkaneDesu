use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::actions::auth::LinkCooldown;

#[laravel::input]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn create() -> Page {
    head::merge(Head::new().title("Forgot password"));

    inertia::render("auth/ForgotPassword", props! {})
}

pub async fn store(Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    let cooldown = actions::auth::send_password_reset_link(&form.email).await?;

    let status = match cooldown {
        LinkCooldown::Ready { .. } => "If that email has an account, we've sent it a reset link.".to_owned(),
        LinkCooldown::Waiting { seconds } => format!("Wait {seconds} seconds before asking for another email."),
    };

    Ok(Redirect::back()
        .with("status", status)
        .with("resend_in", cooldown.seconds()))
}
