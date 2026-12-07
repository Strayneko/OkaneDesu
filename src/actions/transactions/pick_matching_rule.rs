use crate::actions::transactions::RuleSubject;
use crate::models::{ConditionGroup, RuleCondition, RuleField, RuleOperator, TransactionRule, TransactionType};

/// What matching needs from a rule, so a rule that isn't saved yet can be checked too.
pub struct RuleToMatch<'a> {
    pub category_id: u64,
    pub transaction_type: Option<TransactionType>,
    pub set_type: Option<TransactionType>,
    pub groups: &'a [ConditionGroup],
}

impl<'a> From<&'a TransactionRule> for RuleToMatch<'a> {
    fn from(rule: &'a TransactionRule) -> Self {
        Self {
            category_id: rule.category_id,
            transaction_type: rule.transaction_type,
            set_type: rule.set_type,
            groups: &rule.condition_groups.0,
        }
    }
}

/// What a matching rule does to a transaction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RuleOutcome {
    pub category_id: u64,
    pub set_type: Option<TransactionType>,
}

/// What the first rule in `rules` that matches does; pass them already sorted by priority.
pub fn pick_matching_rule(rules: &[RuleToMatch<'_>], subject: &RuleSubject<'_>) -> Option<RuleOutcome> {
    rules
        .iter()
        .find(|rule| matches(rule, subject))
        .map(|rule| RuleOutcome {
            category_id: rule.category_id,
            set_type: rule.set_type,
        })
}

fn matches(rule: &RuleToMatch<'_>, subject: &RuleSubject<'_>) -> bool {
    if rule.transaction_type.is_some_and(|kind| kind != subject.kind) {
        return false;
    }

    // An empty group would otherwise match everything, since `all` of nothing is true.
    rule.groups.iter().any(|group| {
        !group.conditions.is_empty()
            && group
                .conditions
                .iter()
                .all(|condition| condition_met(condition, subject))
    })
}

fn condition_met(condition: &RuleCondition, subject: &RuleSubject<'_>) -> bool {
    let text = match condition.field {
        RuleField::Counterparty => subject.counterparty,
        RuleField::Description => Some(subject.description),
        RuleField::Sender => subject.sender,
    };
    let Some(text) = text else {
        return false;
    };

    let (text, value) = (normalize(text), normalize(&condition.value));
    match condition.operator {
        RuleOperator::Contains => text.contains(&value),
        RuleOperator::Equals => text == value,
        RuleOperator::StartsWith => text.starts_with(&value),
    }
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase()
}
