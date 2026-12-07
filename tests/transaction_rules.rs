use app::actions::transactions::{RuleSubject, match_rule};
use app::models::{
    Category, CategorySource, ConditionGroup, EmailMessage, FinancialAccount, Integration, RuleCondition, RuleField,
    RuleOperator, Transaction, TransactionRule, TransactionType, User,
};
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_create_a_rule(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;

    app.post("/transaction-rules")
        .acting_as(&user)
        .form([
            ("category_id", category.id.to_string().as_str()),
            ("priority", "10"),
            ("condition_groups[0][conditions][0][field]", "counterparty"),
            ("condition_groups[0][conditions][0][operator]", "equals"),
            ("condition_groups[0][conditions][0][value]", "Indomaret"),
            ("condition_groups[0][conditions][1][field]", "sender"),
            ("condition_groups[0][conditions][1][operator]", "contains"),
            ("condition_groups[0][conditions][1][value]", "bca.co.id"),
            ("transaction_type", "expense"),
            ("active", "1"),
        ])
        .await
        .assert_redirect_to("/transaction-rules");

    let rule = TransactionRule::first_where(TransactionRule::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(rule.category_id, category.id);
    assert_eq!(rule.priority, 10);
    assert_eq!(
        rule.condition_groups.0,
        [ConditionGroup {
            conditions: vec![
                condition(RuleField::Counterparty, RuleOperator::Equals, "Indomaret"),
                condition(RuleField::Sender, RuleOperator::Contains, "bca.co.id"),
            ],
        }]
    );
    assert!(rule.active);

    Ok(())
}

#[laravel::test]
async fn a_rule_cannot_target_another_users_category(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let foreign = Category::factory().create().await?;

    app.post("/transaction-rules")
        .acting_as(&user)
        .form([
            ("category_id", foreign.id.to_string().as_str()),
            ("priority", "10"),
            ("condition_groups[0][conditions][0][field]", "counterparty"),
            ("condition_groups[0][conditions][0][operator]", "contains"),
            ("condition_groups[0][conditions][0][value]", "x"),
        ])
        .await
        .assert_invalid(&["category_id"]);

    Ok(())
}

#[laravel::test]
async fn other_users_rules_are_not_found(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let own_category = create!(Category::factory() { user: &user }).await?;
    let rule = TransactionRule::factory().create().await?;

    app.put(format!("/transaction-rules/{}", rule.id))
        .acting_as(&user)
        .form([
            ("category_id", own_category.id.to_string().as_str()),
            ("priority", "1"),
            ("condition_groups[0][conditions][0][field]", "description"),
            ("condition_groups[0][conditions][0][operator]", "equals"),
            ("condition_groups[0][conditions][0][value]", "hijacked"),
        ])
        .await
        .assert_not_found();
    app.delete(format!("/transaction-rules/{}", rule.id))
        .acting_as(&user)
        .await
        .assert_not_found();

    app.assert_model_exists(&rule).await;

    Ok(())
}

#[laravel::test]
async fn the_page_suggests_values_from_the_users_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let integration = Integration::factory().for_(Integration::user, &user).create().await?;
    let email = create!(EmailMessage {
        integration_id: integration.id,
        gmail_message_id: "m-1",
        sender: "bca@example.com",
        bank: "bca",
        subject: "Transaction",
        received_at: laravel::now().timestamp(),
    })
    .await?;
    for (counterparty, description) in [("GOJEK", "Ride"), ("GOJEK", "Food"), ("Indomaret", "Food")] {
        create!(Transaction::factory() {
            user: &user,
            counterparty: counterparty,
            description: description,
        })
        .await?;
    }
    create!(Transaction::factory() {
        user: &user,
        description: "Transfer",
        email_message_id: email.id,
    })
    .await?;
    create!(Transaction::factory() { counterparty: "Someone else's shop" }).await?;

    app.get("/transaction-rules")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("suggestions.counterparty", json!(["GOJEK", "Indomaret"]))
        .equals("suggestions.description", json!(["Food", "Ride", "Transfer"]))
        .equals("suggestions.sender", json!(["bca@example.com"]));

    Ok(())
}

