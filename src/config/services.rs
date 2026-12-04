use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Gmail {
    #[env("GOOGLE_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("GOOGLE_CLIENT_SECRET")]
    pub client_secret: Option<String>,
    /// Only mail from this address is imported; empty means sync refuses to run rather than scan the inbox.
    #[env("MYBCA_SENDER")]
    pub mybca_sender: Option<String>,
    #[env("GMAIL_IMPORT_DAYS", default = 90)]
    pub import_days: i64,
}
