use crate::actions::transaction_rules::load_active_rules;
use crate::actions::transactions::{RuleOutcome, RuleToMatch, pick_matching_rule};
use crate::models::TransactionType;

pub struct RuleSubject<'a> {
    pub kind: TransactionType,
    pub counterparty: Option<&'a str>,
    pub description: &'a str,
    pub sender: Option<&'a str>,
}

/// What the user's first matching active rule does, by priority then id.
pub async fn match_rule(user_id: u64, subject: &RuleSubject<'_>) -> laravel::Result<Option<RuleOutcome>> {
    let rules = load_active_rules(user_id).await?;
    let rules: Vec<RuleToMatch> = rules.iter().map(RuleToMatch::from).collect();

    Ok(pick_matching_rule(&rules, subject))
}
