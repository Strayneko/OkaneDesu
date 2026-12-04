use laravel::model::update;
use laravel::prelude::*;

use crate::actions::integrations::{ensure_fresh_gmail_token, resolve_import_window, store_new_gmail_messages};
use crate::gmail;
use crate::models::{Integration, IntegrationSender, SyncKind, SyncRun};

pub async fn import_gmail_messages(
    integration: &mut Integration,
    run: &SyncRun,
    kind: SyncKind,
    senders: &[IntegrationSender],
) -> laravel::Result<u64> {
    let token = ensure_fresh_gmail_token(integration).await?;

    // Taken before listing, so mail arriving mid-import is picked up by the next incremental sync.
    let profile = gmail::get_profile(&token).await?;

    let (since, until) = match (kind, integration.last_synced_at) {
        (SyncKind::Resync, Some(last_synced_at)) => (last_synced_at - 48.hours(), None),
        _ => resolve_import_window(integration)?,
    };
    // Epoch seconds, so the window isn't rounded to whole days in Gmail's own timezone.
    let from: Vec<&str> = senders.iter().map(|sender| sender.sender.as_str()).collect();
    let mut query = format!("from:({}) after:{}", from.join(" OR "), since.as_second());
    if let Some(until) = until {
        query.push_str(&format!(" before:{}", until.as_second()));
    }

    let mut stored = 0;
    let mut page_token: Option<String> = None;
    loop {
        let page = gmail::list_messages(&token, &query, page_token.as_deref()).await?;
        let ids = page.messages.into_iter().map(|message| message.id).collect();
        stored += store_new_gmail_messages(integration, run, &token, ids, senders).await?;

        page_token = page.next_page_token;
        if page_token.is_none() {
            break;
        }
    }

    update!(integration {
        history_id: profile.history_id
    })
    .await?;

    Ok(stored)
}
