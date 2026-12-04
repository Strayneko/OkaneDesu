pub mod dismissals;
pub mod reprocessings;
pub mod transactions;

use std::collections::HashMap;

use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use serde::Serialize;

use crate::banks::{self, TransactionDraft};
use crate::http::handlers::transactions::choices;
use crate::models::{EmailMessage, EmailStatus, Integration, IntegrationPolicy, User};

const PER_PAGE: u64 = 10;

#[derive(Serialize)]
pub struct ReviewEmail {
    #[serde(flatten)]
    email: EmailMessage,
    draft: TransactionDraft,
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("Email review"));

    let integrations = Integration::query()
        .filter(Integration::user_id.eq(user.id))
        .get()
        .await?;
    let integration_ids: Vec<u64> = integrations.iter().map(|integration| integration.id).collect();
    // Which inbox each email came from, so the page can open it in the right Gmail account.
    let mailboxes: HashMap<u64, String> = integrations
        .into_iter()
        .map(|integration| (integration.id, integration.email))
        .collect();
    let (accounts, categories) = choices(&user).await?;
    Ok(inertia::render(
        "email_messages/Index",
        props! {
            emails => inertia::scroll_with(async move || {
                EmailMessage::query()
                    .filter(EmailMessage::integration_id.is_in(&integration_ids))
                    .filter(EmailMessage::status.is_in([EmailStatus::NeedsReview, EmailStatus::Failed]))
                    .order_by(EmailMessage::received_at.desc())
                    .order_by(EmailMessage::id.desc())
                    .cursor_paginate(PER_PAGE)
                    .await
                    .map(|page| {
                        page.map(|email| ReviewEmail {
                            draft: banks::find(&email.bank)
                                .zip(email.body.as_ref())
                                .map(|(bank, body)| bank.draft(body))
                                .unwrap_or_default(),
                            email,
                        })
                    })
            }),
            mailboxes,
            accounts,
            categories,
        },
    ))
}

/// Emails have no owner column, so access follows their integration.
pub(crate) async fn authorize(user: &User, email: &EmailMessage) -> laravel::Result<()> {
    let integration = Integration::find_or_fail(email.integration_id).await?;
    user.authorize(IntegrationPolicy::manage, &integration).await
}
