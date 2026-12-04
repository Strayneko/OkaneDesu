use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::User;
use crate::models::financial_account::owner_only;

#[model]
pub struct Merchant {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub normalized_name: String,
    pub default_category_id: Option<u64>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct MerchantPolicy;

#[policy]
impl MerchantPolicy {
    pub fn manage(user: &User, merchant: &Merchant) -> Access {
        owner_only(user, merchant.user_id)
    }
}
