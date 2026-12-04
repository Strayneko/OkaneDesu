use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};

use crate::actions::transactions::to_wib_timestamp;
use crate::models::{ImportPeriod, Integration};

/// The `[since, until)` span an import searches. A range covers both of its days whole, in WIB.
pub fn resolve_import_window(integration: &Integration) -> laravel::Result<(Timestamp, Option<Timestamp>)> {
    let now = laravel::now();
    let window = match integration.import_period {
        ImportPeriod::Day => (now.minus(1.days()).timestamp(), None),
        ImportPeriod::Week => (now.minus(7.days()).timestamp(), None),
        ImportPeriod::Month => (now.minus(30.days()).timestamp(), None),
        ImportPeriod::Range => {
            let (Some(from), Some(until)) = (integration.import_from, integration.import_until) else {
                return Err(laravel::Error::msg(
                    "The import range is missing its start or end date.",
                ));
            };
            (start_of(from)?, Some(start_of(until.tomorrow()?)?))
        }
    };
    Ok(window)
}

fn start_of(date: Date) -> laravel::Result<Timestamp> {
    to_wib_timestamp(date.to_datetime(Time::midnight()))
}
