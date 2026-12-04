pub mod dismissals;
pub mod reprocessings;

use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{EmailMessage, EmailStatus, Integration, IntegrationPolicy, User};

/// The review queue: emails that need a person, newest first.
pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Review"));

    let integration_ids: Vec<u64> = Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .pluck(Integration::id)
        .await?;
    let emails = EmailMessage::query()
        .filter(EmailMessage::integration_id.is_in(&integration_ids))
        .filter(EmailMessage::status.is_in([EmailStatus::NeedsReview, EmailStatus::Failed]))
        .order_by(EmailMessage::received_at.desc())
        .limit(100)
        .get()
        .await?;

    Ok(inertia::render("email_messages/Index", props! { emails }))
}

/// Emails have no owner column, so access follows their integration.
pub(crate) async fn authorize(user: &User, email: &EmailMessage) -> laravel::Result<()> {
    let integration = Integration::find_or_fail(email.integration_id).await?;
    user.authorize(IntegrationPolicy::manage, &integration).await
}
