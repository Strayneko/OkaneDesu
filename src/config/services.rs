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
}

/// The shared public demo login. Unset means the app has no demo account.
#[derive(Debug, Clone, Section)]
pub struct Demo {
    #[env("DEMO_EMAIL")]
    pub email: Option<String>,
}

/// Frankfurter-compatible rates API base, e.g. `https://api.frankfurter.dev/v1`, pulled daily into `exchange_rates`. Unset skips the pull.
#[derive(Debug, Clone, Section)]
pub struct CurrencyRates {
    #[env("CURRENCY_RATE_API")]
    pub api_url: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Discord {
    #[env("DISCORD_WEBHOOK_URL")]
    pub webhook_url: Option<String>,
}

impl CurrencyRates {
    /// The API base without a trailing slash, or `None` when unset.
    pub fn api_url() -> Option<String> {
        let url = laravel::config()
            .section::<CurrencyRates>()
            .api_url
            .as_deref()?
            .trim_end_matches('/')
            .to_owned();
        (!url.is_empty()).then_some(url)
    }
}

impl Demo {
    /// Lowercased, since stored emails are lowercase.
    pub fn email() -> Option<String> {
        let email = laravel::config()
            .section::<Demo>()
            .email
            .as_deref()?
            .trim()
            .to_lowercase();
        (!email.is_empty()).then_some(email)
    }
}

#[derive(Debug, Clone, Section)]
pub struct Registrations {
    #[env("REGISTRATION_ENABLED", default = true)]
    pub enabled: bool,
}

impl Registrations {
    pub fn open() -> bool {
        laravel::config().section::<Registrations>().enabled
    }
}