#[laravel::test]
async fn a_rule_needs_at_least_one_complete_condition(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let category_id = category.id.to_string();

    app.post("/transaction-rules")
        .acting_as(&user)
        .form([("category_id", category_id.as_str()), ("priority", "10")])
        .await
        .assert_invalid(&["condition_groups"]);
    app.post("/transaction-rules")
        .acting_as(&user)
        .form([
            ("category_id", category_id.as_str()),
            ("priority", "10"),
            ("condition_groups[0][conditions][0][field]", "counterparty"),
            ("condition_groups[0][conditions][0][operator]", "contains"),
            ("condition_groups[0][conditions][0][value]", ""),
        ])
        .await
        .assert_invalid(&["condition_groups.0.conditions.0.value"]);

    app.assert_database_count("transaction_rules", 0).await;
    Ok(())
}

fn condition(field: RuleField, operator: RuleOperator, value: &str) -> RuleCondition {
    RuleCondition {
        field,
        operator,
        value: value.to_owned(),
    }
}

fn group(conditions: Vec<RuleCondition>) -> ConditionGroup {
    ConditionGroup { conditions }
}

async fn rule_with(user: &User, groups: Vec<ConditionGroup>) -> laravel::Result<TransactionRule> {
    create!(TransactionRule::factory() {
        user: user,
        condition_groups: (Json(groups)),
    })
    .await
}

fn subject<'a>(counterparty: &'a str, description: &'a str, sender: Option<&'a str>) -> RuleSubject<'a> {
    RuleSubject {
        kind: TransactionType::Expense,
        counterparty: Some(counterparty),
        description,
        sender,
    }
}

#[laravel::test]
async fn a_group_needs_every_condition(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let rule = rule_with(
        &user,
        vec![group(vec![
            condition(RuleField::Counterparty, RuleOperator::Equals, "A"),
            condition(RuleField::Description, RuleOperator::Equals, "Desc A"),
            condition(RuleField::Sender, RuleOperator::Equals, "sender@mail.id"),
        ])],
    )
    .await?;

    let everything = subject("a", "desc a", Some("Sender@Mail.id"));
    assert_eq!(
        match_rule(user.id, &everything)
            .await?
            .map(|outcome| outcome.category_id),
        Some(rule.category_id)
    );

    for partial in [
        subject("B", "Desc A", Some("sender@mail.id")),
        subject("A", "Desc B", Some("sender@mail.id")),
        subject("A", "Desc A", None),
    ] {
        assert_eq!(match_rule(user.id, &partial).await?, None);
    }
    Ok(())
}

#[laravel::test]
async fn any_group_can_match(_app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    // (counterparty is A and description is Desc A) or sender is sender@mail.id
    let rule = rule_with(
        &user,
        vec![
            group(vec![
                condition(RuleField::Counterparty, RuleOperator::Equals, "A"),
                condition(RuleField::Description, RuleOperator::Equals, "Desc A"),
            ]),
            group(vec![condition(
                RuleField::Sender,
                RuleOperator::Equals,
                "sender@mail.id",
            )]),
        ],
    )
    .await?;

    for matching in [
        subject("A", "Desc A", None),
        subject("Other", "Other", Some("sender@mail.id")),
    ] {
        assert_eq!(
            match_rule(user.id, &matching).await?.map(|outcome| outcome.category_id),
            Some(rule.category_id)
        );
    }
    for missing in [
        subject("A", "Other", None),
        subject("Other", "Desc A", Some("x@mail.id")),
    ] {
        assert_eq!(match_rule(user.id, &missing).await?, None);
    }
    Ok(())
}

