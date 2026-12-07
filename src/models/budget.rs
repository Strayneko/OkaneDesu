use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::financial_account::owner_only;
use crate::models::{Category, User};

#[model]
pub struct Budget {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub period_start: Date,
    pub period_end: Date,
    #[default]
    pub currency: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct BudgetCategory {
    pub id: u64,
    pub budget_id: u64,
    pub category_id: u64,
    #[column("limit")]
    pub amount_limit: Decimal,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub budget: BelongsTo<Budget>,
    #[belongs_to]
    pub category: BelongsTo<Category>,
}

pub struct BudgetPolicy;

#[policy]
impl BudgetPolicy {
    pub fn manage(user: &User, budget: &Budget) -> Access {
        owner_only(user, budget.user_id)
    }
}

#[factory(Budget)]
pub struct BudgetFactory;

impl BudgetFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<Budget> {
        let start = laravel::now().date().first_of_month();

        create!(Budget {
            user: User::factory(),
            name: "Monthly budget",
            period_start: start,
            period_end: start.last_of_month(),
        })
    }
}
