use laravel::cache;
use laravel::model::update;

use crate::models::User;

/// Marks the email verified once per link; a used or expired link returns false.
pub async fn verify_user_email(user_id: u64, token: &str) -> laravel::Result<bool> {
    if cache::pull::<u64>(&format!("verify-email:{token}")).await? != Some(user_id) {
        return Ok(false);
    }
    let Some(mut user) = User::query().find(user_id).await? else {
        return Ok(false);
    };

    update!(user {
        email_verified_at: laravel::now()
    })
    .await?;

    Ok(true)
}
