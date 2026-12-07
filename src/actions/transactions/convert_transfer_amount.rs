use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::actions::exchange_rates::{ensure_exchange_rate, find_exchange_rate};
use crate::models::{FinancialAccount, User};

/// ISO 4217 currencies without minor units; every other one is kept to cents, the amount columns' scale.
const WHOLE_UNIT_CURRENCIES: [&str; 16] = [
    "BIF", "CLP", "DJF", "GNF", "ISK", "JPY", "KMF", "KRW", "PYG", "RWF", "UGX", "UYI", "VND", "VUV", "XAF", "XOF",
];

/// The amount a cross-currency transfer lands as, at the rate of the day it happened; `None` when no conversion is needed.
pub async fn convert_transfer_amount(
    user: &User,
    amount: Decimal,
    from: &FinancialAccount,
    to: Option<&FinancialAccount>,
    on: Date,
) -> laravel::Result<Option<Decimal>> {
    let Some(to) = to.filter(|to| to.currency != from.currency) else {
        return Ok(None);
    };
    ensure_exchange_rate(user, &from.currency, &to.currency, on).await?;
    let Some(rate) = find_exchange_rate(&from.currency, &to.currency, on).await? else {
        invalid!(transfer_account_id => "There's no exchange rate for these currencies on that date.");
    };

    let places = if WHOLE_UNIT_CURRENCIES.contains(&to.currency.as_str()) {
        0
    } else {
        2
    };
    let converted = (amount * rate).round(places);
    if converted.is_zero() {
        invalid!(amount => "This amount is too small to arrive as anything in the other currency.");
    }
    // The amount columns hold 16 digits before the decimal point.
    if converted >= "10000000000000000".parse::<Decimal>()? {
        invalid!(amount => "This amount is too large once converted.");
    }

    Ok(Some(converted))
}
