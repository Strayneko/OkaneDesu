use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{
    budgets, categories, client_errors, dashboard, email_messages, email_reprocessings, email_verifications,
    financial_accounts, gmail_callbacks, gmail_connections, integrations, password_changes, password_reset_links,
    password_resets, passwords, profiles, registrations, sessions, tour_completions, transaction_rule_previews,
    transaction_rules, transactions, verified_emails,
};
use crate::http::middleware::{deny_demo_gmail, deny_demo_profile};

pub fn routes(route: &mut Router) {
    route.get("/", async || redirect!(dashboard::show));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/register", registrations::create);
        route
            .post("/register", registrations::store)
            .middleware(Throttle::per_minute(6).bucket("registrations"));

        route.get("/forgot-password", password_reset_links::create);
        route
            .post("/forgot-password", password_reset_links::store)
            .middleware(Throttle::per_minute(6).bucket("password-reset-links"));
        route.get("/reset-password/{token}", password_resets::create);
        route.post("/reset-password", password_resets::store);
    });

    route.get("/password-changes/{token}", password_changes::show);
    route
        .get("/verify-email/{id}/{hash}", verified_emails::show)
        .middleware(Throttle::per_minute(6).bucket("verification-verify"));

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route
            .post("/client-errors", client_errors::store)
            .middleware(Throttle::per_minute(10).bucket("client-errors"));

        route.get("/verify-email", email_verifications::show);
        route
            .post("/verify-email", email_verifications::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            route.get("/dashboard", dashboard::show);
            resource!(tour_completions::{store});

            route.get("/settings", profiles::edit);
            route.middleware(deny_demo_profile).group(|route| {
                route.put("/settings/profile", profiles::update);
                route.put("/settings/password", passwords::update);
            });

            resource!(financial_accounts).except([Action::Show]);
            resource!(budgets).except([Action::Show]);
            resource!(categories::{index, store, update, destroy});
            resource!(transaction_rules::{index, store, update, destroy});
            resource!(transaction_rule_previews::{store});
            resource!(transactions).except([Action::Show]);

            resource!(integrations::{index});
            resource!(integrations::sync_runs::{show});
            route.middleware(deny_demo_gmail).group(|route| {
                route.get("/integrations/gmail/connect", gmail_connections::create);
                route.get("/integrations/gmail/callback", gmail_callbacks::show);
                resource!(integrations::{update, destroy});
                resource!(integrations::senders::{store, destroy});
                resource!(integrations::sync_runs::{store}).middleware(Throttle::per_minute(1).bucket("gmail-sync"));
                resource!(email_messages::reprocessings::{store});
                resource!(email_reprocessings::{store});
            });

            resource!(email_messages::{index});
            resource!(email_messages::dismissals::{store});
            resource!(email_messages::transactions::{store});
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
