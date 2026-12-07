use app::models::{ExchangeRate, FinancialAccount};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn pulling_stores_rates_between_published_account_currencies_despite_one_failing(
    app: Application,
) -> laravel::Result<()> {
    for currency in ["IDR", "IDR", "USD", "VND"] {
        create!(FinancialAccount::factory() { currency: currency }).await?;
    }
    let http = client::fake()
        .with(
            "rates.test/v1/currencies",
            json!({ "IDR": "Indonesian Rupiah", "USD": "United States Dollar" }),
        )
        .with(
            "rates.test/v1/latest?base=IDR&symbols=USD",
            json!({ "base": "IDR", "date": "2026-12-04", "rates": { "USD": 0.0000625 } }),
        )
        // A failing currency is reported, and the others still update.
        .with("rates.test/v1/latest?base=USD&symbols=IDR", 500);

    app::actions::exchange_rates::pull_exchange_rates().await?;
    app::actions::exchange_rates::pull_exchange_rates().await?;

    // The currency list is cached, and VND (not published) is never asked for.
    http.assert_sent_count(5);
    app.assert_database_count("exchange_rates", 1).await;
    http.assert_not_sent(|request| request.url().contains("VND") || request.url().contains("EUR"));
    let usd = ExchangeRate::first_where(ExchangeRate::quote.eq("USD")).await?.unwrap();
    assert_eq!(
        (usd.base.as_str(), usd.rated_on.to_string()),
        ("IDR", "2026-12-04".into())
    );
    assert_eq!(usd.rate, "0.0000625".parse::<laravel::numeric::Decimal>().unwrap());

    Ok(())
}
