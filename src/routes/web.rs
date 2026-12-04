use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{
    categories, dashboard, email_messages, email_reprocessings, financial_accounts, gmail_callbacks, gmail_connections,
    integrations, passwords, profiles, registrations, sessions, transaction_rule_previews, transaction_rules,
    transactions,
};

pub fn routes(route: &mut Router) {
    route.get("/", async || redirect!(dashboard::show));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/dashboard", dashboard::show);
        route.post("/logout", sessions::destroy);

        route.get("/settings", profiles::edit);
        route.put("/settings/profile", profiles::update);
        route.put("/settings/password", passwords::update);

        resource!(financial_accounts).except([Action::Show]);
        resource!(categories::{index, store, update, destroy});
        resource!(transaction_rules::{index, store, update, destroy});
        resource!(transaction_rule_previews::{store});
        resource!(transactions).except([Action::Show]);

        route.get("/integrations/gmail/connect", gmail_connections::create);
        route.get("/integrations/gmail/callback", gmail_callbacks::show);
        resource!(integrations::{index, update, destroy});
        resource!(integrations::senders::{store, destroy});
        resource!(integrations::sync_runs::{store}).middleware(Throttle::per_minute(1).bucket("gmail-sync"));
        resource!(integrations::sync_runs::{show});

        resource!(email_messages::{index});
        resource!(email_messages::reprocessings::{store});
        resource!(email_messages::dismissals::{store});
        resource!(email_messages::transactions::{store});
        resource!(email_reprocessings::{store});
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
