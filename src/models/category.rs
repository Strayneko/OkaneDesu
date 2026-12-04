use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::models::financial_account::owner_only;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum CategoryKind {
    Expense,
    Income,
}

#[model]
pub struct Category {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub kind: CategoryKind,
    pub color: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct CategoryPolicy;

#[policy]
impl CategoryPolicy {
    pub fn manage(user: &User, category: &Category) -> Access {
        owner_only(user, category.user_id)
    }
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            user: User::factory(),
            name: fake.unique().word(),
            kind: CategoryKind::Expense,
        })
    }
}
