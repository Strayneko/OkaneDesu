use laravel::db;
use laravel::model::update;

use crate::actions::transactions::{
    AuditChange, convert_transfer_amount, record_transaction_audit, resolve_category, resolve_transfer_account,
    to_wib_timestamp,
};
use crate::http::handlers::transactions::TransactionInput;
use crate::models::{FinancialAccount, Transaction, User};

pub async fn update_transaction(
    user: &User,
    transaction: &mut Transaction,
    input: TransactionInput,
) -> laravel::Result<()> {
    let account = FinancialAccount::find_or_fail(input.financial_account_id).await?;
    let transfer_account = resolve_transfer_account(&input, &account).await?;
    let (category_id, category_source) = resolve_category(user, &input, Some(transaction)).await?;
    let occurred_at = to_wib_timestamp(input.occurred_at)?;
    // Editing only the description or category must not reprice a transfer at a newer rate.
    let same_money = transaction.kind == input.kind
        && transaction.amount == input.amount
        && transaction.financial_account_id == account.id
        && transaction.transfer_account_id == transfer_account.as_ref().map(|to| to.id)
        && transaction.occurred_at == occurred_at;
    let transfer_amount = if same_money {
        transaction.transfer_amount.clone()
    } else {
        convert_transfer_amount(
            user,
            input.amount.clone(),
            &account,
            transfer_account.as_ref(),
            input.occurred_at.date(),
        )
        .await?
    };
    let before = transaction.clone();

    db::transaction(async |_| {
        update!(transaction {
            financial_account_id: account.id,
            transfer_account_id: transfer_account.as_ref().map(|to| to.id),
            transfer_amount: transfer_amount,
            currency: &account.currency,
            category_id: category_id,
            category_source: category_source,
            kind: input.kind,
            amount: input.amount,
            fee: input.fee.unwrap_or_default(),
            description: &input.description,
            counterparty: input.counterparty.clone(),
            occurred_at: occurred_at,
            status: input.status,
        })
        .await?;

        // Reloaded so decimals carry the column's scale, not the submitted text's.
        let after = Transaction::find_or_fail(transaction.id).await?;
        record_transaction_audit(
            user,
            AuditChange::Updated {
                before: &before,
                after: &after,
            },
        )
        .await
    })
    .await
}
