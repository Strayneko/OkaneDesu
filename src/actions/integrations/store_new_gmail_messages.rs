use laravel::db::{self, values};
use laravel::time::Timestamp;

use crate::gmail;
use crate::models::{EmailMessage, Integration, IntegrationSender, SyncRun};

pub async fn store_new_gmail_messages(
    integration: &Integration,
    run: &SyncRun,
    token: &str,
    ids: Vec<String>,
    senders: &[IntegrationSender],
) -> laravel::Result<u64> {
    if ids.is_empty() {
        return Ok(0);
    }

    let known: Vec<String> = EmailMessage::query()
        .filter(EmailMessage::integration_id.eq(integration.id))
        .filter(EmailMessage::gmail_message_id.is_in(&ids))
        .pluck(EmailMessage::gmail_message_id)
        .await?;

    let now = laravel::now().timestamp();
    let mut rows = Vec::new();
    for id in ids.iter().filter(|id| !known.contains(id)) {
        let message = gmail::get_message_metadata(token, id).await?;
        let from = gmail::sender_address(message.header("From").unwrap_or_default());
        let Some(sender) = senders.iter().find(|sender| sender.sender == from) else {
            continue;
        };

        let subject: String = message
            .header("Subject")
            .unwrap_or_default()
            .chars()
            .take(1000)
            .collect();
        rows.push(values! {
            integration_id: integration.id,
            sync_run_id: run.id,
            gmail_message_id: message.id,
            thread_id: message.thread_id,
            sender: from,
            bank: sender.bank.clone(),
            subject: subject,
            received_at: Timestamp::from_millisecond(message.internal_date.parse()?)?,
            status: "pending",
            created_at: now,
            updated_at: now,
        });
    }

    if rows.is_empty() {
        return Ok(0);
    }

    // The unique (integration_id, gmail_message_id) index makes a concurrent or repeated run harmless.
    db::table("email_messages").insert_or_ignore(rows).await
}
