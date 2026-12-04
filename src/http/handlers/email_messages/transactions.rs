use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::email_messages;
use crate::http::handlers::transactions::TransactionInput;
use crate::models::{EmailMessage, User};

pub async fn store(
    Authenticated(user): Authenticated<User>,
    email: EmailMessage,
    Valid(input): Valid<TransactionInput>,
) -> laravel::Result<Redirect> {
    email_messages::authorize(&user, &email).await?;

    actions::ingestion::record_email_by_hand(&user, email, input).await?;

    Ok(redirect!(email_messages::index).with("status", "Transaction recorded."))
}
