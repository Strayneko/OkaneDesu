use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use crate::banks;
use crate::models::{EmailMessage, EmailStatus, User};

use super::integrations::inbox;
use super::users::seeded_users;

pub(super) const SENDER: &str = "bca@bca.co.id";
/// Processed emails; the transactions seeder records one transaction for each.
pub(super) const PROCESSED: usize = 24;

const SUBJECTS: [&str; 3] = [
    "QRIS Payment Notification",
    "Internet Transaction Journal",
    "Transfer Notification",
];

#[seeder]
pub async fn email_messages() -> laravel::Result<()> {
    super::integrations().await?;
    for user in seeded_users().await? {
        seed_email_messages(user).await?;
    }

    Ok(())
}

async fn seed_email_messages(user: User) -> laravel::Result<()> {
    let integration = inbox(&user).await?;
    let now = laravel::now();
    let (parser, parser_version) = banks::find("bca").expect("BCA is a registered bank").parser();

    for index in 0..PROCESSED {
        let received = now.minus(((index * 85 / PROCESSED) as i64 + 1).days()).minus(5.hours());
        create!(EmailMessage {
            integration: &integration,
            gmail_message_id: format!("dummy-mail-{}", index + 1),
            thread_id: format!("dummy-thread-{}", index + 1),
            sender: SENDER,
            bank: "bca",
            subject: SUBJECTS[index % SUBJECTS.len()],
            received_at: received.timestamp(),
            parser: parser,
            parser_version: parser_version,
            status: EmailStatus::Processed,
            processed_at: received.plus(1.minutes()).timestamp(),
        })
        .await?;
    }

    let promo = now.minus(10.days());
    create!(EmailMessage {
        integration: &integration,
        gmail_message_id: "dummy-mail-promo",
        sender: "promo@bca.co.id",
        bank: "bca",
        subject: "Cashback 20% with BCA credit cards",
        received_at: promo.timestamp(),
        status: EmailStatus::Ignored,
        error: "Not from the configured MyBCA sender.",
        processed_at: promo.plus(1.minutes()).timestamp(),
    })
    .await?;

    let duplicate = now.minus(2.days());
    create!(EmailMessage {
        integration: &integration,
        gmail_message_id: "dummy-mail-duplicate",
        sender: SENDER,
        bank: "bca",
        subject: SUBJECTS[0],
        received_at: duplicate.timestamp(),
        parser: parser,
        parser_version: parser_version,
        status: EmailStatus::Duplicate,
        processed_at: duplicate.plus(1.minutes()).timestamp(),
    })
    .await?;

    Ok(())
}