#[laravel::test]
async fn a_rule_can_be_saved_with_several_groups(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;

    app.post("/transaction-rules")
        .acting_as(&user)
        .form([
            ("category_id", category.id.to_string().as_str()),
            ("priority", "10"),
            ("condition_groups[0][conditions][0][field]", "counterparty"),
            ("condition_groups[0][conditions][0][operator]", "equals"),
            ("condition_groups[0][conditions][0][value]", "A"),
            ("condition_groups[0][conditions][1][field]", "description"),
            ("condition_groups[0][conditions][1][operator]", "equals"),
            ("condition_groups[0][conditions][1][value]", "Desc A"),
            ("condition_groups[1][conditions][0][field]", "sender"),
            ("condition_groups[1][conditions][0][operator]", "equals"),
            ("condition_groups[1][conditions][0][value]", "sender@mail.id"),
        ])
        .await
        .assert_redirect_to("/transaction-rules");

    let rule = TransactionRule::first_where(TransactionRule::user_id.eq(user.id))
        .await?
        .unwrap();
    assert_eq!(rule.condition_groups.0.len(), 2);
    assert_eq!(rule.condition_groups.0[0].conditions.len(), 2);
    assert_eq!(rule.condition_groups.0[1].conditions[0].value, "sender@mail.id");
    Ok(())
}

#[laravel::test]
async fn creating_a_rule_recategorizes_existing_transactions_except_hand_picked_ones(
    app: Application,
) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let old = create!(Category::factory() { user: &user }).await?;
    let new = create!(Category::factory() { user: &user }).await?;
    let transaction = async |counterparty: &str, category: Option<&Category>, source: Option<CategorySource>| {
        create!(Transaction::factory() {
            user: &user,
            counterparty: counterparty,
            category_id: category.map(|category| category.id),
            category_source: source,
        })
        .await
    };
    let uncategorized = transaction("GOJEK RIDE", None, None).await?;
    let by_rule = transaction("GOJEK FOOD", Some(&old), Some(CategorySource::Rule)).await?;
    let by_hand = transaction("GOJEK MART", Some(&old), Some(CategorySource::Manual)).await?;
    let unmatched = transaction("Indomaret", None, None).await?;

    app.post("/transaction-rules")
        .acting_as(&user)
        .form([
            ("category_id", new.id.to_string().as_str()),
            ("priority", "10"),
            ("condition_groups[0][conditions][0][field]", "counterparty"),
            ("condition_groups[0][conditions][0][operator]", "contains"),
            ("condition_groups[0][conditions][0][value]", "gojek"),
            ("active", "1"),
        ])
        .await
        .assert_redirect_to("/transaction-rules")
        .assert_session_present("status");

    let category_of = async |transaction: &Transaction| {
        let fresh = Transaction::find_or_fail(transaction.id).await?;
        Ok::<_, laravel::Error>((fresh.category_id, fresh.category_source))
    };
    assert_eq!(
        category_of(&uncategorized).await?,
        (Some(new.id), Some(CategorySource::Rule))
    );
    assert_eq!(category_of(&by_rule).await?, (Some(new.id), Some(CategorySource::Rule)));
    assert_eq!(
        category_of(&by_hand).await?,
        (Some(old.id), Some(CategorySource::Manual))
    );
    assert_eq!(category_of(&unmatched).await?, (None, None));
    app.assert_database_count("transaction_audits", 2).await;

    Ok(())
}

#[laravel::test]
async fn editing_a_rule_applies_it_to_imported_transactions_by_sender(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let rule = create!(TransactionRule::factory() {
        user: &user,
        category_id: category.id,
        active: true,
    })
    .await?;
    let integration = Integration::factory().for_(Integration::user, &user).create().await?;
    let email = create!(EmailMessage {
        integration_id: integration.id,
        gmail_message_id: "m-1",
        sender: "bca@klikbca.com",
        bank: "bca",
        subject: "Transaction",
        received_at: laravel::now().timestamp(),
    })
    .await?;
    let imported = create!(Transaction::factory() {
        user: &user,
        email_message_id: email.id,
    })
    .await?;

    app.put(format!("/transaction-rules/{}", rule.id))
        .acting_as(&user)
        .form([
            ("category_id", category.id.to_string().as_str()),
            ("priority", "10"),
            ("condition_groups[0][conditions][0][field]", "sender"),
            ("condition_groups[0][conditions][0][operator]", "contains"),
            ("condition_groups[0][conditions][0][value]", "klikbca"),
            ("active", "1"),
        ])
        .await
        .assert_redirect_to("/transaction-rules");

    let imported = Transaction::find_or_fail(imported.id).await?;
    assert_eq!(imported.category_id, Some(category.id));
    assert_eq!(imported.category_source, Some(CategorySource::Rule));

    Ok(())
}

