use laravel::model::update;
use laravel::prelude::*;

use crate::banks;
use crate::models::{EmailMessage, EmailStatus};

/// How long the body of an email waiting for review is kept, so it can be checked against a parser fix.
const REVIEW_RETENTION_DAYS: i64 = 30;

/// The body is kept, encrypted, only for emails a person still has to review.
pub async fn settle_email(
    email: &mut EmailMessage,
    status: EmailStatus,
    error: Option<String>,
    body: Option<&str>,
) -> laravel::Result<()> {
    let body = body.filter(|_| matches!(status, EmailStatus::NeedsReview | EmailStatus::Failed));
    let parser = banks::find(&email.bank).map(|bank| bank.parser());
    let purge_at = body.map(|_| laravel::now().plus(REVIEW_RETENTION_DAYS.days()).timestamp());

    update!(email {
        status: status,
        error: error,
        parser: parser.map(|(name, _)| name),
        parser_version: parser.map(|(_, version)| version),
        body: body.map(str::to_owned),
        body_purge_at: purge_at,
        processed_at: laravel::now().timestamp(),
    })
    .await
}
