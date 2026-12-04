mod bca;

use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::TransactionType;

/// Describes a bank; its reader lives in `actions::ingestion`.
pub trait Bank: Send + Sync {
    fn key(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn suggested_sender(&self) -> &'static str;
    fn parser(&self) -> (&'static str, i32);
    fn parse(&self, body: &str, received_at: Timestamp) -> Result<ParsedTransaction, Rejection>;
    /// Reads leniently, to prefill a transaction entered by hand.
    fn draft(&self, body: &str) -> TransactionDraft;
}

pub const BANKS: &[&dyn Bank] = &[&bca::Bca];

pub fn find(key: &str) -> Option<&'static dyn Bank> {
    BANKS.iter().copied().find(|bank| bank.key() == key)
}

#[derive(Debug, PartialEq)]
pub struct ParsedTransaction {
    pub kind: TransactionType,
    pub amount: Decimal,
    pub fee: Decimal,
    pub occurred_at: Timestamp,
    pub account_mask: String,
    pub counterparty: Option<String>,
    pub description: String,
    pub reference: String,
}

#[derive(Debug, PartialEq)]
pub enum Rejection {
    /// Not a transaction to record, such as a failed one.
    Ignore(String),
    /// Possibly a transaction, but nothing is guessed: a person decides.
    Review(String),
}

#[derive(Debug, Default, PartialEq, Serialize)]
pub struct TransactionDraft {
    pub kind: Option<TransactionType>,
    pub amount: Option<Decimal>,
    pub fee: Option<Decimal>,
    pub occurred_at: Option<Timestamp>,
    pub account_mask: Option<String>,
    pub counterparty: Option<String>,
    pub description: Option<String>,
}
