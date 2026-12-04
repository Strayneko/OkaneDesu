use crate::models::TransactionRule;

/// The user's active rules in the order they run: lowest priority number first, then oldest.
pub async fn load_active_rules(user_id: u64) -> laravel::Result<Vec<TransactionRule>> {
    TransactionRule::query()
        .filter(TransactionRule::user_id.eq(user_id) & TransactionRule::active.eq(true))
        .order_by(TransactionRule::priority)
        .order_by(TransactionRule::id)
        .get()
        .await
}
