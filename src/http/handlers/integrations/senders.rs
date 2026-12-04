use laravel::prelude::*;

use crate::actions;
use crate::http::handlers::integrations;
use crate::models::{Integration, IntegrationPolicy, IntegrationSender, User};
use crate::rules::KnownBank;

#[laravel::input]
#[validate(authenticated)]
pub struct SenderInput {
    #[validate(required, KnownBank)]
    pub bank: String,
    #[validate(required, email, max_length(255))]
    pub sender: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    integration: Integration,
    Valid(input): Valid<SenderInput>,
) -> laravel::Result<Redirect> {
    user.authorize(IntegrationPolicy::manage, &integration).await?;

    actions::integrations::add_sender_and_import(&integration, input).await?;

    Ok(redirect!(integrations::index).with("status", "Sender added. Importing its emails now."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    integration: Integration,
    request: Request,
) -> laravel::Result<Redirect> {
    user.authorize(IntegrationPolicy::manage, &integration).await?;
    // Named `{sender}` by the route, not `{integration_sender}`, so it isn't bound as an argument...
    let sender: IntegrationSender = request.model("sender").await?;
    if sender.integration_id != integration.id {
        laravel::abort!(404);
    }

    actions::integrations::remove_integration_sender(sender).await?;

    Ok(redirect!(integrations::index).with("status", "Sender removed."))
}
