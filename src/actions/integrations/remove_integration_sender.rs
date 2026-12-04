use crate::models::IntegrationSender;

/// Emails already imported from it stay, and pending ones are still read by their bank.
pub async fn remove_integration_sender(sender: IntegrationSender) -> laravel::Result<()> {
    sender.delete().await
}
