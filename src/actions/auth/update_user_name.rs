use laravel::model::update;

use crate::actions::auth::ensure_not_demo_account;
use crate::models::User;

pub async fn update_user_name(user: &mut User, name: &str) -> laravel::Result<()> {
    ensure_not_demo_account(user)?;

    update!(user { name: name }).await
}
