use laravel::db::{self, col};
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::actions::transactions::{PeriodKind, TIMEZONE, resolve_report_period};
use crate::models::User;

/// A custom range has no neighbours to step through, so it lists none.
pub async fn list_report_periods(user: &User, kind: PeriodKind) -> laravel::Result<Vec<Date>> {
    if kind == PeriodKind::Custom {
        return Ok(Vec::new());
    }
    let current = resolve_report_period(Some(kind), None)?.start;
    let earliest = db::table("transactions")
        .filter(col("user_id").eq(user.id))
        .select((col("occurred_at").min().alias("earliest"),))
        .first::<(Option<Timestamp>,)>()
        .await?
        .and_then(|(earliest,)| earliest);
    let first = match earliest {
        Some(at) => resolve_report_period(Some(kind), Some(at.in_tz(TIMEZONE)?.date()))?.start,
        None => current,
    };

    let mut periods = Vec::new();
    let mut start = current;
    while start >= first {
        periods.push(start);
        start = resolve_report_period(Some(kind), Some(start.yesterday()?))?.start;
    }
    Ok(periods)
}
