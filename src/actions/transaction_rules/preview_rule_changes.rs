use crate::actions::transaction_rules::load_active_rules;
use crate::actions::transactions::{RuleToMatch, find_recategorizations};
use crate::http::handlers::transaction_rules::RuleInput;
use crate::models::{TransactionRule, User};

/// How many existing transactions would change category or type if `input` were saved, as a new rule or over `editing`.
pub async fn preview_rule_changes(
    user: &User,
    editing: Option<&TransactionRule>,
    input: &RuleInput,
) -> laravel::Result<usize> {
    let saved = load_active_rules(user.id).await?;
    let mut rules: Vec<(i32, u64, RuleToMatch)> = saved
        .iter()
        .filter(|rule| editing.is_none_or(|editing| editing.id != rule.id))
        .map(|rule| (rule.priority, rule.id, RuleToMatch::from(rule)))
        .collect();

    if input.active {
        // A new rule gets the highest id, so it runs after older rules with the same priority.
        let id = editing.map_or(u64::MAX, |rule| rule.id);
        let draft = RuleToMatch {
            category_id: input.category_id,
            transaction_type: input.transaction_type,
            set_type: input.set_type,
            groups: &input.condition_groups,
        };
        rules.push((input.priority, id, draft));
    }
    rules.sort_by_key(|(priority, id, _)| (*priority, *id));

    let rules: Vec<RuleToMatch> = rules.into_iter().map(|(_, _, rule)| rule).collect();
    Ok(find_recategorizations(user, &rules).await?.len())
}
