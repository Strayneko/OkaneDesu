use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::email_messages;
use crate::models::{EmailMessage, User};

pub async fn store(Authenticated(user): Authenticated<User>, email: EmailMessage) -> laravel::Result<Redirect> {
    email_messages::authorize(&user, &email).await?;

    actions::ingestion::reprocess_email(email).await?;

    Ok(redirect!(email_messages::index).with("status", "Email sent back to the parser."))
}
