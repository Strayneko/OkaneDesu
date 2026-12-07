use laravel::db;
use laravel::model::create;

use crate::actions::transactions::{
    AuditChange, convert_transfer_amount, record_transaction_audit, resolve_category, resolve_transfer_account,
    to_wib_timestamp,
};
use crate::http::handlers::transactions::TransactionInput;
use crate::models::{FinancialAccount, Transaction, TransactionSource, User};

pub async fn create_transaction(user: &User, input: TransactionInput) -> laravel::Result<Transaction> {
    let account = FinancialAccount::find_or_fail(input.financial_account_id).await?;
    let transfer_account = resolve_transfer_account(&input, &account).await?;
    let transfer_amount = convert_transfer_amount(
        user,
        input.amount.clone(),
        &account,
        transfer_account.as_ref(),
        input.occurred_at.date(),
    )
    .await?;
    let (category_id, category_source) = resolve_category(user, &input, None).await?;
    let occurred_at = to_wib_timestamp(input.occurred_at)?;

    db::transaction(async |_| {
        let transaction = create!(Transaction {
            user: user,
            financial_account: &account,
            transfer_account_id: transfer_account.as_ref().map(|to| to.id),
            transfer_amount: transfer_amount,
            category_id: category_id,
            category_source: category_source,
            kind: input.kind,
            amount: input.amount,
            fee: input.fee.unwrap_or_default(),
            currency: &account.currency,
            description: &input.description,
            counterparty: input.counterparty.clone(),
            occurred_at: occurred_at,
            source: TransactionSource::Manual,
            status: input.status,
        })
        .await?;

        record_transaction_audit(user, AuditChange::Created(&transaction)).await?;

        Ok(transaction)
    })
    .await
}
