use laravel::validation::invalid;

use crate::http::handlers::transactions::TransactionInput;
use crate::models::{FinancialAccount, TransactionType};

/// Only transfers keep a destination, and it must be another of the user's accounts.
pub async fn resolve_transfer_account(
    input: &TransactionInput,
    from: &FinancialAccount,
) -> laravel::Result<Option<FinancialAccount>> {
    let (TransactionType::Transfer, Some(id)) = (input.kind, input.transfer_account_id) else {
        return Ok(None);
    };

    if id == from.id {
        invalid!(transfer_account_id => "Choose a different account than the one the money leaves.");
    }

    Ok(Some(FinancialAccount::find_or_fail(id).await?))
}
