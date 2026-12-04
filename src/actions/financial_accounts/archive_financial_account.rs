use laravel::model::update;

use crate::models::FinancialAccount;

/// Accounts hold transaction history, so they are archived rather than deleted...
pub async fn archive_financial_account(account: &mut FinancialAccount) -> laravel::Result<()> {
    update!(account {
        archived_at: laravel::now().timestamp()
    })
    .await
}
