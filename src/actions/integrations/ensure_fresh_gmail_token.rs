use laravel::http::client::Error;
use laravel::model::update;
use laravel::prelude::*;

use crate::actions::auth::ensure_not_demo_account;
use crate::config::services::Gmail;
use crate::gmail;
use crate::models::{Integration, IntegrationStatus, User};

const REVOKED: &str = "Google access was revoked. Reconnect Gmail.";

pub async fn ensure_fresh_gmail_token(integration: &mut Integration) -> laravel::Result<String> {
    let owner = User::query().find(integration.user_id).await?.or_abort(404)?;
    ensure_not_demo_account(&owner)?;

    let token = integration.token.clone().into_inner();
    let fresh_until = laravel::now().plus(1.minute()).timestamp();
    if token.expires_at.is_some_and(|expires_at| expires_at > fresh_until) {
        return Ok(token.access);
    }

    let config = laravel::config().section::<Gmail>().clone();
    let (Some(client_id), Some(client_secret), Some(refresh)) =
        (&config.client_id, &config.client_secret, &token.refresh)
    else {
        return Err(laravel::Error::msg(
            "Google client credentials or the refresh token are missing",
        ));
    };

    let refreshed = match gmail::refresh_token(client_id, client_secret, refresh).await {
        Ok(refreshed) => refreshed,
        Err(Error::Status(response)) if is_invalid_grant(&response.text()) => {
            update!(integration {
                status: IntegrationStatus::Revoked,
                last_error: REVOKED,
            })
            .await?;
            return Err(laravel::Error::msg(REVOKED));
        }
        Err(error) => return Err(error.into()),
    };

    let mut token = token;
    token.access = refreshed.access_token;
    token.expires_at = Some(laravel::now().plus(refreshed.expires_in.seconds()).timestamp());
    let access = token.access.clone();
    update!(integration { token: token }).await?;

    Ok(access)
}

fn is_invalid_grant(body: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(body).is_ok_and(|body| body["error"] == "invalid_grant")
}
