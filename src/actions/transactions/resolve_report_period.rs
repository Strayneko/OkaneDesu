use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, Time};
use serde::{Deserialize, Serialize};

use crate::actions::transactions::{TIMEZONE, to_wib_timestamp};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum PeriodKind {
    Week,
    Month,
    /// Any span of days the user picks; resolved by `resolve_custom_period`.
    Custom,
}

/// A calendar week (Monday first, like the date picker), month or custom span of days in WIB.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ReportPeriod {
    pub kind: PeriodKind,
    pub start: Date,
    /// The last day, inclusive.
    pub end: Date,
    #[serde(skip)]
    pub from: Timestamp,
    #[serde(skip)]
    pub until: Timestamp,
}

/// The week or month (the default, also for `Custom`) holding `day`, or today. Future periods fall back to the current one.
pub fn resolve_report_period(kind: Option<PeriodKind>, day: Option<Date>) -> laravel::Result<ReportPeriod> {
    let kind = match kind {
        Some(PeriodKind::Week) => PeriodKind::Week,
        _ => PeriodKind::Month,
    };
    let today = laravel::now().in_tz(TIMEZONE)?.date();
    let start_of = |day: Date| -> laravel::Result<Date> {
        Ok(match kind {
            PeriodKind::Week => day.checked_sub(i64::from(day.weekday().to_monday_zero_offset()).days())?,
            _ => day.first_of_month(),
        })
    };
    let current = start_of(today)?;
    let start = start_of(day.unwrap_or(today))?.min(current);
    let next = match kind {
        PeriodKind::Week => start.checked_add(1.week())?,
        _ => start.checked_add(1.month())?,
    };

    Ok(ReportPeriod {
        kind,
        start,
        end: next.yesterday()?,
        from: to_wib_timestamp(start.to_datetime(Time::midnight()))?,
        until: to_wib_timestamp(next.to_datetime(Time::midnight()))?,
    })
}
