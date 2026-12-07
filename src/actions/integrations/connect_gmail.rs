use laravel::auth::social;
use laravel::model::{create, update};

use crate::actions::auth::ensure_not_demo_account;
use crate::models::{Integration, IntegrationProvider, IntegrationStatus, User};

pub const GMAIL_READONLY: &str = "https://www.googleapis.com/auth/gmail.readonly";

pub enum GmailConnection {
    Connected(Box<Integration>),
    MissingScope,
    MissingRefreshToken,
    MissingEmail,
}

/// Reconnecting the same mailbox replaces its token instead of adding a second row.
pub async fn connect_gmail(user: &User, profile: social::User) -> laravel::Result<GmailConnection> {
    ensure_not_demo_account(user)?;
    if !profile.token.scopes.iter().any(|scope| scope == GMAIL_READONLY) {
        return Ok(GmailConnection::MissingScope);
    }
    if profile.token.refresh.is_none() {
        return Ok(GmailConnection::MissingRefreshToken);
    }
    let Some(email) = profile.email.map(|email| email.address.to_lowercase()) else {
        return Ok(GmailConnection::MissingEmail);
    };

    let existing = Integration::first_where(
        Integration::user_id.eq(user.id)
            & Integration::provider.eq(IntegrationProvider::Gmail)
            & Integration::email.eq(&email),
    )
    .await?;

    let integration = match existing {
        Some(mut integration) => {
            update!(integration {
                token: profile.token,
                status: IntegrationStatus::Active,
                last_error: None::<String>,
            })
            .await?;
            integration
        }
        None => {
            create!(Integration {
                user_id: user.id,
                provider: IntegrationProvider::Gmail,
                email: &email,
                token: profile.token,
            })
            .await?
        }
    };

    Ok(GmailConnection::Connected(Box::new(integration)))
}
