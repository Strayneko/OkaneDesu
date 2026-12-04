use laravel::http::client::Error;
use laravel::model::update;

use crate::actions::integrations::{ensure_fresh_gmail_token, store_new_gmail_messages};
use crate::gmail;
use crate::models::{Integration, IntegrationSender, SyncRun};

/// Returns `None` when there is no usable history cursor, so the caller must resync instead.
pub async fn import_gmail_history(
    integration: &mut Integration,
    run: &SyncRun,
    senders: &[IntegrationSender],
) -> laravel::Result<Option<u64>> {
    let Some(start) = integration.history_id.clone() else {
        return Ok(None);
    };
    let token = ensure_fresh_gmail_token(integration).await?;

    let mut ids = Vec::new();
    let mut latest = start.clone();
    let mut page_token: Option<String> = None;
    loop {
        let page = match gmail::list_history(&token, &start, page_token.as_deref()).await {
            Ok(page) => page,
            Err(Error::Status(response)) if response.status() == 404 => return Ok(None),
            Err(error) => return Err(error.into()),
        };

        ids.extend(
            page.history
                .into_iter()
                .flat_map(|history| history.messages_added)
                .map(|added| added.message.id),
        );
        if let Some(history_id) = page.history_id {
            latest = history_id;
        }

        page_token = page.next_page_token;
        if page_token.is_none() {
            break;
        }
    }

    ids.dedup();
    let stored = store_new_gmail_messages(integration, run, &token, ids, senders).await?;

    // Saved only after the rows are in, so a crash re-reads the same window.
    update!(integration { history_id: latest }).await?;

    Ok(Some(stored))
}
