use laravel::model::create;
use laravel::validation::invalid;

use crate::http::handlers::integrations::senders::SenderInput;
use crate::models::{Integration, IntegrationSender};

/// An address is read by one bank only, so it can't be added to the same inbox twice.
pub async fn add_integration_sender(
    integration: &Integration,
    input: SenderInput,
) -> laravel::Result<IntegrationSender> {
    let sender = input.sender.trim().to_lowercase();

    let taken = IntegrationSender::query()
        .filter(IntegrationSender::integration_id.eq(integration.id))
        .filter(IntegrationSender::sender.eq(&sender))
        .exists()
        .await?;
    if taken {
        invalid!(sender => "This address is already imported from this inbox.");
    }

    create!(IntegrationSender {
        integration_id: integration.id,
        bank: input.bank,
        sender: sender,
    })
    .await
}
