use laravel::prelude::*;
use laravel::{cache, mail, str};

use crate::actions::auth::{LinkCooldown, throttle_link_email};
use crate::http::handlers::password_resets;
use crate::mail::LinkEmail;
use crate::models::User;

/// Throttles by email even when no account has it, so the response never reveals who is registered.
pub async fn send_password_reset_link(email: &str) -> laravel::Result<LinkCooldown> {
    let cooldown = throttle_link_email(&format!("password-reset:{email}")).await?;
    if let LinkCooldown::Waiting { .. } = cooldown {
        return Ok(cooldown);
    }
    let Some(user) = User::query().filter(User::email.eq(email)).first().await? else {
        return Ok(cooldown);
    };

    let token = str::random(64);
    cache::put(&format!("password-reset:{token}"), user.id, 5.minutes()).await?;

    mail::to(&user)
        .queue(LinkEmail {
            subject: "Reset your password".into(),
            greeting: format!("Hi {},", user.name),
            intro: "We got a request to reset the password on your account.".into(),
            button: "Reset password".into(),
            url: route!(password_resets::create, token = &token, email = email)?,
            outro: "If you didn't ask for this, you can ignore this email.".into(),
        })
        .await?;

    Ok(cooldown)
}
