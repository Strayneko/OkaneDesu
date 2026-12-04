use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use crate::actions::integrations::{GmailConnection, connect_gmail};
use crate::http::handlers::integrations;
use crate::jobs::SyncGmail;
use crate::models::{SyncKind, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let profile = match social::user(Provider::GOOGLE).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(back("Gmail was not connected.")),
        Err(error) => return Err(error.into()),
    };

    let message = match connect_gmail(&user, profile).await? {
        GmailConnection::Connected(integration) => {
            SyncGmail {
                integration_id: integration.id,
                kind: SyncKind::Initial,
                scheduled: false,
            }
            .dispatch()
            .await?;
            "Gmail connected. Importing your MyBCA emails in the background."
        }
        GmailConnection::MissingScope => "Gmail read access was not granted. Connect again and allow it.",
        GmailConnection::MissingRefreshToken => {
            "Google did not grant offline access. Remove OkaneDesu from your Google account's third-party access, then connect again."
        }
        GmailConnection::MissingEmail => "Google did not share the account's email address.",
    };

    Ok(back(message))
}

fn back(message: &str) -> Redirect {
    redirect!(integrations::index).with("status", message)
}
