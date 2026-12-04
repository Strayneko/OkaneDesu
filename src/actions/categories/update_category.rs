use laravel::model::update;

use crate::actions::categories::ensure_unique_category_name;
use crate::http::handlers::categories::CategoryInput;
use crate::models::{Category, User};

pub async fn update_category(user: &User, category: &mut Category, input: CategoryInput) -> laravel::Result<()> {
    ensure_unique_category_name(user, &input.name, Some(category.id)).await?;

    update!(category { ..input }).await
}
