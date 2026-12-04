use laravel::model::create;

use crate::actions::categories::ensure_unique_category_name;
use crate::http::handlers::categories::CategoryInput;
use crate::models::{Category, User};

pub async fn create_category(user: &User, input: CategoryInput) -> laravel::Result<Category> {
    ensure_unique_category_name(user, &input.name, None).await?;

    create!(Category { user: user, ..input }).await
}
