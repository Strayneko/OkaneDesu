use laravel::prelude::*;
use laravel::{cache, mail, str};

use crate::actions::auth::{LinkCooldown, throttle_link_email};
use crate::http::handlers::verified_emails;
use crate::mail::LinkEmail;
use crate::models::User;

pub async fn send_verification_link(user: &User) -> laravel::Result<LinkCooldown> {
    let cooldown = throttle_link_email(&format!("verify-email:{}", user.id)).await?;
    if let LinkCooldown::Waiting { .. } = cooldown {
        return Ok(cooldown);
    }

    let token = str::random(64);
    cache::put(&format!("verify-email:{token}"), user.id, 5.minutes()).await?;

    mail::to(user)
        .queue(LinkEmail {
            subject: "Verify your email address".into(),
            greeting: format!("Hi {},", user.name),
            intro: "Confirm this is your email address to start using OkaneDesu.".into(),
            button: "Verify email".into(),
            url: route!(verified_emails::show, id = user.id, hash = &token)?,
            outro: "If you didn't create an account, you can ignore this email.".into(),
        })
        .await?;

    Ok(cooldown)
}
