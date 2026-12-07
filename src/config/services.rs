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

#[derive(Debug, Clone, Section)]
pub struct Discord {
    #[env("DISCORD_WEBHOOK_URL")]
    pub webhook_url: Option<String>,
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
