use laravel::time::Timestamp;
use laravel::time::civil::DateTime;

/// Every user is in Indonesia for now, so times people enter are read as WIB...
const TIMEZONE: &str = "Asia/Jakarta";

pub fn to_wib_timestamp(at: DateTime) -> laravel::Result<Timestamp> {
    Ok(at.in_tz(TIMEZONE)?.timestamp())
}
