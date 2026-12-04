use crate::models::{RuleField, RuleOperator, TransactionRule, TransactionType};

/// The text a rule may match against.
pub struct RuleSubject<'a> {
    pub kind: TransactionType,
    pub counterparty: Option<&'a str>,
    pub description: &'a str,
    pub sender: Option<&'a str>,
}

/// The category of the user's first matching active rule, by priority then id.
pub async fn match_rule_category(user_id: u64, subject: &RuleSubject<'_>) -> laravel::Result<Option<u64>> {
    let rules = TransactionRule::query()
        .filter(TransactionRule::user_id.eq(user_id) & TransactionRule::active.eq(true))
        .order_by(TransactionRule::priority)
        .order_by(TransactionRule::id)
        .get()
        .await?;

    Ok(rules
        .iter()
        .find(|rule| matches(rule, subject))
        .map(|rule| rule.category_id))
}

fn matches(rule: &TransactionRule, subject: &RuleSubject<'_>) -> bool {
    if rule.transaction_type.is_some_and(|kind| kind != subject.kind) {
        return false;
    }

    let text = match rule.field {
        RuleField::Counterparty => subject.counterparty,
        RuleField::Description => Some(subject.description),
        RuleField::Sender => subject.sender,
    };
    let Some(text) = text else {
        return false;
    };

    let (text, value) = (normalize(text), normalize(&rule.value));
    match rule.operator {
        RuleOperator::Contains => text.contains(&value),
        RuleOperator::Equals => text == value,
        RuleOperator::StartsWith => text.starts_with(&value),
    }
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}
