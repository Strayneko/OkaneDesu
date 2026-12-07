use laravel::cache;
use laravel::rate_limit::{self, Limit};
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::actions::exchange_rates::{
    UNAVAILABLE_KEY, find_exchange_rate, list_supported_currencies, store_exchange_rates,
};
use crate::actions::transactions::TIMEZONE;
use crate::config::services::CurrencyRates;
use crate::models::User;

/// The ECB's first published day; the rates API has nothing older.
const FIRST_RATE_DAY: Date = laravel::time::civil::date(1999, 1, 4);

/// Makes sure a `base` → `quote` rate is stored for `on`, fetching that day's rates once when it isn't.
pub async fn ensure_exchange_rate(user: &User, base: &str, quote: &str, on: Date) -> laravel::Result<()> {
    if find_exchange_rate(base, quote, on).await?.is_some() {
        return Ok(());
    }
    if CurrencyRates::api_url().is_none() {
        invalid!(transfer_account_id => "Currency conversion isn't set up, so both accounts need the same currency.");
    }
    if user.is_demo() {
        invalid!(transfer_account_id => "The demo can only convert at exchange rates it already has. Pick a recent date.");
    }
    if on < FIRST_RATE_DAY {
        invalid!(transfer_account_id => "Exchange rates start on 4 January 1999.");
    }
    if cache::has(UNAVAILABLE_KEY).await? {
        invalid!(transfer_account_id => "Couldn't get an exchange rate right now. Try again in a few minutes.");
    }
    let Ok(supported) = list_supported_currencies().await else {
        invalid!(transfer_account_id => "Couldn't get an exchange rate right now. Try again in a few minutes.");
    };
    if !(supported.iter().any(|code| code == base) && supported.iter().any(|code| code == quote)) {
        invalid!(transfer_account_id => "There's no exchange rate for these currencies, so they can't be transferred between.");
    }

    // Each new date costs a call to the rates API; only calls that work count, since outages are cached above.
    let key = format!("exchange-rate-fetches:{}", user.id);
    let limit = Limit::per_hour(30);
    if rate_limit::check(&key, limit).await?.is_err() {
        invalid!(transfer_account_id => "Too many exchange rate lookups. Try again in an hour.");
    }
    let on = on.min(laravel::now().in_tz(TIMEZONE)?.date());
    if store_exchange_rates(base, &[quote.to_owned()], Some(on)).await.is_err() {
        invalid!(transfer_account_id => "Couldn't get an exchange rate right now. Try again in a few minutes.");
    }
    rate_limit::hit(&key, limit).await?;

    if find_exchange_rate(base, quote, on).await?.is_none() {
        invalid!(transfer_account_id => "There's no exchange rate for these currencies on that date.");
    }

    Ok(())
}
