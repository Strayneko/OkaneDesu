use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

/// One unit of `base` is worth `rate` of `quote` on `rated_on`.
#[model]
pub struct ExchangeRate {
    pub id: u64,
    pub base: String,
    pub quote: String,
    pub rate: Decimal,
    pub rated_on: Date,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
