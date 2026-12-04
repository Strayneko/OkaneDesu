use laravel::model::update;

use crate::http::handlers::integrations::ImportPeriodInput;
use crate::models::{ImportPeriod, Integration};

/// Dates only mean something for a range, so a rolling period clears them.
pub async fn save_import_period(integration: &mut Integration, input: ImportPeriodInput) -> laravel::Result<()> {
    let is_range = input.import_period == ImportPeriod::Range;
    update!(integration {
        import_period: input.import_period,
        import_from: input.import_from.filter(|_| is_range),
        import_until: input.import_until.filter(|_| is_range),
    })
    .await
}
