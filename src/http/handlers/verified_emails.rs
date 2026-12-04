use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::{dashboard, email_verifications};

#[laravel::auth::page(verify_email)]
pub async fn show(Params((id, token)): Params<(u64, String)>) -> laravel::Result<Redirect> {
    if !actions::auth::verify_user_email(id, &token).await? {
        return Ok(redirect!(email_verifications::show).with(
            "status",
            "That verification link has expired or was already used. Ask for a new one below.",
        ));
    }

    Ok(redirect!(dashboard::show).with("status", "Your email is verified."))
}
