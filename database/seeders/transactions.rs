use std::collections::HashMap;

use laravel::db::seeder;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::actions::transactions::{AuditChange, RuleSubject, match_rule, record_transaction_audit};
use crate::models::{
    CategorySource, EmailMessage, EmailStatus, FinancialAccount, Merchant, Transaction, TransactionSource,
    TransactionStatus, TransactionType, User,
};

use super::categories::category_ids;
use super::email_messages::SENDER;
use super::financial_accounts::{BCA, CASH, GOPAY, account};
use super::integrations::inbox;
use super::users::seeded_users;

/// BCA card and QRIS spending, in the order the processed emails get them: merchant, statement name, amount.
const EMAILED_SPENDING: [(&str, &str, i64); 8] = [
    ("Indomaret", "INDOMARET JKT SELATAN", 87_500),
    ("Kopi Kenangan", "KOPI KENANGAN SUDIRMAN", 32_000),
    ("Grab", "GRAB* RIDE", 45_000),
    ("Tokopedia", "TOKOPEDIA", 349_000),
    ("Alfamart", "ALFAMART KEMANG", 54_300),
    ("PLN", "PLN", 412_000),
    ("Warung Padang Sederhana", "WARUNG PADANG SEDERHANA", 68_000),
    ("Netflix", "NETFLIX.COM", 186_000),
];

/// Three months of transactions across every account: salary, emailed BCA spending, cash and e-wallet
/// spending, a top-up between accounts, a refund and a pending charge. Each one gets its created audit.
#[seeder]
pub async fn transactions() -> laravel::Result<()> {
    super::financial_accounts().await?;
    super::merchants().await?;
    super::transaction_rules().await?;
    super::email_messages().await?;
    for user in seeded_users().await? {
        seed_transactions(user).await?;
    }

    Ok(())
}

async fn seed_transactions(user: User) -> laravel::Result<()> {
    let ledger = Ledger::load(&user).await?;
    let now = laravel::now();

    for month in 0..3 {
        let paid = now.minus((month * 30 + 3).days());
        ledger
            .record(Entry {
                counterparty: Some("PT CONTOH SEJAHTERA"),
                ..Entry::new(
                    &ledger.bca,
                    TransactionType::Income,
                    15_000_000,
                    "GAJI BULANAN",
                    paid.timestamp(),
                )
            })
            .await?;
    }

    for (index, email) in ledger.processed_emails().await?.iter().enumerate() {
        let (merchant, counterparty, amount) = EMAILED_SPENDING[index % EMAILED_SPENDING.len()];
        let description = format!("QRIS {counterparty}");
        ledger
            .record(Entry {
                counterparty: Some(counterparty),
                merchant: Some(merchant),
                email: Some(email),
                bank_reference: Some(format!("DUMMY{:06}", index + 1)),
                ..Entry::new(
                    &ledger.bca,
                    TransactionType::Expense,
                    amount,
                    &description,
                    email.received_at,
                )
            })
            .await?;
    }

    for day in (2..85).step_by(6) {
        let (merchant, category, amount) = if day % 4 == 0 {
            ("Warung Padang Sederhana", "Food & Beverage", 35_000 + day * 500)
        } else {
            ("Indomaret", "Groceries", 22_000 + day * 700)
        };
        ledger
            .record(Entry {
                merchant: Some(merchant),
                counterparty: Some(merchant),
                category: Some(category),
                ..Entry::new(
                    &ledger.cash,
                    TransactionType::Expense,
                    amount,
                    merchant,
                    now.minus(day.days()).timestamp(),
                )
            })
            .await?;
    }

    for day in (1..80).step_by(9) {
        ledger
            .record(Entry {
                merchant: Some("Grab"),
                counterparty: Some("Grab"),
                category: Some("Transportation"),
                fee: 1_000,
                ..Entry::new(
                    &ledger.gopay,
                    TransactionType::Expense,
                    18_000 + day * 300,
                    "GrabBike ride",
                    now.minus(day.days()).timestamp(),
                )
            })
            .await?;
    }

    let topped_up = now.minus(20.days()).timestamp();
    let sent = ledger
        .record(Entry {
            counterparty: Some("GOPAY TOPUP"),
            fee: 1_000,
            ..Entry::new(
                &ledger.bca,
                TransactionType::Transfer,
                300_000,
                "Top-up GoPay",
                topped_up,
            )
        })
        .await?;
    ledger
        .record(Entry {
            related: Some(sent.id),
            category: Some("Top-up & E-wallet"),
            ..Entry::new(
                &ledger.gopay,
                TransactionType::Transfer,
                300_000,
                "Top-up from BCA",
                topped_up,
            )
        })
        .await?;

    let refunded = ledger
        .record(Entry {
            merchant: Some("Tokopedia"),
            counterparty: Some("Tokopedia"),
            category: Some("Shopping"),
            status: TransactionStatus::Refunded,
            ..Entry::new(
                &ledger.gopay,
                TransactionType::Expense,
                129_000,
                "Phone case",
                now.minus(15.days()).timestamp(),
            )
        })
        .await?;
    ledger
        .record(Entry {
            merchant: Some("Tokopedia"),
            counterparty: Some("Tokopedia"),
            category: Some("Other Income"),
            related: Some(refunded.id),
            ..Entry::new(
                &ledger.gopay,
                TransactionType::Income,
                129_000,
                "Refund: phone case",
                now.minus(12.days()).timestamp(),
            )
        })
        .await?;

    ledger
        .record(Entry {
            counterparty: Some("Kopi Kenangan"),
            merchant: Some("Kopi Kenangan"),
            category: Some("Food & Beverage"),
            status: TransactionStatus::Pending,
            ..Entry::new(
                &ledger.gopay,
                TransactionType::Expense,
                28_000,
                "Iced coffee",
                now.minus(2.hours()).timestamp(),
            )
        })
        .await?;

    Ok(())
}

