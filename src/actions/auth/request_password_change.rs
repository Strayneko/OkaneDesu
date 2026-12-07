use laravel::hash::{self, Password};
use laravel::prelude::*;
use laravel::{cache, mail, str};
use serde::{Deserialize, Serialize};

use crate::actions::auth::{LinkCooldown, ensure_not_demo_account, throttle_link_email};
use crate::http::handlers::password_changes;
use crate::mail::LinkEmail;
use crate::models::User;

#[derive(Serialize, Deserialize)]
pub struct PendingPasswordChange {
    pub user_id: u64,
    pub password_hash: String,
}

/// Holds the new password's hash until the user confirms it from the link we email them.
pub async fn request_password_change(user: &User, password: &Password) -> laravel::Result<LinkCooldown> {
    ensure_not_demo_account(user)?;

    let cooldown = throttle_link_email(&format!("password-change:{}", user.id)).await?;
    if let LinkCooldown::Waiting { .. } = cooldown {
        return Ok(cooldown);
    }

    let token = str::random(64);
    let pending = PendingPasswordChange {
        user_id: user.id,
        password_hash: hash::make(password).await?.into_string(),
    };
    cache::put(&format!("password-change:{token}"), pending, 5.minutes()).await?;

    mail::to(user)
        .queue(LinkEmail {
            subject: "Confirm your new password".into(),
            greeting: format!("Hi {},", user.name),
            intro: "Someone asked to change the password on your account. Your old password keeps working until you confirm.".into(),
            button: "Confirm new password".into(),
            url: route!(password_changes::show, token = &token)?,
            outro: "If you didn't ask for this, ignore this email and change your password, because someone knows your current one.".into(),
        })
        .await?;

    Ok(cooldown)
}
