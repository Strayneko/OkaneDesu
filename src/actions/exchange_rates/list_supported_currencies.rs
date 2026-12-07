use std::collections::HashMap;

use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;

use crate::actions::exchange_rates::UNAVAILABLE_KEY;
use crate::config::services::CurrencyRates;

/// The currency codes the rates API publishes, cached for a day per API.
pub async fn list_supported_currencies() -> laravel::Result<Vec<String>> {
    let Some(api) = CurrencyRates::api_url() else {
        return Ok(Vec::new());
    };

    let listed = cache::remember(&format!("exchange_rates:currencies:{api}"), 1.day(), async || {
        let names: HashMap<String, String> = client::get(format!("{api}/currencies"))
            .timeout(10.seconds())
            .ensure_successful()
            .await?
            .json()?;
        Ok(names.into_keys().collect::<Vec<String>>())
    })
    .await;
    if listed.is_err() {
        cache::put(UNAVAILABLE_KEY, true, 5.minutes()).await?;
    }

    listed
}
