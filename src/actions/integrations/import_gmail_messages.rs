use laravel::model::update;
use laravel::prelude::*;

use crate::actions::integrations::{ensure_fresh_gmail_token, store_new_gmail_messages};
use crate::config::services::Gmail;
use crate::gmail;
use crate::models::{Integration, SyncKind};

/// The initial import and the resync after an expired history cursor: search by sender and date, page by page.
pub async fn import_gmail_messages(
    integration: &mut Integration,
    kind: SyncKind,
    sender: &str,
) -> laravel::Result<u64> {
    let token = ensure_fresh_gmail_token(integration).await?;

    // Taken before listing, so mail arriving mid-import is picked up by the next incremental sync.
    let profile = gmail::get_profile(&token).await?;

    let import_days = laravel::config().section::<Gmail>().import_days;
    let default_since = laravel::now().minus(import_days.days()).timestamp();
    let since = match (kind, integration.last_synced_at) {
        (SyncKind::Resync, Some(last_synced_at)) => last_synced_at - 48.hours(),
        _ => default_since,
    };
    let query = format!("from:({sender}) after:{}", since.strftime("%Y/%m/%d"));

    let mut stored = 0;
    let mut page_token: Option<String> = None;
    loop {
        let page = gmail::list_messages(&token, &query, page_token.as_deref()).await?;
        let ids = page.messages.into_iter().map(|message| message.id).collect();
        stored += store_new_gmail_messages(integration, &token, ids, sender).await?;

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
