use laravel::cache;
use laravel::hash::Password;
use laravel::model::update;

use crate::actions::auth::ensure_not_demo_account;
use crate::models::User;

/// Uses up the link; the new hash signs the user out everywhere.
pub async fn reset_forgotten_password(token: &str, password: &Password) -> laravel::Result<bool> {
    let Some(user_id) = cache::pull::<u64>(&format!("password-reset:{token}")).await? else {
        return Ok(false);
    };
    let Some(mut user) = User::query().find(user_id).await? else {
        return Ok(false);
    };
    ensure_not_demo_account(&user)?;

    update!(user { password: password }).await?;

    Ok(true)
}
