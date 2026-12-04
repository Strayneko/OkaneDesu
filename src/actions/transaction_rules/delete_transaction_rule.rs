use crate::models::TransactionRule;

pub async fn delete_transaction_rule(rule: TransactionRule) -> laravel::Result<()> {
    rule.delete().await
}
