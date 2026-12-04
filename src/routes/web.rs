use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;
use laravel::routing::{Action, resource};

use crate::http::handlers::{
    categories, dashboard, financial_accounts, registrations, sessions, transaction_rules, transactions,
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

        resource!(financial_accounts).except([Action::Show]);
        resource!(categories::{index, store, update, destroy});
        resource!(transaction_rules::{index, store, update, destroy});
        resource!(transactions).except([Action::Show]);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