struct Ledger {
    user: User,
    bca: FinancialAccount,
    cash: FinancialAccount,
    gopay: FinancialAccount,
    merchants: HashMap<String, u64>,
    categories: HashMap<String, u64>,
}

impl Ledger {
    async fn load(user: &User) -> laravel::Result<Self> {
        let merchants = Merchant::query().filter(Merchant::user_id.eq(user.id)).get().await?;

        Ok(Self {
            user: user.clone(),
            bca: account(user, BCA).await?,
            cash: account(user, CASH).await?,
            gopay: account(user, GOPAY).await?,
            merchants: merchants
                .into_iter()
                .map(|merchant| (merchant.name, merchant.id))
                .collect(),
            categories: category_ids(user).await?,
        })
    }

    async fn processed_emails(&self) -> laravel::Result<Vec<EmailMessage>> {
        let integration = inbox(&self.user).await?;

        EmailMessage::query()
            .filter(EmailMessage::integration_id.eq(integration.id))
            .filter(EmailMessage::status.eq(EmailStatus::Processed))
            .filter(EmailMessage::sender.eq(SENDER))
            .order_by(EmailMessage::received_at)
            .get()
            .await
    }

    /// Emailed rows are categorized by the user's rules, like the importer does; the rest are categorized by hand.
    async fn record(&self, entry: Entry<'_>) -> laravel::Result<Transaction> {
        let (category_id, category_source) = match entry.category {
            Some(name) => (Some(self.categories[name]), Some(CategorySource::Manual)),
            None => {
                let subject = RuleSubject {
                    kind: entry.kind,
                    counterparty: entry.counterparty,
                    description: entry.description,
                    sender: entry.email.map(|email| email.sender.as_str()),
                };
                let matched = match_rule(self.user.id, &subject)
                    .await?
                    .map(|outcome| outcome.category_id);
                (matched, matched.map(|_| CategorySource::Rule))
            }
        };

        let transaction = create!(Transaction {
            user: &self.user,
            financial_account: entry.account,
            email_message_id: entry.email.map(|email| email.id),
            category_id: category_id,
            category_source: category_source,
            merchant_id: entry.merchant.map(|name| self.merchants[name]),
            kind: entry.kind,
            amount: Decimal::from(entry.amount),
            fee: Decimal::from(entry.fee),
            currency: &entry.account.currency,
            description: entry.description,
            counterparty: entry.counterparty.map(str::to_owned),
            occurred_at: entry.occurred_at,
            bank_reference: entry.bank_reference,
            source: if entry.email.is_some() {
                TransactionSource::Email
            } else {
                TransactionSource::Manual
            },
            status: entry.status,
            related_transaction_id: entry.related,
        })
        .await?;
        record_transaction_audit(&self.user, AuditChange::Created(&transaction)).await?;

        Ok(transaction)
    }
}

struct Entry<'a> {
    account: &'a FinancialAccount,
    kind: TransactionType,
    amount: i64,
    fee: i64,
    description: &'a str,
    counterparty: Option<&'a str>,
    merchant: Option<&'a str>,
    category: Option<&'a str>,
    email: Option<&'a EmailMessage>,
    bank_reference: Option<String>,
    occurred_at: Timestamp,
    status: TransactionStatus,
    related: Option<Uuid>,
}

impl<'a> Entry<'a> {
    fn new(
        account: &'a FinancialAccount,
        kind: TransactionType,
        amount: i64,
        description: &'a str,
        occurred_at: Timestamp,
    ) -> Self {
        Self {
            account,
            kind,
            amount,
            fee: 0,
            description,
            counterparty: None,
            merchant: None,
            category: None,
            email: None,
            bank_reference: None,
            occurred_at,
            status: TransactionStatus::Confirmed,
            related: None,
        }
    }
}
