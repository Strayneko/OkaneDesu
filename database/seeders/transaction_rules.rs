use laravel::db::{Json, seeder};
use laravel::model::create;

use crate::models::{ConditionGroup, RuleCondition, RuleField, RuleOperator, TransactionRule, TransactionType};

use super::categories::category_ids;
use super::users::test_user;

#[seeder]
pub async fn transaction_rules() -> laravel::Result<()> {
    super::categories().await?;
    let user = test_user().await?;
    let categories = category_ids(&user).await?;

    let rules = [
        (
            "Salary",
            10,
            vec![group(&[(RuleField::Description, RuleOperator::StartsWith, "GAJI")])],
            Some(TransactionType::Income),
            true,
        ),
        (
            "Groceries",
            20,
            vec![
                group(&[(RuleField::Counterparty, RuleOperator::Contains, "INDOMARET")]),
                group(&[(RuleField::Counterparty, RuleOperator::Contains, "ALFAMART")]),
            ],
            Some(TransactionType::Expense),
            true,
        ),
        (
            "Transportation",
            30,
            vec![group(&[
                (RuleField::Counterparty, RuleOperator::Contains, "GRAB"),
                (RuleField::Description, RuleOperator::Contains, "QRIS"),
            ])],
            Some(TransactionType::Expense),
            true,
        ),
        (
            "Utilities",
            40,
            vec![group(&[(RuleField::Counterparty, RuleOperator::Equals, "PLN")])],
            None,
            true,
        ),
        (
            "Food & Beverage",
            50,
            vec![group(&[(RuleField::Counterparty, RuleOperator::Contains, "KOPI")])],
            None,
            true,
        ),
        (
            "Entertainment",
            100,
            vec![group(&[(RuleField::Counterparty, RuleOperator::Contains, "NETFLIX")])],
            None,
            false,
        ),
    ];

    for (category, priority, groups, transaction_type, active) in rules {
        let category_id = categories[category];
        create!(TransactionRule {
            user: &user,
            category_id: category_id,
            priority: priority,
            condition_groups: (Json(groups)),
            transaction_type: transaction_type,
            active: active,
        })
        .await?;
    }

    Ok(())
}

fn group(conditions: &[(RuleField, RuleOperator, &str)]) -> ConditionGroup {
    ConditionGroup {
        conditions: conditions
            .iter()
            .map(|&(field, operator, value)| RuleCondition {
                field,
                operator,
                value: value.to_owned(),
            })
            .collect(),
    }
}
