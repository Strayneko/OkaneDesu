use laravel::db;

use crate::actions::ingestion::{Rejection, parse_mybca_email, record_parsed_transaction, settle_email};
use crate::actions::integrations::ensure_fresh_gmail_token;
use crate::config::services::Gmail;
use crate::gmail;
use crate::models::{EmailMessage, EmailStatus, Integration, IntegrationStatus, User};

/// Fetches a pending email from Gmail, checks it really comes from MyBCA, and turns it into a transaction.
pub async fn process_email(mut email: EmailMessage) -> laravel::Result<()> {
    if email.status != EmailStatus::Pending {
        return Ok(());
    }
    // A disconnected or revoked account leaves the email pending until the next sync after reconnecting.
    let mut integration = Integration::find_or_fail(email.integration_id).await?;
    if integration.status != IntegrationStatus::Active {
        return Ok(());
    }

    let sender = laravel::config()
        .section::<Gmail>()
        .mybca_sender
        .clone()
        .map(|sender| sender.trim().to_lowercase())
        .unwrap_or_default();
    if sender.is_empty() || email.sender != sender {
        let error = "Not from the configured MyBCA sender.".to_owned();
        return settle_email(&mut email, EmailStatus::Ignored, Some(error), None).await;
    }

    let token = ensure_fresh_gmail_token(&mut integration).await?;
    let message = gmail::get_message(&token, &email.gmail_message_id).await?;

    let signed = message
        .header("Authentication-Results")
        .is_some_and(|results| dkim_passed(results, &sender));
    if !signed {
        let error = "Gmail did not confirm a valid DKIM signature from the sender's domain.".to_owned();
        return settle_email(&mut email, EmailStatus::NeedsReview, Some(error), None).await;
    }

    let Some(body) = message.body() else {
        let error = "The email has no readable body.".to_owned();
        return settle_email(&mut email, EmailStatus::NeedsReview, Some(error), None).await;
    };

    let parsed = match parse_mybca_email(&body, email.received_at) {
        Ok(parsed) => parsed,
        Err(Rejection::Ignore(reason)) => {
            return settle_email(&mut email, EmailStatus::Ignored, Some(reason), None).await;
        }
        Err(Rejection::Review(reason)) => {
            return settle_email(&mut email, EmailStatus::NeedsReview, Some(reason), Some(&body)).await;
        }
    };

    let user = User::find_or_fail(integration.user_id).await?;
    db::transaction(async |_| {
        let (status, reason) = record_parsed_transaction(&user, &email, &parsed).await?;
        settle_email(&mut email, status, reason, Some(&body)).await
    })
    .await
}

/// Looks for `dkim=pass` signed by the sender's domain (or a subdomain) in Gmail's `Authentication-Results`.
fn dkim_passed(results: &str, sender: &str) -> bool {
    let Some((_, domain)) = sender.rsplit_once('@') else {
        return false;
    };
    let signed_by = |signer: &str| {
        let signer = signer.trim_start_matches('@').to_lowercase();
        signer == domain || signer.ends_with(&format!(".{domain}"))
    };

    results.split(';').any(|clause| {
        let mut words = clause.split_whitespace();
        words
            .next()
            .is_some_and(|result| result.eq_ignore_ascii_case("dkim=pass"))
            && words.any(|word| {
                word.strip_prefix("header.i=")
                    .or_else(|| word.strip_prefix("header.d="))
                    .is_some_and(signed_by)
            })
    })
}
