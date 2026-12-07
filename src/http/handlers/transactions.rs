use laravel::axum::extract::RawQuery;
use laravel::head::{self, Head};
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{Date, DateTime, Time};
use laravel::validation::{Rule, Rules, ValidatesRequest};
use serde::Serialize;

use crate::actions;
use crate::models::{
    Category, FinancialAccount, Transaction, TransactionAudit, TransactionPolicy, TransactionStatus, TransactionType,
    User,
};

#[laravel::input]
pub struct TransactionInput {
    #[validate(required)]
    pub financial_account_id: u64,
    pub transfer_account_id: Option<u64>,
    pub category_id: Option<u64>,
    #[validate(required)]
    pub kind: TransactionType,
    // Under the amount columns' 16 integer digits, and exact as the f64 the rule compares with.
    #[validate(required, min_value(0.01), max_value(999999999999999.0), decimal(0, 2))]
    pub amount: Decimal,
    #[validate(min_value(0), max_value(999999999999999.0), decimal(0, 2))]
    pub fee: Option<Decimal>,
    #[validate(required, max_length(1000))]
    pub description: String,
    #[validate(max_length(255))]
    pub counterparty: Option<String>,
    #[validate(required)]
    pub occurred_at: DateTime,
    #[validate(required)]
    pub status: TransactionStatus,
}

impl ValidatesRequest for TransactionInput {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        request.authenticated().await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        let user: User = request.user().await?.or_abort(401)?;

        Ok(rules
            .field(
                "financial_account_id",
                [Rule::exists(FinancialAccount::id).filter(FinancialAccount::user_id.eq(user.id))],
            )
            .field(
                "transfer_account_id",
                [Rule::exists(FinancialAccount::id).filter(FinancialAccount::user_id.eq(user.id))],
            )
            .field(
                "category_id",
                [Rule::exists(Category::id).filter(Category::user_id.eq(user.id))],
            ))
    }
}

#[laravel::query]
#[derive(Serialize)]
pub struct TransactionFilters {
    from: Option<Date>,
    to: Option<Date>,
    account: Option<u64>,
    /// `0` lists the uncategorized ones; ids start at 1.
    category: Option<u64>,
    kind: Option<TransactionType>,
    status: Option<TransactionStatus>,
    #[validate(max_length(100))]
    search: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<TransactionFilters>,
) -> laravel::Result<Page> {
    head::merge(Head::new().title("Transactions"));

    let from = filters.from.map(start_of_day).transpose()?;
    let until = filters.to.map(|to| start_of_day(to.tomorrow()?)).transpose()?;
    let search = filters.search.as_deref();

    let transactions = Transaction::query()
        .filter(Transaction::user_id.eq(user.id))
        .filter(from.map(|at| Transaction::occurred_at.ge(at)))
        .filter(until.map(|at| Transaction::occurred_at.lt(at)))
        .filter(
            filters
                .account
                .map(|id| Transaction::financial_account_id.eq(id) | Transaction::transfer_account_id.eq(id)),
        )
        .filter(filters.category.map(|id| match id {
            0 => Transaction::category_id.is_null(),
            id => Transaction::category_id.eq(id),
        }))
        .filter(filters.kind.map(|kind| Transaction::kind.eq(kind)))
        .filter(filters.status.map(|status| Transaction::status.eq(status)))
        .filter(search.map(|term| Transaction::description.contains(term) | Transaction::counterparty.contains(term)))
        .order_by(Transaction::occurred_at.desc())
        .order_by(Transaction::id.desc())
        .paginate(25)
        .await?
        .appends(&filters);

    let (accounts, categories) = choices(&user).await?;

    Ok(inertia::render(
        "transactions/Index",
        props! { transactions, filters, accounts, categories },
    ))
}

pub async fn create(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    head::merge(Head::new().title("New transaction"));

    let (accounts, categories) = choices(&user).await?;

    Ok(inertia::render(
        "transactions/Form",
        props! { transaction => None::<Transaction>, audits => Vec::<TransactionAudit>::new(), accounts, categories },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<TransactionInput>,
) -> laravel::Result<Redirect> {
    actions::transactions::create_transaction(&user, input).await?;

    Ok(redirect!(index))
}

pub async fn edit(Authenticated(user): Authenticated<User>, transaction: Transaction) -> laravel::Result<Page> {
    user.authorize(TransactionPolicy::manage, &transaction).await?;
    head::merge(Head::new().title("Edit transaction"));

    let audits = TransactionAudit::query()
        .filter(TransactionAudit::transaction_id.eq(transaction.id))
        .order_by(TransactionAudit::id.desc())
        .get()
        .await?;
    let (accounts, categories) = choices(&user).await?;

    Ok(inertia::render(
        "transactions/Form",
        props! { transaction, audits, accounts, categories },
    ))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut transaction: Transaction,
    RawQuery(query): RawQuery,
    Valid(input): Valid<TransactionInput>,
) -> laravel::Result<Redirect> {
    user.authorize(TransactionPolicy::manage, &transaction).await?;
    actions::transactions::update_transaction(&user, &mut transaction, input).await?;

    Ok(back_to_list(query))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    transaction: Transaction,
    RawQuery(query): RawQuery,
) -> laravel::Result<Redirect> {
    user.authorize(TransactionPolicy::manage, &transaction).await?;
    actions::transactions::delete_transaction(&user, transaction).await?;

    Ok(back_to_list(query))
}

// The edit page forwards the list's query string so saving returns to the same page and filters.
fn back_to_list(query: Option<String>) -> Redirect {
    match query {
        Some(query) => Redirect::to(format!("/transactions?{query}")),
        None => redirect!(index),
    }
}

pub(crate) async fn choices(user: &User) -> laravel::Result<(Vec<FinancialAccount>, Vec<Category>)> {
    let accounts = FinancialAccount::query()
        .filter(FinancialAccount::user_id.eq(user.id))
        .order_by(FinancialAccount::name)
        .get()
        .await?;
    let categories = Category::query()
        .filter(Category::user_id.eq(user.id))
        .order_by(Category::name)
        .get()
        .await?;

    Ok((accounts, categories))
}

fn start_of_day(date: Date) -> laravel::Result<Timestamp> {
    actions::transactions::to_wib_timestamp(date.to_datetime(Time::midnight()))
}