fn preview_body(category: &Category, value: &str) -> serde_json::Value {
    // Strings, as the rule form sends them.
    json!({
        "category_id": category.id.to_string(),
        "priority": "10",
        "condition_groups": [{ "conditions": [{ "field": "counterparty", "operator": "contains", "value": value }] }],
        "active": "1",
    })
}

#[laravel::test]
async fn a_preview_counts_the_transactions_a_rule_would_change_without_saving(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;
    for (counterparty, source) in [
        ("GOJEK RIDE", None),
        ("GOJEK FOOD", None),
        ("GOJEK MART", Some(CategorySource::Manual)),
        ("Indomaret", None),
    ] {
        create!(Transaction::factory() {
            user: &user,
            counterparty: counterparty,
            category_source: source,
        })
        .await?;
    }

    app.post("/transaction-rule-previews")
        .acting_as(&user)
        .json(preview_body(&category, "gojek"))
        .await
        .assert_ok()
        .assert_json(json!({ "count": 2 }));

    app.assert_database_count("transaction_rules", 0).await;
    let untouched = Transaction::query()
        .filter(Transaction::user_id.eq(user.id) & Transaction::category_id.is_not_null())
        .count()
        .await?;
    assert_eq!(untouched, 0);
    Ok(())
}

#[laravel::test]
async fn a_preview_for_an_edit_replaces_the_saved_rule(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let rule = rule_with(
        &user,
        vec![group(vec![condition(
            RuleField::Counterparty,
            RuleOperator::Contains,
            "gojek",
        )])],
    )
    .await?;
    create!(Transaction::factory() {
        user: &user,
        counterparty: "GOJEK RIDE",
        category_id: rule.category_id,
        category_source: CategorySource::Rule,
    })
    .await?;

    // Moving the rule to another category changes the transaction it already sorted.
    app.post(format!("/transaction-rule-previews?rule={}", rule.id))
        .acting_as(&user)
        .json(preview_body(&category, "gojek"))
        .await
        .assert_ok()
        .assert_json(json!({ "count": 1 }));

    let stranger = User::factory().create().await?;
    let strangers_category = create!(Category::factory() { user: &stranger }).await?;
    app.post(format!("/transaction-rule-previews?rule={}", rule.id))
        .acting_as(&stranger)
        .json(preview_body(&strangers_category, "gojek"))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_rule_can_set_the_type_of_matching_transactions(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let category = create!(Category::factory() { user: &user }).await?;
    let savings = FinancialAccount::factory()
        .for_(FinancialAccount::user, &user)
        .create()
        .await?;
    let transfer = create!(Transaction::factory() {
        user: &user,
        counterparty: "BIBIT TOPUP",
        kind: TransactionType::Transfer,
        transfer_account_id: savings.id,
    })
    .await?;

    app.post("/transaction-rules")
        .acting_as(&user)
        .form([
            ("category_id", category.id.to_string().as_str()),
            ("priority", "10"),
            ("condition_groups[0][conditions][0][field]", "counterparty"),
            ("condition_groups[0][conditions][0][operator]", "contains"),
            ("condition_groups[0][conditions][0][value]", "bibit"),
            ("set_type", "expense"),
            ("active", "1"),
        ])
        .await
        .assert_redirect_to("/transaction-rules");

    let fresh = Transaction::find_or_fail(transfer.id).await?;
    assert_eq!(fresh.kind, TransactionType::Expense);
    assert_eq!(fresh.category_id, Some(category.id));
    assert_eq!(fresh.transfer_account_id, None);

    Ok(())
}
