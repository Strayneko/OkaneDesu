use laravel::db::AnyTransaction;

/// Accounts made before email verification existed keep working without a link.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query("UPDATE users SET email_verified_at = created_at WHERE email_verified_at IS NULL")
        .statement()
        .await?;

    Ok(())
}
