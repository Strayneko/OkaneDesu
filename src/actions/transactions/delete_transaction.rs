use laravel::db;

use crate::actions::transactions::{AuditChange, record_transaction_audit};
use crate::models::{Transaction, User};

pub async fn delete_transaction(user: &User, transaction: Transaction) -> laravel::Result<()> {
    db::transaction(async |_| {
        record_transaction_audit(user, AuditChange::Deleted(&transaction)).await?;
        transaction.delete().await
    })
    .await
}
