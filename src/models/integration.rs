use laravel::auth::social::Token;
use laravel::auth::{Access, policy};
use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::models::financial_account::owner_only;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationProvider {
    Gmail,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum IntegrationStatus {
    Active,
    Revoked,
    Error,
}

/// How far back an import searches the inbox: a rolling window, or a fixed `import_from`..=`import_until` range.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ImportPeriod {
    Day,
    Week,
    Month,
    Range,
}

#[model]
pub struct Integration {
    pub id: u64,
    pub user_id: u64,
    pub provider: IntegrationProvider,
    pub email: String,
    #[serde(skip)]
    pub token: Encrypted<Token>,
    #[default]
    pub status: IntegrationStatus,
    pub history_id: Option<String>,
    pub last_synced_at: Option<Timestamp>,
    pub last_error: Option<String>,
    #[default]
    pub import_period: ImportPeriod,
    pub import_from: Option<Date>,
    pub import_until: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[model]
pub struct IntegrationSender {
    pub id: u64,
    pub integration_id: u64,
    pub bank: String,
    pub sender: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub integration: BelongsTo<Integration>,
}

#[factory(Integration)]
pub struct IntegrationFactory;

impl IntegrationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Integration> {
        create!(Integration {
            user: User::factory(),
            provider: IntegrationProvider::Gmail,
            email: fake.email(),
            token: (Token {
                access: "access-token".to_owned(),
                refresh: Some("refresh-token".to_owned()),
                expires_at: Some(laravel::now().plus(1.hours()).timestamp()),
                scopes: vec!["https://www.googleapis.com/auth/gmail.readonly".to_owned()],
            }),
        })
    }
}

pub struct IntegrationPolicy;

#[policy]
impl IntegrationPolicy {
    pub fn manage(user: &User, integration: &Integration) -> Access {
        owner_only(user, integration.user_id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SyncKind {
    Initial,
    Incremental,
    Resync,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum SyncStatus {
    Running,
    Succeeded,
    Failed,
}

#[model]
pub struct SyncRun {
    pub id: u64,
    pub integration_id: u64,
    pub kind: SyncKind,
    /// Started by the daily schedule rather than by the user.
    #[default]
    pub scheduled: bool,
    #[default]
    pub status: SyncStatus,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    #[default]
    pub messages_found: i32,
    #[default]
    pub transactions_created: i32,
    pub error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub integration: BelongsTo<Integration>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum EmailStatus {
    Pending,
    Processed,
    Ignored,
    Duplicate,
    NeedsReview,
    Failed,
}

#[model]
pub struct EmailMessage {
    pub id: u64,
    pub integration_id: u64,
    /// The sync that imported it; `None` once that run is pruned.
    pub sync_run_id: Option<u64>,
    pub gmail_message_id: String,
    pub thread_id: Option<String>,
    pub sender: String,
    /// The bank of the sender it matched at import, which picks its reader.
    pub bank: String,
    pub subject: String,
    pub received_at: Timestamp,
    pub parser: Option<String>,
    pub parser_version: Option<i32>,
    #[default]
    pub status: EmailStatus,
    pub error: Option<String>,
    #[serde(skip)]
    pub body: Option<Encrypted<String>>,
    pub body_purge_at: Option<Timestamp>,
    pub processed_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub integration: BelongsTo<Integration>,
}
