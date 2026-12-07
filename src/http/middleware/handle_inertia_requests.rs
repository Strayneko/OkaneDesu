use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{EmailMessage, EmailStatus, Integration, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let review_count = match &user {
            Some(user) => review_count(user).await?,
            None => 0,
        };

        Ok(props! {
            name => laravel::config().app.name.clone(),
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            resend_in => request.session().ok().and_then(|session| session.get::<i64>("resend_in")),
            auth => serde_json::json!({ "user": user }),
            review_count => review_count,
            is_demo => user.as_ref().is_some_and(User::is_demo),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}

async fn review_count(user: &User) -> laravel::Result<u64> {
    let integration_ids: Vec<u64> = Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .pluck(Integration::id)
        .await?;
    if integration_ids.is_empty() {
        return Ok(0);
    }
    EmailMessage::query()
        .filter(EmailMessage::integration_id.is_in(&integration_ids))
        .filter(EmailMessage::status.is_in([EmailStatus::NeedsReview, EmailStatus::Failed]))
        .count()
        .await
}
