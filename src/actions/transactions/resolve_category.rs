use crate::actions::transactions::{RuleSubject, match_rule};
use crate::http::handlers::transactions::TransactionInput;
use crate::models::{CategorySource, Transaction, User};

/// A picked category is manual. Left blank, the rules decide. Keeping a rule's pick unchanged keeps it a rule's.
pub async fn resolve_category(
    user: &User,
    input: &TransactionInput,
    current: Option<&Transaction>,
) -> laravel::Result<(Option<u64>, Option<CategorySource>)> {
    if let Some(category_id) = input.category_id {
        let source = match current {
            Some(current) if current.category_id == Some(category_id) => current.category_source,
            _ => Some(CategorySource::Manual),
        };
        return Ok((Some(category_id), source));
    }

    let subject = RuleSubject {
        kind: input.kind,
        counterparty: input.counterparty.as_deref(),
        description: &input.description,
        sender: None,
    };
    // The form's type is the person's choice, so only the rule's category applies.
    let category_id = match_rule(user.id, &subject).await?.map(|outcome| outcome.category_id);

    Ok((category_id, category_id.map(|_| CategorySource::Rule)))
}
