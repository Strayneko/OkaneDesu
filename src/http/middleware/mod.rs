mod handle_inertia_requests;

use laravel::http::{Next, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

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
