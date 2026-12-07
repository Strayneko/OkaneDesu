mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

use crate::http::handlers::{email_messages, integrations, profiles};
use crate::models::User;

const DEMO_GMAIL: &str = "The demo account can't use Gmail sync. Create your own account to connect Gmail.";
const DEMO_PROFILE: &str = "The demo account's name and password can't be changed.";

/// Keeps the request's path and browser for error reports, which only receive the error...
#[middleware]
pub async fn remember_request_for_error_reports(request: Request, next: Next) -> Response {
    laravel::context::add_hidden("error_report.path", request.path().to_owned());
    laravel::context::add_hidden(
        "error_report.user_agent",
        request.header("user-agent").unwrap_or_default().to_owned(),
    );

    next.run(request).await
}

/// Turns the demo account away from Gmail actions with a notice instead of the 403 its actions would raise.
/// Redirects go to fixed pages, never `Redirect::back()`, because that follows an unchecked Referer...
#[middleware]
pub async fn deny_demo_gmail(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if !is_demo(&auth).await? {
        return Ok(next.run(request).await);
    }

    let back = if request.path().starts_with("/email") {
        redirect!(email_messages::index)
    } else {
        redirect!(integrations::index)
    };
    Ok(back.with("status", DEMO_GMAIL).into_response())
}

#[middleware]
pub async fn deny_demo_profile(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if !is_demo(&auth).await? {
        return Ok(next.run(request).await);
    }

    Ok(redirect!(profiles::edit).with("status", DEMO_PROFILE).into_response())
}

async fn is_demo(auth: &Auth<User>) -> laravel::Result<bool> {
    Ok(auth.user().await?.is_some_and(|user| user.is_demo()))
}
