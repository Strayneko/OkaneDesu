use laravel::model::row;

use crate::models::{Category, CategoryKind, User};

const DEFAULTS: [(&str, CategoryKind, &str); 12] = [
    ("Food & Beverage", CategoryKind::Expense, "#f97316"),
    ("Groceries", CategoryKind::Expense, "#84cc16"),
    ("Utilities", CategoryKind::Expense, "#0ea5e9"),
    ("Shopping", CategoryKind::Expense, "#ec4899"),
    ("Transportation", CategoryKind::Expense, "#8b5cf6"),
    ("Top-up & E-wallet", CategoryKind::Expense, "#14b8a6"),
    ("Bills", CategoryKind::Expense, "#ef4444"),
    ("Entertainment", CategoryKind::Expense, "#eab308"),
    ("Health", CategoryKind::Expense, "#10b981"),
    ("Other", CategoryKind::Expense, "#737373"),
    ("Salary", CategoryKind::Income, "#22c55e"),
    ("Other Income", CategoryKind::Income, "#a3a3a3"),
];

pub async fn seed_default_categories(user: &User) -> laravel::Result<()> {
    let rows = DEFAULTS.map(|(name, kind, color)| {
        row!(Category {
            user: user,
            name: name,
            kind: kind,
            color: color,
        })
    });

    Category::insert(rows).await?;

    Ok(())
}
