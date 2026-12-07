use std::collections::HashMap;

use laravel::cache;
use laravel::http::client;
use laravel::model::row;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use serde::Deserialize;

use crate::config::services::CurrencyRates;
use crate::models::ExchangeRate;

/// Set for a few minutes after the rates API fails, so saves stop calling it during an outage.
pub const UNAVAILABLE_KEY: &str = "exchange_rates:unavailable";

#[derive(Deserialize)]
struct Rates {
    date: Date,
    rates: HashMap<String, Decimal>,
}

/// Fetches the rates from `base` into `quotes` (the latest, or those of the working day on or before `on`) and stores them.
pub async fn store_exchange_rates(base: &str, quotes: &[String], on: Option<Date>) -> laravel::Result<()> {
    if quotes.is_empty() {
        return Ok(());
    }
    let Some(api) = CurrencyRates::api_url() else {
        return Err(laravel::Error::msg("CURRENCY_RATE_API isn't set"));
    };
    let day = on.map_or("latest".to_owned(), |on| on.to_string());

    let fetched = client::get(format!("{api}/{day}?base={base}&symbols={}", quotes.join(",")))
        .timeout(10.seconds())
        .ensure_successful()
        .await
        .and_then(|response| response.json::<Rates>());
    let fetched = match fetched {
        Ok(fetched) => fetched,
        Err(error) => {
            cache::put(UNAVAILABLE_KEY, true, 5.minutes()).await?;
            return Err(error.into());
        }
    };

    let rows = fetched.rates.into_iter().map(|(quote, rate)| {
        row!(ExchangeRate {
            base: base,
            quote: quote,
            rate: rate,
            rated_on: fetched.date,
        })
    });
    ExchangeRate::upsert(
        rows,
        (ExchangeRate::base, ExchangeRate::quote, ExchangeRate::rated_on),
        [ExchangeRate::rate],
    )
    .await?;

    Ok(())
}
