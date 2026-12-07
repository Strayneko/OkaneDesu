use std::collections::HashMap;

use laravel::db::seeder;

use crate::actions;
use crate::models::{Category, User};

use super::users::seeded_users;

#[seeder]
pub async fn categories() -> laravel::Result<()> {
    super::users().await?;
    for user in seeded_users().await? {
        actions::categories::seed_default_categories(&user).await?;
    }

    Ok(())
}

pub(super) async fn category_ids(user: &User) -> laravel::Result<HashMap<String, u64>> {
    let categories = Category::query().filter(Category::user_id.eq(user.id)).get().await?;

    Ok(categories
        .into_iter()
        .map(|category| (category.name, category.id))
        .collect())
}
