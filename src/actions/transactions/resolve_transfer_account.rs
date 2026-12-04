use laravel::validation::invalid;

use crate::http::handlers::transactions::TransactionInput;
use crate::models::{FinancialAccount, TransactionType};

/// Only transfers keep a destination, and it must be another account in the same currency.
pub async fn resolve_transfer_account(
    input: &TransactionInput,
    from: &FinancialAccount,
) -> laravel::Result<Option<u64>> {
    let (TransactionType::Transfer, Some(id)) = (input.kind, input.transfer_account_id) else {
        return Ok(None);
    };

    if id == from.id {
        invalid!(transfer_account_id => "Choose a different account than the one the money leaves.");
    }

    // shortcut: no exchange rate, so a transfer can't cross currencies; add a received amount if that's needed...
    let to = FinancialAccount::find_or_fail(id).await?;
    if to.currency != from.currency {
        invalid!(transfer_account_id => "Both accounts need the same currency.");
    }

    Ok(Some(to.id))
}
