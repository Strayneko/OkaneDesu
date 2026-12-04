use laravel::model::update;
use laravel::time::Timestamp;

use crate::models::EmailMessage;

pub async fn purge_expired_email_bodies() -> laravel::Result<()> {
    update!(EmailMessage::query().filter(EmailMessage::body_purge_at.lt(laravel::now().timestamp())) {
        body: None::<String>,
        body_purge_at: None::<Timestamp>,
    })
    .await?;

    Ok(())
}
