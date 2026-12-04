use laravel::auth::social::{self, Provider};
use laravel::prelude::*;

use crate::actions::integrations::GMAIL_READONLY;

/// `access_type=offline` with `prompt=consent` is what makes Google return a refresh token every time.
pub async fn create() -> laravel::Result<Redirect> {
    social::provider(Provider::GOOGLE)
        .scopes([GMAIL_READONLY])
        .with([("access_type", "offline"), ("prompt", "consent")])
        .redirect()
}
