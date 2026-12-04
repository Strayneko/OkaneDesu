use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::sessions;

pub async fn show(Params(token): Params<String>) -> laravel::Result<Redirect> {
    let status = if actions::auth::confirm_password_change(&token).await? {
        "Password changed. Log in with your new password."
    } else {
        "That link has expired or was already used. Change your password again from Settings."
    };

    Ok(redirect!(sessions::create).with("status", status))
}
