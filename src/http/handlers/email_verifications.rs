use laravel::auth::MustVerifyEmail;
use laravel::head::{self, Head};
use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::actions;
use crate::actions::auth::LinkCooldown;
use crate::http::handlers::dashboard;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn show(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    head::merge(Head::new().title("Verify your email"));

    inertia::render("auth/VerifyEmail", props! { "email" => &user.email }).into_response()
}

pub async fn store(user: Authenticated<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    let cooldown = actions::auth::send_verification_link(&user).await?;

    let status = match cooldown {
        LinkCooldown::Ready { .. } => "We've sent you a new verification link.".to_owned(),
        LinkCooldown::Waiting { seconds } => format!("Wait {seconds} seconds before asking for another email."),
    };

    Ok(Redirect::back()
        .with("status", status)
        .with("resend_in", cooldown.seconds()))
}
