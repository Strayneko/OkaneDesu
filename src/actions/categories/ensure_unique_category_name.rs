use laravel::validation::invalid;

use crate::models::{Category, User};

pub async fn ensure_unique_category_name(user: &User, name: &str, ignore: Option<u64>) -> laravel::Result<()> {
    let taken = Category::query()
        .filter(Category::user_id.eq(user.id))
        .filter(Category::name.eq(name))
        .filter(ignore.map(|id| Category::id.ne(id)))
        .exists()
        .await?;

    if taken {
        invalid!(name => "You already have a category with this name.");
    }

    Ok(())
}
