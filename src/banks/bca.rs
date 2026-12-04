use laravel::time::Timestamp;

use crate::actions::ingestion::{draft_mybca_transaction, parse_mybca_email};
use crate::banks::{Bank, ParsedTransaction, Rejection, TransactionDraft};

pub struct Bca;

impl Bank for Bca {
    fn key(&self) -> &'static str {
        "bca"
    }

    fn name(&self) -> &'static str {
        "BCA"
    }

    fn suggested_sender(&self) -> &'static str {
        "bca@bca.co.id"
    }

    fn parser(&self) -> (&'static str, i32) {
        ("mybca", 3)
    }

    fn parse(&self, body: &str, received_at: Timestamp) -> Result<ParsedTransaction, Rejection> {
        parse_mybca_email(body, received_at)
    }

    fn draft(&self, body: &str) -> TransactionDraft {
        draft_mybca_transaction(body)
    }
}
