use laravel::queue::{Queueable, job};

use crate::actions;
use crate::models::EmailMessage;

#[derive(Queueable)]
pub struct ProcessEmail {
    pub email_message_id: u64,
}

#[job(tries = 5, backoff = [30.seconds(), 2.minutes(), 8.minutes(), 30.minutes()], timeout = 2.minutes())]
impl ProcessEmail {
    async fn handle(self) -> laravel::Result<()> {
        // A disconnect removes the email along with its integration.
        let Some(email) = EmailMessage::find(self.email_message_id).await? else {
            return Ok(());
        };

        actions::ingestion::process_email(email).await
    }

    async fn failed(self, error: &laravel::Error) -> laravel::Result<()> {
        let Some(email) = EmailMessage::find(self.email_message_id).await? else {
            return Ok(());
        };

        actions::ingestion::fail_email_processing(email, error).await
    }
}
