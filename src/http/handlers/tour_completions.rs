use laravel::http::NoContent;
use laravel::prelude::*;

use crate::actions;
use crate::models::User;

/// Called when someone finishes or skips the tour.
pub async fn store(Authenticated(mut user): Authenticated<User>) -> laravel::Result<NoContent> {
    actions::auth::complete_tour(&mut user).await?;

    Ok(NoContent)
}
