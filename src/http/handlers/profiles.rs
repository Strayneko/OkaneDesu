use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileInput {
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn edit() -> Page {
    head::merge(Head::new().title("Settings"));

    inertia::render("settings/Edit", props! {})
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<ProfileInput>,
) -> laravel::Result<Redirect> {
    actions::auth::update_user_name(&mut user, &input.name).await?;

    Ok(redirect!(edit).with("status", "Name saved."))
}
