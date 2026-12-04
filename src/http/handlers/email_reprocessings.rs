use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::email_messages;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct BulkReprocessInput {
    /// Reprocess every email waiting for review, ignoring `ids`.
    #[serde(default)]
    pub all: bool,
    #[serde(default)]
    pub ids: Vec<u64>,
}

/// Other users' emails are skipped.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<BulkReprocessInput>,
) -> laravel::Result<Redirect> {
    let ids = (!input.all).then_some(input.ids.as_slice());

    let count = actions::ingestion::reprocess_review_emails(&user, ids).await?;

    let status = match count {
        1 => "1 email sent back to the parser.".to_owned(),
        count => format!("{count} emails sent back to the parser."),
    };
    Ok(redirect!(email_messages::index).with("status", status))
}
