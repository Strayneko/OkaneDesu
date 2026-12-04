use laravel::model::update;

use crate::models::User;

pub async fn update_user_name(user: &mut User, name: &str) -> laravel::Result<()> {
    update!(user { name: name }).await
}
