use laravel::time::civil::{Date, Time};

use crate::actions::transactions::{PeriodKind, ReportPeriod, TIMEZONE, to_wib_timestamp};

/// The inclusive `from`–`to` days in WIB. A missing or future end means today, a missing start the first of
/// the end's month, and a start after the end is pulled back to it.
pub fn resolve_custom_period(from: Option<Date>, to: Option<Date>) -> laravel::Result<ReportPeriod> {
    let today = laravel::now().in_tz(TIMEZONE)?.date();
    let end = to.unwrap_or(today).min(today);
    let start = from.unwrap_or(end.first_of_month()).min(end);

    Ok(ReportPeriod {
        kind: PeriodKind::Custom,
        start,
        end,
        from: to_wib_timestamp(start.to_datetime(Time::midnight()))?,
        until: to_wib_timestamp(end.tomorrow()?.to_datetime(Time::midnight()))?,
    })
}
