use laravel::model::create;

use crate::models::{AuditAction, Transaction, TransactionAudit, User};

pub enum AuditChange<'a> {
    Created(&'a Transaction),
    Updated {
        before: &'a Transaction,
        after: &'a Transaction,
    },
    Deleted(&'a Transaction),
}

/// Created and deleted rows store a full snapshot; updates store only `{ column: { from, to } }`, and nothing when no column changed.
pub async fn record_transaction_audit(user: &User, change: AuditChange<'_>) -> laravel::Result<()> {
    let (transaction, action, changes) = match change {
        AuditChange::Created(transaction) => (transaction, AuditAction::Created, snapshot(transaction)),
        AuditChange::Deleted(transaction) => (transaction, AuditAction::Deleted, snapshot(transaction)),
        AuditChange::Updated { before, after } => {
            let changes = diff(&snapshot(before), &snapshot(after));
            if changes.is_empty() {
                return Ok(());
            }
            (after, AuditAction::Updated, changes.into())
        }
    };

    create!(TransactionAudit {
        transaction_id: transaction.id,
        user_id: user.id,
        action: action,
        changes: changes,
    })
    .await?;

    Ok(())
}

fn snapshot(transaction: &Transaction) -> serde_json::Value {
    let mut value = serde_json::to_value(transaction).unwrap_or_default();
    if let Some(columns) = value.as_object_mut() {
        for skipped in ["created_at", "updated_at", "user", "financial_account"] {
            columns.remove(skipped);
        }
    }
    value
}

fn diff(before: &serde_json::Value, after: &serde_json::Value) -> serde_json::Map<String, serde_json::Value> {
    after
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(column, value)| before.get(column.as_str()) != Some(value))
        .map(|(column, value)| {
            let change = serde_json::json!({ "from": before[column.as_str()], "to": value });
            (column.clone(), change)
        })
        .collect()
}
