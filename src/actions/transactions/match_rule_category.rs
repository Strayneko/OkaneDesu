use crate::actions::transaction_rules::load_active_rules;
use crate::actions::transactions::{RuleToMatch, pick_rule_category};
use crate::models::TransactionType;

pub struct RuleSubject<'a> {
    pub kind: TransactionType,
    pub counterparty: Option<&'a str>,
    pub description: &'a str,
    pub sender: Option<&'a str>,
}

/// The category of the user's first matching active rule, by priority then id.
pub async fn match_rule_category(user_id: u64, subject: &RuleSubject<'_>) -> laravel::Result<Option<u64>> {
    let rules = load_active_rules(user_id).await?;
    let rules: Vec<RuleToMatch> = rules.iter().map(RuleToMatch::from).collect();

    Ok(pick_rule_category(&rules, subject))
}
