use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;

use crate::actions::transactions::TIMEZONE;
use crate::models::ExchangeRate;

/// The stored rate published on `on` (today at the latest) or within the week before it, which spans weekends and
/// holidays without reaching a stale one. Never calls the rates API.
pub async fn find_exchange_rate(base: &str, quote: &str, on: Date) -> laravel::Result<Option<Decimal>> {
    if base == quote {
        return Ok(Some(Decimal::from(1)));
    }
    let on = on.min(laravel::now().in_tz(TIMEZONE)?.date());

    let rate = ExchangeRate::query()
        .filter(ExchangeRate::base.eq(base) & ExchangeRate::quote.eq(quote))
        .filter(ExchangeRate::rated_on.le(on) & ExchangeRate::rated_on.ge(on.saturating_sub(7.days())))
        .order_by(ExchangeRate::rated_on.desc())
        .first()
        .await?;

    Ok(rate.map(|rate| rate.rate))
}
