use laravel::db;

use crate::actions::exchange_rates::{list_supported_currencies, store_exchange_rates};

/// Stores the latest rates between the account currencies the API publishes; does nothing when `CURRENCY_RATE_API` is unset.
pub async fn pull_exchange_rates() -> laravel::Result<()> {
    let supported = list_supported_currencies().await?;
    let currencies: Vec<String> = db::table("financial_accounts")
        .select(["currency"])
        .distinct()
        .order_by("currency")
        .get::<(String,)>()
        .await?
        .into_iter()
        .map(|(currency,)| currency)
        .filter(|currency| supported.contains(currency))
        .collect();

    for base in &currencies {
        let quotes: Vec<String> = currencies.iter().filter(|quote| *quote != base).cloned().collect();
        // Reported rather than returned, so one failing currency doesn't stop the others from updating.
        if let Err(error) = store_exchange_rates(base, &quotes, None).await {
            laravel::report(error);
        }
    }

    Ok(())
}
