use laravel::cache;
use laravel::hash::PasswordHash;
use laravel::model::update;

use crate::actions::auth::ensure_not_demo_account;
use crate::actions::auth::request_password_change::PendingPasswordChange;
use crate::models::User;

/// Applies a pending change once; every session, including this one, must log in again.
pub async fn confirm_password_change(token: &str) -> laravel::Result<bool> {
    let Some(pending) = cache::pull::<PendingPasswordChange>(&format!("password-change:{token}")).await? else {
        return Ok(false);
    };
    let Some(mut user) = User::query().find(pending.user_id).await? else {
        return Ok(false);
    };
    ensure_not_demo_account(&user)?;

    update!(user {
        password: PasswordHash::from(pending.password_hash)
    })
    .await?;

    Ok(true)
}
