use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::models::{Category, CategoryKind, CategoryPolicy, User};

#[laravel::input(fills = Category)]
#[validate(authenticated)]
pub struct CategoryInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required)]
    pub kind: CategoryKind,
    #[validate(hex_color)]
    pub color: Option<String>,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Categories"));

    let categories = Category::query()
        .filter(Category::user_id.eq(user.id))
        .order_by(Category::kind)
        .order_by(Category::name)
        .get()
        .await?;

    Ok(inertia::render("categories/Index", props! { categories }))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<CategoryInput>,
) -> laravel::Result<Redirect> {
    actions::categories::create_category(&user, input).await?;

    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut category: Category,
    Valid(input): Valid<CategoryInput>,
) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::manage, &category).await?;
    actions::categories::update_category(&user, &mut category, input).await?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, category: Category) -> laravel::Result<Redirect> {
    user.authorize(CategoryPolicy::manage, &category).await?;

    actions::categories::delete_category(category).await?;

    Ok(redirect!(index))
}
