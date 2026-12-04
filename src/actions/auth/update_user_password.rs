use laravel::auth::Auth;
use laravel::hash::Password;

use crate::models::User;

/// Keeps this device signed in and signs out every other session.
pub async fn update_user_password(auth: &Auth<User>, password: &Password) -> laravel::Result<()> {
    auth.update_password(password).await
}
