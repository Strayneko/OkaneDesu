use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Merchant, User};

use super::categories::category_ids;
use super::users::seeded_users;

pub(super) const MERCHANTS: [(&str, &str); 8] = [
    ("Indomaret", "Groceries"),
    ("Alfamart", "Groceries"),
    ("Kopi Kenangan", "Food & Beverage"),
    ("Warung Padang Sederhana", "Food & Beverage"),
    ("Grab", "Transportation"),
    ("Tokopedia", "Shopping"),
    ("PLN", "Utilities"),
    ("Netflix", "Entertainment"),
];

#[seeder]
pub async fn merchants() -> laravel::Result<()> {
    super::categories().await?;
    for user in seeded_users().await? {
        seed_merchants(user).await?;
    }

    Ok(())
}

async fn seed_merchants(user: User) -> laravel::Result<()> {
    let categories = category_ids(&user).await?;

    for (name, category) in MERCHANTS {
        create!(Merchant {
            user: &user,
            name: name,
            normalized_name: name.to_lowercase(),
            default_category_id: categories.get(category).copied(),
        })
        .await?;
    }

    Ok(())
}
