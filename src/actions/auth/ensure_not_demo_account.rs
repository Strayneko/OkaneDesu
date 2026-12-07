use crate::models::User;

/// The shared demo login must never reach Gmail or change its own name or password.
pub fn ensure_not_demo_account(user: &User) -> laravel::Result<()> {
    laravel::abort_if(user.is_demo(), 403)
}
